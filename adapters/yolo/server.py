import sys
from pathlib import Path
from importlib.util import find_spec
from importlib.metadata import version
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from transport import AdapterUnavailable, make_handler, parser_for, serve
from image_input import image

class Engine:
    def __init__(self, args):
        self.args = args
        self.yolo = None

    def readiness(self):
        problems = []
        for module in ("ultralytics", "PIL"):
            if find_spec(module) is None:
                problems.append(f"Missing package: {module}")
        if not Path(self.args.yolo_weights).is_file():
            problems.append("Missing YOLO weights: " + self.args.yolo_weights)
        return problems

    def detect(self, data):
        path = Path(self.args.yolo_weights)
        if not path.is_file():
            raise AdapterUnavailable("Download YOLO weights and supply --yolo-weights PATH")
        if self.yolo is None:
            from ultralytics import YOLO
            self.yolo = YOLO(str(path))
        picture = image(data)
        result = self.yolo.predict(picture, conf=self.args.confidence, device="cpu", verbose=False)[0]
        if result.boxes is None:
            raise ValueError("Configured model did not return object-detection boxes")
        observations = []
        for box, score, cls in zip(result.boxes.xyxy.cpu().tolist(),
                                   result.boxes.conf.cpu().tolist(),
                                   result.boxes.cls.cpu().tolist()):
            observations.append({
                "class_id": int(cls), "label": result.names[int(cls)],
                "confidence": score, "box_xyxy_px": box,
            })
        return {
            "engine": "ultralytics", "engine_version": version("ultralytics"),
            "model": path.name, "confidence_threshold": self.args.confidence,
            "image_size_px": [picture.width, picture.height],
            "observations": observations,
        }

if __name__ == "__main__":
    parser = parser_for(8766, "Independent YOLO detection service")
    parser.add_argument("--yolo-weights", default="models/yolo11n.pt")
    parser.add_argument("--confidence", type=float, default=0.25)
    args = parser.parse_args()
    if not 0 <= args.confidence <= 1:
        parser.error("--confidence must be between 0 and 1")
    engine = Engine(args)
    serve(args.port, make_handler("yolo", "/detect", "file", "application/octet-stream",
          {"/observations": "array", "/image_size_px": "array", "/source_sha256": "string"},
          engine.readiness, engine.detect))

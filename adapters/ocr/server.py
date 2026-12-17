import sys
from pathlib import Path
from importlib.util import find_spec
from importlib.metadata import version
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from transport import AdapterUnavailable, make_handler, parser_for, serve
import os
import shutil
import subprocess
from image_input import image

class Engine:
    def __init__(self, args):
        self.args = args

    def readiness(self):
        problems = []
        for module in ("pytesseract", "PIL"):
            if find_spec(module) is None:
                problems.append(f"Missing package: {module}")
        command = self.args.tesseract or "tesseract"
        if not shutil.which(command):
            problems.append("Tesseract executable not found: " + command)
        else:
            try:
                result = subprocess.run([command, "--list-langs"], capture_output=True,
                                        text=True, timeout=5, check=True)
                if "eng" not in result.stdout.splitlines():
                    problems.append("English trained data (eng) not available")
            except (OSError, subprocess.SubprocessError) as error:
                problems.append("Tesseract check failed: " + str(error))
        return problems

    def ocr(self, data):
        import pytesseract
        if self.args.tesseract:
            pytesseract.pytesseract.tesseract_cmd = self.args.tesseract
        picture = image(data)
        rows = pytesseract.image_to_data(picture, lang="eng",
                                         output_type=pytesseract.Output.DICT, timeout=90)
        observations = []
        lines = []
        previous_line = None
        for i, word in enumerate(rows["text"]):
            if not word.strip():
                continue
            line = tuple(rows[k][i] for k in ("page_num", "block_num", "par_num", "line_num"))
            if line != previous_line:
                lines.append([])
                previous_line = line
            lines[-1].append(word)
            x, y, w, h = (int(rows[k][i]) for k in ("left", "top", "width", "height"))
            observations.append({
                "word": word, "confidence_0_100": float(rows["conf"][i]),
                "box_xyxy_px": [x, y, x + w, y + h], "line_id": list(line),
            })
        return {
            "engine": "tesseract", "engine_version": str(pytesseract.get_tesseract_version()),
            "language": "eng", "image_size_px": [picture.width, picture.height],
            "text": "\n".join(" ".join(line) for line in lines),
            "text_construction": "OCR words joined by spaces within detected lines",
            "observations": observations,
        }

if __name__ == "__main__":
    parser = parser_for(8767, "Independent Tesseract OCR service")
    parser.add_argument("--tesseract", default=os.environ.get("TESSERACT_CMD", ""))
    args = parser.parse_args()
    engine = Engine(args)
    serve(args.port, make_handler("ocr", "/ocr", "file", "application/octet-stream",
          {"/text": "string", "/observations": "array", "/image_size_px": "array", "/source_sha256": "string"},
          engine.readiness, engine.ocr))

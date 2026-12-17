#!/usr/bin/env python3
"""Optional loopback HTTP adapter for existing recognition engines.

Only the requested engine is imported; model files are supplied by the user.
No automatic installation, model download, or external upload is performed here.
"""
import argparse
import hashlib
import io
import json
import os
import wave
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from importlib.metadata import version

MAX_BYTES = 32 * 1024 * 1024
MAX_PIXELS = 16_000_000


class AdapterUnavailable(Exception):
    pass


class Engines:
    def __init__(self, args):
        self.args = args
        self.yolo = None
        self.vosk = None

    @staticmethod
    def image(data):
        from PIL import Image
        image = Image.open(io.BytesIO(data))
        if image.width * image.height > MAX_PIXELS:
            raise ValueError("Image exceeds 16 million pixels")
        return image.convert("RGB")

    def detect(self, data):
        path = Path(self.args.yolo_weights)
        if not path.is_file():
            raise AdapterUnavailable("Download YOLO weights and supply --yolo-weights PATH")
        if self.yolo is None:
            from ultralytics import YOLO
            self.yolo = YOLO(str(path))
        image = self.image(data)
        result = self.yolo.predict(image, conf=self.args.confidence, device="cpu", verbose=False)[0]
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
            "image_size_px": [image.width, image.height],
            "observations": observations,
        }

    def ocr(self, data):
        import pytesseract
        if self.args.tesseract:
            pytesseract.pytesseract.tesseract_cmd = self.args.tesseract
        image = self.image(data)
        rows = pytesseract.image_to_data(image, lang="eng",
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
            "language": "eng", "image_size_px": [image.width, image.height],
            "text": "\n".join(" ".join(line) for line in lines),
            "text_construction": "OCR words joined by spaces within detected lines",
            "observations": observations,
        }

    def transcribe(self, data):
        path = Path(self.args.vosk_model)
        if not path.is_dir():
            raise AdapterUnavailable("Download and extract a Vosk English model; supply --vosk-model PATH")
        from vosk import Model, KaldiRecognizer, SetLogLevel
        SetLogLevel(-1)
        with wave.open(io.BytesIO(data), "rb") as wav:
            if (wav.getnchannels(), wav.getsampwidth(), wav.getframerate(), wav.getcomptype()) != (1, 2, 16000, "NONE"):
                raise ValueError("Use mono 16-bit PCM WAV at 16000 Hz")
            if self.vosk is None:
                self.vosk = Model(str(path))
            rec = KaldiRecognizer(self.vosk, wav.getframerate())
            rec.SetWords(True)
            segments = []
            while True:
                chunk = wav.readframes(4000)
                if not chunk:
                    break
                if rec.AcceptWaveform(chunk):
                    segments.append(json.loads(rec.Result()))
            segments.append(json.loads(rec.FinalResult()))
        return {
            "engine": "vosk", "engine_version": version("vosk"), "model": path.name,
            "text": " ".join(s.get("text", "") for s in segments if s.get("text")),
            "time_unit": "seconds", "segments": segments,
            "observations": [w for s in segments for w in s.get("result", [])],
        }


def make_handler(engines):
    class Handler(BaseHTTPRequestHandler):
        def setup(self):
            super().setup()
            self.connection.settimeout(30)

        def reply(self, status, result):
            body = json.dumps(result, ensure_ascii=False, allow_nan=False).encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            if self.path == "/health":
                self.reply(200, {
                    "service": "structural-english-adapters", "schema": 1,
                    "available_routes": ["/echo", "/detect", "/ocr", "/transcribe"],
                    "note": "Service reachable; recognition dependencies/models are checked on use",
                })
            else:
                self.reply(404, {"error": "Unknown route"})

        def do_POST(self):
            if self.headers.get("Origin"):
                self.reply(403, {"error": "Browser-origin requests are not supported"})
                return
            routes = {"/detect": engines.detect, "/ocr": engines.ocr,
                      "/transcribe": engines.transcribe,
                      "/echo": lambda data: {"engine": "echo", "text": data.decode("utf-8")}}
            if self.path not in routes:
                self.reply(404, {"error": "Unknown route"})
                return
            try:
                size = int(self.headers.get("Content-Length", "0"))
                if not 0 < size <= MAX_BYTES:
                    self.reply(413, {"error": "Input must be 1 byte to 32 MiB"})
                    return
                data = self.rfile.read(size)
                if len(data) != size:
                    raise ValueError("Incomplete input")
                result = routes[self.path](data)
                result["source_sha256"] = hashlib.sha256(data).hexdigest()
                self.reply(200, result)
            except (ModuleNotFoundError, AdapterUnavailable) as error:
                self.reply(503, {"error": str(error), "hint": "See docs/providers.md"})
            except (ValueError, UnicodeError, wave.Error) as error:
                self.reply(400, {"error": str(error)})
            except (BrokenPipeError, ConnectionResetError):
                return
            except Exception as error:
                self.reply(500, {"error": f"{type(error).__name__}: {error}"})

    return Handler


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8765)
    parser.add_argument("--yolo-weights", default="models/yolo11n.pt")
    parser.add_argument("--vosk-model", default="models/vosk-model-small-en-us-0.15")
    parser.add_argument("--tesseract", default=os.environ.get("TESSERACT_CMD", ""))
    parser.add_argument("--confidence", type=float, default=0.25)
    args = parser.parse_args()
    if not 0 <= args.confidence <= 1:
        parser.error("--confidence must be between 0 and 1")
    server = HTTPServer(("127.0.0.1", args.port), make_handler(Engines(args)))
    print(f"Adapter listening at http://127.0.0.1:{args.port}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()

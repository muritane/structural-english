"""Test independent service contracts without installing recognition packages."""
import argparse
import hashlib
import importlib.util
import json
import tempfile
import threading
import unittest
from http.server import HTTPServer
from pathlib import Path
from urllib.request import Request, urlopen
from urllib.error import HTTPError

from transport import make_handler

ROOT = Path(__file__).resolve().parent

def module(name):
    spec = importlib.util.spec_from_file_location(name + "_server", ROOT / name / "server.py")
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded

class AdapterSmokeTest(unittest.TestCase):
    def setUp(self):
        self.server = HTTPServer(("127.0.0.1", 0), module("echo").handler())
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        self.worker = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.worker.start()

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.worker.join(timeout=5)

    def test_health_contract(self):
        with urlopen(self.url + "/health", timeout=5) as response:
            result = json.load(response)
            self.assertEqual(result["schema"], 1)
            self.assertEqual(result["service"], "echo")
            self.assertTrue(result["ready"])
            contract = result["contracts"][0]
            self.assertEqual(contract["path"], "/echo")
            self.assertEqual(contract["response_fields"]["/text"], "string")

    def test_echo_preserves_utf8(self):
        source = " I can help. é🙂\n".encode("utf-8")
        request = Request(self.url + "/echo", data=source,
                          headers={"Content-Type": "text/plain; charset=utf-8"})
        with urlopen(request, timeout=5) as response:
            result = json.load(response)
            self.assertEqual(result["text"].encode("utf-8"), source)
            self.assertEqual(result["source_sha256"], hashlib.sha256(source).hexdigest())

    def test_wrong_content_type_is_rejected(self):
        request = Request(self.url + "/echo", data=b"hello",
                          headers={"Content-Type": "application/json"})
        with self.assertRaises(HTTPError) as error:
            urlopen(request, timeout=5)
        self.assertEqual(error.exception.code, 415)
        error.exception.close()

    def test_unrelated_route_is_not_available(self):
        with self.assertRaises(HTTPError) as error:
            urlopen(Request(self.url + "/detect", data=b"x"), timeout=5)
        self.assertEqual(error.exception.code, 404)
        error.exception.close()

    def test_missing_models_report_not_ready_without_importing_engines(self):
        with tempfile.TemporaryDirectory() as temp:
            yolo = module("yolo").Engine(argparse.Namespace(
                yolo_weights=str(Path(temp) / "missing.pt"), confidence=0.25))
            speech = module("speech").Engine(argparse.Namespace(
                vosk_model=str(Path(temp) / "missing-model")))
            self.assertTrue(any("Missing YOLO weights" in p for p in yolo.readiness()))
            self.assertTrue(any("Missing Vosk model directory" in p for p in speech.readiness()))
            ocr = module("ocr").Engine(argparse.Namespace(
                tesseract=str(Path(temp) / "missing.exe")))
            self.assertTrue(any("Tesseract executable not found" in p for p in ocr.readiness()))

if __name__ == "__main__":
    unittest.main()

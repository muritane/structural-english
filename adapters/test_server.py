"""Dependency-free integration tests for the actual HTTP service."""
import argparse
import hashlib
import json
import threading
import unittest
from http.server import HTTPServer
from urllib.request import Request, urlopen
from urllib.error import HTTPError

from server import Engines, make_handler


class AdapterSmokeTest(unittest.TestCase):
    def setUp(self):
        args = argparse.Namespace(yolo_weights="missing.pt", vosk_model="missing-model",
                                  tesseract="", confidence=0.25)
        self.server = HTTPServer(("127.0.0.1", 0), make_handler(Engines(args)))
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        self.worker = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.worker.start()

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.worker.join(timeout=5)

    def test_health(self):
        with urlopen(self.url + "/health", timeout=5) as response:
            result = json.load(response)
            self.assertEqual(result["schema"], 1)
            self.assertIn("/transcribe", result["available_routes"])

    def test_echo_preserves_utf8(self):
        source = " I can help. é🙂\n".encode("utf-8")
        request = Request(self.url + "/echo", data=source,
                          headers={"Content-Type": "text/plain; charset=utf-8"})
        with urlopen(request, timeout=5) as response:
            result = json.load(response)
            self.assertEqual(result["text"].encode("utf-8"), source)
            self.assertEqual(result["source_sha256"], hashlib.sha256(source).hexdigest())

    def test_missing_model_is_explicit(self):
        with self.assertRaises(HTTPError) as error:
            urlopen(Request(self.url + "/detect", data=b"not an image"), timeout=5)
        self.assertEqual(error.exception.code, 503)
        self.assertIn("yolo-weights", json.load(error.exception)["error"])
        error.exception.close()


if __name__ == "__main__":
    unittest.main()

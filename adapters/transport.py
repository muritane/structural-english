"""Shared standard-library HTTP transport; no recognition dependencies.

Every process advertises one request contract and runs one independent engine.
Readiness checks are shallow and do not load models or perform inference.
"""
import argparse
import hashlib
import json
import wave
from http.server import BaseHTTPRequestHandler, HTTPServer

MAX_BYTES = 32 * 1024 * 1024


class AdapterUnavailable(Exception):
    pass


def make_handler(service, route, input_kind, content_type, response_fields, readiness, execute):
    contract = {
        "path": route, "method": "POST", "input": input_kind, "encoding": "raw",
        "content_type": content_type, "response_fields": response_fields,
    }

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
            if self.path != "/health":
                self.reply(404, {"error": "Unknown route"})
                return
            try:
                problems = readiness()
            except Exception as error:
                problems = [str(error)]
            self.reply(200, {
                "schema": 1, "service": service, "ready": not problems,
                "problems": problems, "contracts": [contract],
                "note": "Dependency and model-path checks only; inference is not tested",
            })

        def do_POST(self):
            if self.headers.get("Origin"):
                self.reply(403, {"error": "Browser-origin requests are not supported"})
                return
            if self.path != route:
                self.reply(404, {"error": "Unknown route"})
                return
            if self.headers.get("Content-Type", "").split(";")[0].strip().lower() != content_type.split(";")[0].strip().lower():
                self.reply(415, {"error": f"Expected {content_type}"})
                return
            try:
                size = int(self.headers.get("Content-Length", "0"))
                if not 0 < size <= MAX_BYTES:
                    self.reply(413, {"error": "Input must be 1 byte to 32 MiB"})
                    return
                problems = readiness()
                if problems:
                    self.reply(503, {"error": "Provider not ready", "problems": problems})
                    return
                data = self.rfile.read(size)
                if len(data) != size:
                    raise ValueError("Incomplete input")
                result = execute(data)
                result["source_sha256"] = hashlib.sha256(data).hexdigest()
                self.reply(200, result)
            except (ModuleNotFoundError, AdapterUnavailable) as error:
                self.reply(503, {"error": str(error)})
            except (ValueError, UnicodeError, wave.Error) as error:
                self.reply(400, {"error": str(error)})
            except (BrokenPipeError, ConnectionResetError):
                return
            except Exception as error:
                self.reply(500, {"error": f"{type(error).__name__}: {error}"})

    return Handler


def parser_for(port, description):
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--port", type=int, default=port)
    return parser


def serve(port, handler):
    server = HTTPServer(("127.0.0.1", port), handler)
    print(f"Adapter listening at http://127.0.0.1:{port}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()

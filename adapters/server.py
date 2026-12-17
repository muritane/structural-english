"""Compatibility entry point for the dependency-free echo service only.

The former combined recognition server was replaced by independent providers.
Use adapters/yolo/server.py, adapters/ocr/server.py or adapters/speech/server.py
in their own environments. See docs/providers.md.
"""
import runpy
from pathlib import Path

if __name__ == "__main__":
    runpy.run_path(str(Path(__file__).parent / "echo" / "server.py"), run_name="__main__")

import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from transport import make_handler, parser_for, serve

def handler():
    return make_handler("echo", "/echo", "text", "text/plain; charset=utf-8",
                        {"/text": "string", "/source_sha256": "string"},
                        lambda: [], lambda data: {"engine": "echo", "text": data.decode("utf-8")})

if __name__ == "__main__":
    args = parser_for(8765, "Dependency-free echo service").parse_args()
    serve(args.port, handler())

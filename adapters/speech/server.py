import sys
from pathlib import Path
from importlib.util import find_spec
from importlib.metadata import version
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from transport import AdapterUnavailable, make_handler, parser_for, serve
import io
import json
import wave

class Engine:
    def __init__(self, args):
        self.args = args
        self.vosk = None

    def readiness(self):
        problems = []
        if find_spec("vosk") is None:
            problems.append("Missing package: vosk")
        if not Path(self.args.vosk_model).is_dir():
            problems.append("Missing Vosk model directory: " + self.args.vosk_model)
        return problems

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

if __name__ == "__main__":
    parser = parser_for(8768, "Independent Vosk transcription service")
    parser.add_argument("--vosk-model", default="models/vosk-model-small-en-us-0.15")
    args = parser.parse_args()
    engine = Engine(args)
    serve(args.port, make_handler("speech", "/transcribe", "file", "audio/wav",
          {"/text": "string", "/observations": "array", "/source_sha256": "string"},
          engine.readiness, engine.transcribe))

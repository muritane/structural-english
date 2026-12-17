# Vosk — speech recognition

Status: implemented adapter; speech inference unverified in the publishing environment.

- Port: 8768
- Health: GET /health
- Operation: POST /transcribe (raw audio/wav)
- Response: text, observations (recognized words with timestamps and scores), segments, source_sha256

## Installation (Windows / Git Bash)

```sh
python -m venv adapters/speech/.venv
adapters/speech/.venv/Scripts/python.exe -m pip install -r adapters/speech/requirements.txt
mkdir -p models
```

On Linux/macOS substitute python3 and adapters/speech/.venv/bin/python. Download and extract vosk-model-small-en-us-0.15 into models/vosk-model-small-en-us-0.15 from the official models page.

- [Installation](https://alphacephei.com/vosk/install)
- [Models](https://alphacephei.com/vosk/models)
- [Example code](https://github.com/alphacep/vosk-api/blob/master/python/example/test_simple.py)

Start service from the workbench, or manually:

```sh
adapters/speech/.venv/Scripts/python.exe adapters/speech/server.py
```

Supply --vosk-model PATH in launch args for another model. The adapter caches the loaded model. Check service/contract verifies dependency and directory presence without performing inference.

Input is mono 16-bit PCM WAV at 16 kHz. If necessary use [FFmpeg](https://ffmpeg.org/download.html):

```sh
ffmpeg -i recording.mp3 -ac 1 -ar 16000 -c:a pcm_s16le recording.wav
```

Invoke with recording.wav. Returned text contains recognized words without invented punctuation. Word timings remain in JSON; they are not yet aligned with grammar tree nodes. Speaking, pronunciation assessment, diarization and live microphone streams are not implemented.

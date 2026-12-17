# HTTP providers and installation

The workbench invokes external capabilities only when you press Invoke provider. It does not install software, start servers, train models, or automatically send input. Local and remote implementations use the same HTTP interface. Each response is kept as JSON with the provider ID, endpoint, input description and HTTP status; text extraction is configured separately. Results are in memory for the current session, not a persistent evidence store.

## 1. Verify the integration before installing models

In a terminal at the repository root, run:

```sh
python adapters/server.py
```

This needs only Python 3, not any ML package. The service binds to 127.0.0.1:8765 and imports a recognition package only when its corresponding route is called. Keep this terminal open; Ctrl+C stops it.

In another terminal:

```sh
cargo run --features gui --bin structural-english-gui
```

Open HTTP providers, select health and click Invoke provider. A JSON response indicates the HTTP service is reachable, not that models are installed. Select echo and invoke it to send the current Language editor text through HTTP and return it unchanged. The returned text can be sent back to Language with Use extracted text in Language. The JSON result remains in history. This verifies the integration path independently of any recognition model.

## 2. Install only the capabilities you need

Create an isolated Python environment if you want recognition providers. On Windows, Python 3.11 (64-bit) is a reasonable starting point; check compatibility with your chosen package versions. In Git Bash:

```sh
python -m venv .venv
source .venv/Scripts/activate
python -m pip install --upgrade pip
```

On Linux/macOS, activate with `source .venv/bin/activate`. If you already have a compatible environment, reuse it. Do not commit the environment, model weights, secrets or private source media. Restart the adapter in the environment after installing packages.

### A. Object detection — Ultralytics YOLO (optional)

Purpose: return candidate object classes, bounding boxes in image pixel coordinates and model confidence scores. The result is not an assertion of object identity.

- [Installation and usage](https://docs.ultralytics.com/quickstart/)
- [Python prediction and result schema](https://docs.ultralytics.com/modes/predict/)
- [YOLO11 models](https://docs.ultralytics.com/models/yolo11/)
- [Ultralytics licensing](https://www.ultralytics.com/license) — review AGPL-3.0 or commercial licensing as applicable.

```sh
python -m pip install ultralytics
mkdir -p models
```

Download the official detection weights yolo11n.pt from the model documentation or official Ultralytics assets release. Save the file as models/yolo11n.pt. The adapter will not download weights on your behalf. Use only trusted weights; loading a PyTorch checkpoint can involve executable serialization.

Start the adapter:

```sh
python adapters/server.py --yolo-weights models/yolo11n.pt
```

Select yolo, enter the path of a local PNG/JPEG and invoke it. The adapter runs CPU inference with default confidence threshold 0.25 (change with --confidence). It reports the image dimensions, model filename, engine version, pixel-coordinate boxes and scores. No GPU is required by this configuration, but speed depends on hardware. The Python/PyTorch runtime may be substantially larger than the weight file.

### B. Image text recognition — Tesseract (optional)

Purpose: recognize written words in images, retaining word boxes and OCR scores, then pass reconstructed text to the language compiler.

- [Tesseract installation](https://tesseract-ocr.github.io/tessdoc/Installation.html)
- [Windows installer information (UB Mannheim)](https://github.com/UB-Mannheim/tesseract/wiki)
- [Python interface](https://github.com/madmaze/pytesseract)

Install the native Tesseract engine and English trained data, then:

```sh
python -m pip install pytesseract pillow
```

Ensure tesseract is on PATH, or provide its actual installed path, e.g.:

```sh
python adapters/server.py --tesseract "C:/Program Files/Tesseract-OCR/tesseract.exe"
```

Select ocr and invoke it with an image. Words and boxes remain in the JSON; the returned text joins recognized words within detected lines. This is not a lossless reconstruction of the original layout. OCR scores use the engine's own 0–100 scale.

### C. Speech recognition — Vosk (optional)

Purpose: transcribe English speech and retain recognized word time intervals and model confidence scores.

- [Vosk installation](https://alphacephei.com/vosk/install)
- [Vosk models](https://alphacephei.com/vosk/models)
- [Python example](https://github.com/alphacep/vosk-api/blob/master/python/example/test_simple.py)

```sh
python -m pip install vosk
mkdir -p models
```

Download and extract vosk-model-small-en-us-0.15 from the official models page into models/vosk-model-small-en-us-0.15. This starter English model is approximately 40 MB according to the provider's listing. Start:

```sh
python adapters/server.py --vosk-model models/vosk-model-small-en-us-0.15
```

The current adapter takes mono 16-bit PCM WAV at 16 kHz. If necessary, use an existing media conversion utility such as [FFmpeg](https://ffmpeg.org/download.html):

```sh
ffmpeg -i recording.mp3 -ac 1 -ar 16000 -c:a pcm_s16le recording.wav
```

Select speech and invoke it with recording.wav. The response retains segment results and recognized words with timestamps in seconds. Text is joined from recognized segments without invented punctuation. The language compiler may therefore recognize individual words while leaving a complete clause unresolved.

All three recognition providers can use the same adapter process. If needed, combine the command-line options for your model paths. No packages for an unused provider are required. The server checks missing dependencies or model paths at invocation.

## 3. Configure an existing remote or local API

Edit config/providers.toml and click Reload in the HTTP providers view. Each provider declares its request contract. Loading this file does not send anything.

Example (illustrative endpoint only; replace with the actual service URL and contract):

```toml
[[providers]]
id = "external-transcription"
description = "A remote speech recognition endpoint"
url = "https://api.example.com/transcribe"
method = "POST"
input = "file"
encoding = "multipart"
input_field = "audio"
content_type = "audio/wav"
bearer_env = "TRANSCRIPTION_API_TOKEN"
text_pointer = "/result/text"
timeout_seconds = 180

[providers.fields]
language = "en"
```

The current client supports GET without input; POST with raw text or file bytes; POST with JSON static fields plus an optional top-level text field; and POST multipart text or file uploads. Multipart static fields must be strings. JSON fields can contain TOML-compatible values. APIs that require other methods, nested dynamic values, streaming, binary responses, asynchronous jobs, WebSockets or OAuth flows need an adapter or later extension. HTTP does not by itself make every API's contract interchangeable.

For a JSON text provider:

```toml
[[providers]]
id = "text-service"
description = "Illustrative JSON text service"
url = "https://api.example.com/analyze"
method = "POST"
input = "text"
encoding = "json"
input_field = "text"
text_pointer = "/result/text"

[providers.fields]
language = "en"
```

Static nonsecret headers can be supplied under [providers.headers]. For an API key in a custom header, use [providers.header_env] with the header name mapped to the environment variable name:

```toml
[providers.header_env]
"X-API-Key" = "SERVICE_API_KEY"
```

Set secrets in the environment before launching the workbench, not in the repository or endpoint URL. For example in Git Bash, read -rs SERVICE_API_KEY; export SERVICE_API_KEY. The bearer_env option builds an Authorization Bearer header. The API's JSON response is shown even if the configured RFC 6901 JSON Pointer does not resolve to a string. No credentials are required for the bundled loopback service.

HTTPS is required by default for non-loopback hosts; explicit allow_insecure_http = true is available for a trusted private network without TLS. Redirects are disabled. The client enforces 32 MiB input, 8 MiB response and bounded timeouts. Review the endpoint, input and contract before invoking it: remote services may receive private media or charge fees. Do not embed secrets in URL query strings. The bundled adapter is deliberately loopback-only, unauthenticated and not production hardened. For remote deployment use an appropriately authenticated TLS service; do not simply expose its port publicly.

## 4. Integration boundaries

The workbench retains the JSON response and can explicitly transfer a mapped text field to the existing Language editor, replacing its content. A result from OCR or speech is a derived text source with its own UTF-8 byte coordinates, not the original image or waveform. The local adapter includes the input SHA-256 digest, engine/model metadata where applicable, and original provider coordinates. Object detection results are currently inspected as JSON, not drawn as bounding-box overlays. The system does not yet align individual grammar nodes with timestamps or image boxes, infer entity identity, automatically orchestrate multi-provider pipelines, or solve A1 assessments.

```sh
cargo test --features providers
cargo check --features gui --bin structural-english-gui
python -m unittest discover -s adapters -p "test_*.py"
```

The Rust tests include provider configuration validation and a local HTTP JSON fixture. The Python smoke test uses only the standard library. The publishing environment has no Rust toolchain, and actual GUI operation and recognition inference have not been verified there.

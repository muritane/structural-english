# Independent HTTP providers

Version 0.9.0 replaces the combined recognition process with independent HTTP services. The Rust workbench itself is the coordinator: it reads the provider registry, starts explicitly selected local services when requested, validates their contracts and invokes their endpoints. A separate central server is not required for the desktop application.

## Quick start

```sh
cargo run --features gui --bin structural-english-gui
```

Open HTTP providers and select echo. Press Start service, then Check service / contract, then Invoke provider. Echo needs only Python 3. No recognition package or model is required. You can also launch echo manually from a terminal using python adapters/echo/server.py; do not start a second copy on the same port.

## Independent installation guides

| Provider | Port | Purpose | Guide |
|---|---:|---|---|
| echo | 8765 | Transport test | [Echo](providers/echo.md) |
| yolo | 8766 | Object detection | [YOLO](providers/yolo.md) |
| ocr | 8767 | Text recognition | [Tesseract](providers/ocr.md) |
| speech | 8768 | Speech recognition | [Vosk](providers/speech.md) |

Each recognition provider has its own server.py, requirements.txt, and .venv under adapters/<provider>/. Install only the providers you need. The shared transport and image helper contain no shared ML environment. Models remain outside Git. Separate processes allow different Python and package versions; they do not isolate OS libraries, GPU resources, or security privileges.

Planned capabilities: [language and writing](providers/language.md), [speech synthesis](providers/synthesis.md), [video and tracking](providers/video.md), [drawing and visual output](providers/drawing.md). See the [English proficiency capability map](proficiency.md) for the assessment-driven rationale.

## Configuration and lifecycle

A provider registry entry includes the URL, method, input, encoding, optional authentication, response mappings and, for local services, an optional explicit launch specification. For example:

```toml
[[providers]]
id = "speech"
description = "Vosk speech recognition"
url = "http://127.0.0.1:8768/transcribe"
method = "POST"
input = "file"
encoding = "raw"
content_type = "audio/wav"
health_path = "/health"
service = "speech"
text_pointer = "/text"
timeout_seconds = 180

[providers.response_fields]
"/text" = "string"
"/observations" = "array"
"/source_sha256" = "string"

[providers.launch]
windows = "adapters/speech/.venv/Scripts/python.exe"
unix = "adapters/speech/.venv/bin/python"
working_dir = ".."
args = ["adapters/speech/server.py", "--port", "8768"]
```

The working directory is relative to the config file; interpreter paths with directory components are relative to that working directory. Single-component interpreter names use PATH. Each launch uses a program and argument array rather than a shell command. Only loopback endpoints with a health path and service identity may declare a launch.

Loading configuration never starts processes, installs software, or sends network requests. Start service is an explicit action that executes the trusted configured program. Check service / contract probes the endpoint without sending source text or media. Invoke provider automatically performs the configured probe before uploading input. Stop service terminates only the process started by this workbench instance. A manually started or remote service is never stopped by the workbench. Stop workbench-owned services before reloading the registry. Owned processes are stopped when the workbench closes normally. Logs go to .provider-logs/<id>.log; an exited process is reported in the UI. Do not start a second instance on a port already occupied.

## Validation layers

1. Configuration: schema, unique IDs, URL scheme, method/input/encoding combination, headers, timeout, response field types, launch eligibility.
2. Launch: interpreter path, working directory, spawn errors, child exit status and log path.
3. Reachability: GET the configured same-origin health path with a short timeout.
4. Contract: for the bundled protocol, check service identity and schema version, advertised operation path, method, input kind, encoding, content type, declared response fields and text mapping.
5. Readiness: check installation/model paths and, for OCR, Tesseract executable and English trained data. These are shallow checks, not successful inference tests.
6. Invocation: HTTP status, response size, JSON parsing, required field presence/types and mapped text type.

A service that is reachable may still be unready. A ready service can still fail on an actual input or while loading a model. The client refuses to treat a failed contract as a successful observation. Results with successful response contracts remain in the session history. No arbitrary OpenAPI specification parsing or full JSON Schema validation is implemented.

The bundled services advertise one operation through GET /health using JSON fields schema, service, ready, problems and contracts. Each contract declares path, method, input, encoding, content_type and response_fields (JSON Pointer to type). Supported response types are string, array, object, number, boolean and null. Field types are shallow; array element shape, coordinate validity and model accuracy are not certified.

## Remote APIs

Omit launch for an independently hosted endpoint. Use HTTPS unless you explicitly accept insecure HTTP on a trusted network. A third-party service need not use our health protocol. Omit health_path for an API without a health route; use health_path without service for a generic JSON reachability check. Only set service when the endpoint implements the bundled contract advertisement. The client still validates configured response fields during actual calls.

Illustrative configuration; replace the URL and fields with the real API contract:

```toml
[[providers]]
id = "external-transcription"
description = "Remote speech recognition"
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

[providers.response_fields]
"/result/text" = "string"
```

The current client supports GET without input; POST raw text/file; POST JSON static fields plus an optional top-level text field; and POST multipart text/file with string static fields. Static nonsecret headers can be set in providers.headers. Use providers.header_env to map a header name to an environment variable or bearer_env for Authorization Bearer. Do not store credentials in the registry or endpoint URLs. Set environment variables before launching the workbench.

Other methods, arbitrary nested dynamic inputs, OAuth flows, streaming, binary outputs and asynchronous job APIs require additional adapters or client extensions. No input is automatically uploaded. Review the endpoint and potential fees/privacy implications. Redirects are disabled, input is limited to 32 MiB, and responses to 8 MiB. The local HTTP adapters bind only to 127.0.0.1 and are unauthenticated, not production-hardened servers.

## Integration and tests

The workbench can transfer extracted text to Language explicitly, retaining the provider JSON in history. OCR and speech text have derived byte coordinates rather than original pixel/time coordinates. Recognition outputs retain source SHA-256, coordinates and engine metadata as applicable. Cross-modal alignment, graphical overlays, automatic pipeline scheduling, persistent result storage and full proficiency evaluation are not implemented.

```sh
cargo test --features providers
cargo check --features gui --bin structural-english-gui
python -m unittest discover -s adapters -p "test_*.py"
```

The Rust tests cover configuration, a local HTTP fixture and required response fields. The Python smoke tests cover echo, health metadata, rejected media types and missing installations. Actual recognition inference and GUI operation require verification in the target environment.

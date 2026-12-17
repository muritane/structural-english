# Tesseract — reading text in images

Status: implemented adapter; OCR inference unverified in the publishing environment.

- Port: 8767
- Health: GET /health
- Operation: POST /ocr (raw image bytes, application/octet-stream)
- Response: text, observations (word boxes and engine scores), image_size_px, source_sha256

## Installation (Windows / Git Bash)

Install the native Tesseract executable and English trained data. See [Tesseract installation](https://tesseract-ocr.github.io/tessdoc/Installation.html) and [Windows installer information](https://github.com/UB-Mannheim/tesseract/wiki).

```sh
python -m venv adapters/ocr/.venv
adapters/ocr/.venv/Scripts/python.exe -m pip install -r adapters/ocr/requirements.txt
```

On Linux/macOS use python3 and adapters/ocr/.venv/bin/python. Install the native engine through your system's package manager.

If tesseract is not on PATH, set TESSERACT_CMD before starting the workbench or append "--tesseract", "C:/Program Files/Tesseract-OCR/tesseract.exe" to this provider's launch args in config/providers.toml. Adjust for the actual installed path.

Start service in the workbench, or manually:

```sh
adapters/ocr/.venv/Scripts/python.exe adapters/ocr/server.py --tesseract "C:/Program Files/Tesseract-OCR/tesseract.exe"
```

The check tests Python package presence, executable availability and English trained data. Invoke with an image, inspect the response and transfer extracted text to Language. Text is reconstructed from recognized lines, not a lossless image representation. OCR scores use the engine's 0–100 scale.

Reference: [pytesseract](https://github.com/madmaze/pytesseract). Handwriting, layout analysis and multi-page document rendering require further evaluation or adapters.

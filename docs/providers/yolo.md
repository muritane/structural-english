# YOLO — image object detection

Status: implemented adapter; model inference unverified in the publishing environment.

Purpose: candidate object classes, image pixel coordinates and detector scores. Not an identity resolver.

- Port: 8766
- Health: GET /health
- Operation: POST /detect (raw image bytes, application/octet-stream)
- Response: observations, image_size_px, source_sha256, model and engine metadata

## Installation (Windows / Git Bash)

From repository root, using a compatible 64-bit Python (3.11 is a reasonable starting point):

```sh
python -m venv adapters/yolo/.venv
adapters/yolo/.venv/Scripts/python.exe -m pip install -r adapters/yolo/requirements.txt
mkdir -p models
```

On Linux/macOS, substitute python3 and adapters/yolo/.venv/bin/python.

Download official detection weights yolo11n.pt from the model documentation or official assets release. Save to models/yolo11n.pt. Use trusted weights only. Review licensing before deployment.

- [Ultralytics installation](https://docs.ultralytics.com/quickstart/)
- [YOLO11 models](https://docs.ultralytics.com/models/yolo11/)
- [Result format](https://docs.ultralytics.com/modes/predict/)
- [Licensing](https://www.ultralytics.com/license)

Start service in the workbench, or run:

```sh
adapters/yolo/.venv/Scripts/python.exe adapters/yolo/server.py
```

For another weight file or confidence threshold, add --yolo-weights PATH or --confidence VALUE to the launch args in config/providers.toml. The adapter uses CPU and defaults to 0.25. It caches the model after the first invocation. Check service/contract, then select a PNG/JPEG and invoke. The readiness check verifies package availability and weight-file existence, not successful model loading.

Video detection, tracking, segmentation, depth and image-to-image relations are not implemented by this adapter.

# Video, detection and tracking

Status: planned, no configured executable endpoint.

Potential reuse: [FFmpeg](https://ffmpeg.org/) for decoding and stream extraction; [Ultralytics tracking](https://docs.ultralytics.com/modes/track/) for detections across frames. A provider should return frame timestamps, track identifiers, coordinates and confidence, retaining source and model versions. Track identity is an estimate, not proof of persistent real-world identity.

Actual video exercises may need event ordering, motion and relationships in addition to object detection and speech transcription. Select implementations after inspecting real assessment tasks. Streaming, video decoding, graphical overlays and cross-modal alignment are not implemented by the current workbench. No installation is required yet.

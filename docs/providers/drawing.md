# Drawing, painting and visual output

Status: planned, no configured executable endpoint.

Potential reuse: SVG or a local vector/raster rendering library for explicit drawing instructions; an existing drawing editor or canvas for human interaction. Prefer structured operations (shapes, positions, colors, strokes) when a task asks to draw, connect or color identifiable regions. A renderer should return an artifact and its source operations, not assert that the task was understood correctly.

Image generation could be a separate provider where an actual task requires it, but is not a substitute for controllable geometry or deterministic exercise evaluation. A task may need to evaluate the produced image against explicit constraints. Binary artifact display, canvas operations and image-output inspection are future extensions. No installation is required yet.

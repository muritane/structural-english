"""Small image decoder shared by vision providers; Pillow is optional per environment."""
import io

def image(data):
    from PIL import Image
    with Image.open(io.BytesIO(data)) as original:
        if original.width * original.height > 16_000_000:
            raise ValueError("Image exceeds 16 million pixels")
        return original.convert("RGB")

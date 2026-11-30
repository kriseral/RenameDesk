from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

output = Path("src-tauri/icons/icon.ico")
output.parent.mkdir(parents=True, exist_ok=True)

sizes = [16, 24, 32, 48, 64, 128, 256]
images = []
for size in sizes:
    image = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    radius = max(2, size // 5)
    draw.rounded_rectangle((1, 1, size - 2, size - 2), radius=radius, fill=(70, 105, 226, 255))

    font = None
    for font_path in (
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\msyh.ttc",
    ):
        try:
            font = ImageFont.truetype(font_path, max(8, int(size * 0.58)))
            break
        except OSError:
            continue

    text = "R"
    if font is None:
        bbox = draw.textbbox((0, 0), text)
    else:
        bbox = draw.textbbox((0, 0), text, font=font)
    text_width = bbox[2] - bbox[0]
    text_height = bbox[3] - bbox[1]
    position = ((size - text_width) / 2 - bbox[0], (size - text_height) / 2 - bbox[1] - max(0, size // 24))
    draw.text(position, text, fill=(255, 255, 255, 255), font=font)
    images.append(image)

images[-1].save(output, format="ICO", sizes=[(size, size) for size in sizes])
print(f"created {output} with sizes {sizes}")

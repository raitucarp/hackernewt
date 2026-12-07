"""Draw the made-up link-preview images and site icons the demo fixture uses.

    python docs/scripts/demo-media.py

Writes docs/demo/media/*.png. Needs Pillow. Every site here is invented for
the demo; the pictures are plain gradients and shapes, so they can be
regenerated at any time.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "demo" / "media"

# host or name -> (two gradient colours, letter for the icon)
SITES = {
    "driftwoodnotes.app": ((0x2B, 0x5D, 0x6E), (0xE8, 0xB0, 0x7A), "D"),
    "fernhollow.dev": ((0x1F, 0x4D, 0x3A), (0x7F, 0xC8, 0x8E), "F"),
    "lowtide.io": ((0x1B, 0x2A, 0x4A), (0x4F, 0x9D, 0xD6), "L"),
    "inkwell.press": ((0x2A, 0x1F, 0x3D), (0xB0, 0x8C, 0xE0), "I"),
    "tidepool.dev": ((0x0E, 0x3B, 0x4F), (0x46, 0xD1, 0xC4), "T"),
    "pebble-prof.dev": ((0x3A, 0x34, 0x2E), (0xD9, 0xC9, 0xA8), "P"),
    "lumenkit.dev": ((0x40, 0x1A, 0x0C), (0xF5, 0x8A, 0x3C), "L"),
    "orchardly.co": ((0x3B, 0x1E, 0x2B), (0xE5, 0x6B, 0x8A), "O"),
    "ferroushealth.com": ((0x2E, 0x22, 0x1C), (0xC8, 0x6F, 0x4A), "F"),
    "northpine.ai": ((0x16, 0x2C, 0x24), (0x5B, 0xB0, 0x86), "N"),
    "quillstack.com": ((0x24, 0x1E, 0x3A), (0x8E, 0x7B, 0xF0), "Q"),
    "tallgrassdata.com": ((0x33, 0x30, 0x14), (0xD8, 0xC5, 0x4A), "T"),
    "saltmarsh.app": ((0x1A, 0x30, 0x38), (0x9C, 0xD3, 0xD8), "S"),
    "wrenfield.ai": ((0x30, 0x1C, 0x14), (0xE0, 0x9A, 0x5E), "W"),
}

# file -> (site, headline, subline)
BANNERS = {
    "driftwood.png": ("driftwoodnotes.app", "Driftwood", "Notes that live in plain files"),
    "fernhollow-cache.png": ("fernhollow.dev", "40x faster builds", "Stop hashing timestamps"),
    "lowtide-wal.png": ("lowtide.io", "SQLite WAL", "A field guide"),
    "tidepool.png": ("tidepool.dev", "Tidepool", "Your Git history as a weather map"),
    "lumenkit.png": ("lumenkit.dev", "Lumenkit", "We're hiring Rust engineers"),
}


def font(size, bold=True):
    for name in (["segoeuib.ttf", "arialbd.ttf"] if bold else ["segoeui.ttf", "arial.ttf"]):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def gradient(size, a, b):
    w, h = size
    img = Image.new("RGB", size)
    px = img.load()
    for y in range(h):
        for x in range(w):
            t = (x / w * 0.6 + y / h * 0.4)
            px[x, y] = tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))
    return img


def icon(host):
    a, b, letter = SITES[host]
    img = gradient((64, 64), a, b)
    mask = Image.new("L", (64, 64), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, 63, 63), radius=14, fill=255)
    out = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    out.paste(img, (0, 0), mask)
    draw = ImageDraw.Draw(out)
    draw.text((32, 33), letter, font=font(38), fill=(255, 255, 255), anchor="mm")
    out.save(OUT / f"{host}.png", optimize=True)


def banner(file, host, headline, subline):
    a, b, _ = SITES[host]
    img = gradient((600, 315), a, b).resize((1200, 630), Image.BICUBIC)
    draw = ImageDraw.Draw(img, "RGBA")
    # Centred: cards crop previews to fit, so keep everything near the middle.
    for i, r in enumerate((300, 230, 160)):
        draw.ellipse((600 - r, 315 - r, 600 + r, 315 + r), outline=(255, 255, 255, 30 + i * 20), width=5)
    draw.text((600, 280), headline, font=font(84), fill=(255, 255, 255), anchor="mm")
    draw.text((600, 370), subline, font=font(38, bold=False), fill=(255, 255, 255, 225), anchor="mm")
    draw.text((600, 560), host, font=font(26), fill=(255, 255, 255, 170), anchor="mm")
    img.quantize(colors=96).save(OUT / file, optimize=True)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for host in SITES:
        icon(host)
    for file, args in BANNERS.items():
        banner(file, *args)
    print(f"wrote {len(SITES)} icons and {len(BANNERS)} banners to {OUT}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark premium dashboard, belt scatter map (a x e, log a)
with Neptune resonance bands, accent #93c5fd.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = (147, 197, 253)  # #93c5fd
COLORS = {"classical": (52, 211, 153), "resonant": ACCENT,
          "scattered": (244, 114, 182), "detached": (250, 204, 21)}
OBJECTS = [  # name, a AU, e, class (same approximate elements as the demo)
    ("Orcus", 39.40, 0.227, "resonant"), ("Pluto", 39.48, 0.249, "resonant"),
    ("Ixion", 39.74, 0.241, "resonant"), ("Varuna", 42.90, 0.052, "classical"),
    ("Haumea", 43.22, 0.195, "classical"), ("Quaoar", 43.69, 0.039, "classical"),
    ("Makemake", 45.56, 0.159, "classical"), ("Gonggong", 67.49, 0.506, "scattered"),
    ("Eris", 67.78, 0.440, "scattered"), ("Sedna", 506.0, 0.845, "detached"),
]
RESONANCES = [("3:2", 39.4), ("2:1", 47.8), ("5:2", 55.4)]


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 9, 20))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(4 + int(8 * y / H), 9 + int(14 * y / H), 20 + int(28 * y / H)))
    d.ellipse([760, -260, 1340, 300], fill=ACCENT + (52,))
    d.ellipse([-260, 430, 320, 960], fill=(37, 99, 235, 44))
    # deterministic starfield
    for k in range(90):
        x = (k * 137) % W
        y = (k * 89) % H
        r = 1 + (k % 3 == 0)
        d.ellipse([x, y, x + r, y + r], fill=(220, 238, 255, 90 + (k % 5) * 28))
    # top bar pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18), outline=ACCENT + (110,))
    d.text((72, 50), "ARA 1455 · Kuiper Belt Mapper", font=font(26, True), fill=(234, 244, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=ACCENT if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(7, 24, 46) if i == 0 else (220, 240, 250))
    d.text((52, 116), "Belt scatter map (a × e) · Neptune resonances", font=font(30, True), fill=(240, 250, 255))
    # hero scatter panel
    d.rounded_rectangle([48, 172, 812, 700], 32, fill=(255, 255, 255, 14), outline=ACCENT + (90,), width=2)
    x0, x1, y0, y1 = 128, 772, 248, 628  # plot: a 30..1000 log, e 0.9..0
    X = lambda a: x0 + (math.log10(a) - math.log10(30)) / (math.log10(1000) - math.log10(30)) * (x1 - x0)
    Y = lambda e: y1 - e / 0.9 * (y1 - y0)
    for lab, c in RESONANCES:
        d.rectangle([X(c - 1.2), y0, X(c + 1.2), y1], fill=ACCENT + (34,))
        d.text((X(c) - 34, y0 - 34), f"{lab} {c} AU", font=font(17, True), fill=ACCENT)
    for v in [30, 40, 50, 70, 100, 200, 500, 1000]:
        d.line([(X(v), y0), (X(v), y1)], fill=(255, 255, 255, 26))
        d.text((X(v) - 14, y1 + 10), str(v), font=font(16), fill=(169, 198, 232))
    for v in [0.0, 0.3, 0.6, 0.9]:
        d.line([(x0, Y(v)), (x1, Y(v))], fill=(255, 255, 255, 26))
        d.text((x0 - 44, Y(v) - 10), f"{v:.1f}", font=font(16), fill=(169, 198, 232))
    d.text((x0 + 190, y1 + 40), "semi-major axis a (AU, log scale)", font=font(17), fill=(169, 198, 232))
    for idx, (name, a, e, cls) in enumerate(OBJECTS):
        # points fade/scale in over the animation
        grow = min(1.0, max(0.0, t * 1.6 - idx * 0.05))
        r = 4 + 8 * grow
        cx, cy = X(a), Y(e)
        if name == "Pluto":
            d.ellipse([cx - r - 7, cy - r - 7, cx + r + 7, cy + r + 7], outline=ACCENT + (200,), width=3)
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=COLORS[cls], outline=(255, 255, 255), width=2)
        if grow > 0.5:
            d.text((cx + 15, cy - 10), name, font=font(17, True), fill=(255, 255, 255))
    d.rounded_rectangle([128, 672, 128 + int(644 * t), 684], 6, fill=ACCENT + (220,))
    # side cards
    cards = [("CLASSICAL", "4"), ("RESONANT 3:2", "3"), ("WIDEST Q", "Sedna")]
    for i, (lab, val) in enumerate(cards):
        y = 172 + i * 132
        d.rounded_rectangle([840, y, 1152, y + 112], 28, fill=(255, 255, 255, 16), outline=ACCENT + (80,))
        d.text((868, y + 18), lab, font=font(19, True), fill=ACCENT)
        d.text((868, y + 48), val, font=font(40, True), fill=(255, 255, 255))
    d.rounded_rectangle([840, 568, 1152, 700], 28, fill=(255, 255, 255, 16), outline=ACCENT + (80,))
    d.text((868, 586), "PLUTO · q 29.65 AU", font=font(19, True), fill=ACCENT)
    d.text((868, 618), "P 248.1 yr", font=font(36, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()

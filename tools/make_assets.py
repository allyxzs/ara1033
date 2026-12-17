#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL only), mirroring the
dark premium reserve UI: glass cards, amber accent, risk-matrix hero."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(ROOT, "assets")

BG = (7, 18, 12)
GLASS = (16, 34, 24)
LINE = (52, 84, 62)
TEXT = (238, 244, 234)
MUTED = (169, 189, 166)
AMBER = (245, 185, 66)
GREEN = (74, 222, 128)
RED = (240, 86, 74)

FACTORS = [
    ("Habitat loss", 48, AMBER, "3 x 4"),
    ("Invasive species", 64, RED, "4 x 4"),
    ("Poaching", 40, AMBER, "2 x 5"),
    ("Climate stress", 60, RED, "3 x 5"),
]


def font(size, bold=False):
    names = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    for name in names:
        if os.path.exists(name):
            return ImageFont.truetype(name, size)
    return ImageFont.load_default()


def frame(t=1.0, w=1280, h=800):
    """t in 0..1 animates bars/overall counting up and traffic lights pulsing."""
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img, "RGBA")
    # Amber/green glows
    for cx, cy, r, color in [(1120, -60, 420, (245, 185, 66, 42)),
                             (-80, 820, 460, (29, 92, 58, 70))]:
        for i in range(r, 0, -18):
            d.ellipse([cx - i, cy - i, cx + i, cy + i],
                      fill=color[:3] + (max(4, color[3] - i // 14),))
    d.text((48, 36), "ARA 1033 · ", font=font(42, True), fill=TEXT)
    x = 48 + d.textlength("ARA 1033 · ", font=font(42, True))
    d.text((x, 36), "Biodiversity Guardian", font=font(42, True), fill=AMBER)
    d.text((48, 94), "Local risk matrix — probability x impact, traffic lights, prevention first.",
           font=font(21), fill=MUTED)
    # Language pills
    px = w - 300
    d.rounded_rectangle([px, 36, px + 252, 84], 24, fill=GLASS, outline=LINE, width=2)
    for i, label in enumerate(["EN", "PT", "ES"]):
        bx = px + 8 + i * 80
        if i == 0:
            d.rounded_rectangle([bx, 42, bx + 72, 78], 18, fill=AMBER)
            d.text((bx + 20, 50), label, font=font(20, True), fill=(32, 21, 3))
        else:
            d.text((bx + 20, 50), label, font=font(20, True), fill=TEXT)
    # Overall card
    d.rounded_rectangle([48, 150, 380, 470], 26, fill=GLASS, outline=LINE, width=2)
    d.text((78, 178), "Overall reserve risk", font=font(22), fill=MUTED)
    overall = round(57 * t)
    d.text((78, 214), str(overall), font=font(118, True), fill=AMBER)
    x = 78 + d.textlength(str(overall), font=font(118, True))
    d.text((x + 8, 292), "/100", font=font(34, True), fill=MUTED)
    d.rounded_rectangle([78, 366, 218, 406], 20, fill=(245, 185, 66, 46))
    d.text((104, 374), "MEDIUM", font=font(20, True), fill=AMBER)
    d.text((78, 424), "Vale do Amanhecer Reserve", font=font(19), fill=MUTED)
    # Matrix card
    d.rounded_rectangle([404, 150, 1232, 470], 26, fill=GLASS, outline=LINE, width=2)
    d.text((434, 172), "Risk matrix", font=font(26, True), fill=TEXT)
    pulse = 0.75 + 0.25 * math.sin(t * math.pi * 6)
    for i, (name, score, color, pi) in enumerate(FACTORS):
        cx = 434 + (i % 2) * 398
        cy = 220 + (i // 2) * 118
        d.rounded_rectangle([cx, cy, cx + 382, cy + 104], 18,
                            fill=(5, 14, 9), outline=LINE, width=1)
        r = int(10 * pulse) if color == RED else 10
        d.ellipse([cx + 20 - r, cy + 30 - r, cx + 20 + r, cy + 30 + r], fill=color)
        d.text((cx + 42, cy + 16), name, font=font(22, True), fill=TEXT)
        d.text((cx + 300, cy + 12), str(round(score * t)), font=font(30, True), fill=color)
        d.rounded_rectangle([cx + 20, cy + 62, cx + 362, cy + 80], 9, fill=(255, 255, 255, 26))
        bw = int(342 * score / 100 * t)
        if bw > 18:
            d.rounded_rectangle([cx + 20, cy + 62, cx + 20 + bw, cy + 80], 9, fill=color)
        d.text((cx + 20, cy + 84), f"probability x impact  {pi}", font=font(15), fill=MUTED)
    # Alerts + actions
    d.rounded_rectangle([48, 494, 620, 748], 26, fill=GLASS, outline=LINE, width=2)
    d.text((78, 518), "Alerts above threshold (60)", font=font(24, True), fill=TEXT)
    for i, (name, score) in enumerate([("Invasive species", 64), ("Climate stress", 60)]):
        y = 566 + i * 72
        d.rounded_rectangle([78, y, 590, y + 56], 12, fill=(240, 86, 74, 30))
        d.rectangle([78, y, 84, y + 56], fill=RED)
        d.text((102, y + 14), f"{name}  ·  {score}/100", font=font(22, True), fill=TEXT)
    d.rounded_rectangle([644, 494, 1232, 748], 26, fill=GLASS, outline=LINE, width=2)
    d.text((674, 518), "Prioritized prevention actions", font=font(24, True), fill=TEXT)
    actions = [
        "1 · Invasive species — survey entry points,",
        "     remove stands before seeding",
        "2 · Climate stress — protect water refuges",
        "     and shade corridors for the dry season",
        "3 · Habitat loss — restore degraded edges,",
        "     connect habitat corridors",
    ]
    for i, line in enumerate(actions):
        d.text((674, 562 + i * 30), line, font=font(20),
               fill=AMBER if line[1:2] == "·" else TEXT)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    frame(1.0).save(os.path.join(ASSETS, "print.png"))
    frames = [frame(t / 23) for t in range(24)]
    frames += [frame(1.0)] * 6
    frames[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets/print.png and assets/demo.gif written")


if __name__ == "__main__":
    main()

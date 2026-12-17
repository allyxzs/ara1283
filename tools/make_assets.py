#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#a3e635"; ACCENT2 = "#65a30d"; BG = (10, 18, 6)
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=tuple(min(255, int(BG[i] + (26 if i == 1 else 14) * y / H)) for i in range(3)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT) + (52,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT2) + (42,))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), "ARA 1283 - Meeting Assistant", font=font(26, True), fill=(245,250,240))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(20,26,8) if i == 0 else (235,240,225))
    d.text((52, 118), "Notes in - minutes and actions out", font=font(30, True), fill=(248,250,240))
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255,255,255,16), outline=(255,255,255,50), width=2)
    steps = [("1", "CAPTURE", "DECISION: / ACTION: @owner"),
             ("2", "EXTRACT", "decisions - actions - risks"),
             ("3", "ASSIGN", "owners, due dates, overdue"),
             ("4", "SEND", "follow-up draft + checklist")]
    for i, (n, name, desc) in enumerate(steps):
        y = 226 + i * 112
        if i < 3:
            d.line([(128, y + 62), (128, y + 112)], fill=hx(ACCENT) + (200,), width=5)
        r = 30 + int(3 * math.sin(t * 6.28 + i))
        d.ellipse([128 - r, y - r + 30, 128 + r, y + r + 30], fill=hx(ACCENT), outline=(255,255,255), width=3)
        d.text((120, y + 14), n, font=font(28, True), fill=(20, 34, 4))
        d.rounded_rectangle([196, y - 6, 656, y + 72], 22, fill=(255,255,255,14), outline=hx(ACCENT) + (140,), width=2)
        d.text((222, y + 4), name, font=font(26, True), fill=(255,255,255))
        d.text((222, y + 38), desc, font=font(20), fill=(220, 240, 190))

    cards = [('MINUTES AUTOMATED / YR', '2,336 min'), ('ACTIONS TRACKED', '6'), ('OVERDUE FLAGGED', '1')]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y + 112], 28, fill=(255,255,255,18), outline=(255,255,255,45))
        d.text((762, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y + 48), val, font=font(38, True), fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__": main()

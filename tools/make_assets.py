#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 835 (PIL, offline)."""
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
PONTOS = [(22, 38, "Praça"), (38, 55, "Mercado"), (55, 68, "Ponte"),
          (72, 30, "Mirante"), (88, 18, "Farol"), (30, 78, "Pousada")]


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf",
             "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
            try:
                return ImageFont.truetype(base + nome, tamanho)
            except OSError:
                pass
    return ImageFont.load_default()


def cena(visiveis=6):
    img = Image.new("RGB", (1200, 750), (61, 44, 23))
    d = ImageDraw.Draw(img)
    d.rectangle([50, 40, 1150, 710], fill=(243, 229, 189), outline=(138, 106, 53), width=5)
    d.rectangle([72, 62, 1128, 688], outline=(176, 141, 79), width=2)
    for x in (72, 1104):  # rolos do pergaminho
        d.rectangle([x, 40, x + 24, 710], fill=(169, 130, 74))
        for y in range(40, 710, 26):
            d.line([x, y, x + 24, y], fill=(138, 106, 53), width=3)
    # colinas e rio
    for i in range(6):
        cx = 180 + i * 170
        d.arc([cx - 95, 130, cx + 95, 260], 180, 360, fill=(154, 123, 69), width=3)
    rio = [(110 + i * 98, 585 + int(math.sin(i * 1.7) * 36)) for i in range(11)]
    d.line(rio, fill=(91, 143, 168), width=20, joint="curve")
    d.line(rio, fill=(169, 203, 218), width=5)
    # caminhos de terra
    for i in range(4):
        y = 240 + i * 95
        for x in range(130, 1060, 34):
            d.line([x, y, x + 14, y], fill=(201, 168, 106), width=6)
    # arvoredos
    for i in range(22):
        x = 140 + (i * 173) % 920
        y = 210 + (i * 97) % 360
        d.polygon([(x, y), (x + 11, y - 26), (x + 22, y)], fill=(125, 155, 87), outline=(92, 116, 62))
    px = lambda x: 130 + x / 100 * 940
    py = lambda y: 150 + y / 100 * 460
    rota = [PONTOS[i] for i in (0, 1, 2, 3, 4)][:max(0, min(5, visiveis))]
    if len(rota) >= 2:
        pts = [(px(x), py(y)) for x, y, _ in rota]
        for a, b in zip(pts, pts[1:]):
            passos = 14
            for k in range(0, passos, 2):
                t0, t1 = k / passos, (k + 1) / passos
                d.line([a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0,
                        a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1],
                       fill=(178, 58, 46), width=6)
    for i, (x, y, nome) in enumerate(PONTOS[:visiveis]):
        cx, cy = px(x), py(y)
        d.line([cx, cy, cx, cy - 34], fill=(110, 84, 38), width=3)
        d.ellipse([cx - 19, cy - 72, cx + 19, cy - 34], fill=(178, 58, 46), outline=(243, 229, 189), width=3)
        d.text((cx, cy - 53), str(i + 1), font=fonte(22, True), fill=(255, 248, 230), anchor="mm")
        d.text((cx, cy + 24), nome, font=fonte(22), fill=(76, 58, 23), anchor="mm")
    # cartela + rosa dos ventos
    d.rectangle([380, 78, 820, 132], fill=(248, 239, 207), outline=(138, 106, 53), width=3)
    d.text((600, 105), "VILA DO FAROL", font=fonte(34, True), fill=(76, 58, 23), anchor="mm")
    cx, cy = 185, 178
    d.ellipse([cx - 48, cy - 48, cx + 48, cy + 48], outline=(138, 106, 53), width=2)
    for dx, dy, rot in [(0, -56, "N"), (56, 0, "L"), (0, 56, "S"), (-56, 0, "O")]:
        d.polygon([(cx, cy), (cx + dx, cy + dy), (cx + dy // 4, cy + dx // 4)], fill=(138, 106, 53))
        d.text((cx + dx * 1.35, cy + dy * 1.35), rot, font=fonte(22, True), fill=(76, 58, 23), anchor="mm")
    d.text((130, 662), "LEGENDA  1 Praça · 2 Mercado · 3 Ponte · 4 Mirante · 5 Farol · 6 Pousada",
           font=fonte(21), fill=(92, 71, 31))
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena(6).save(assets / "print.png")
    quadros = [cena(n).resize((800, 500)) for n in (1, 2, 3, 4, 5, 6, 6)]
    quadros[0].save(assets / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=550, loop=0)
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()

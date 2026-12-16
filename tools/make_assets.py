#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (960x540) com PIL.

Reflete a UI real: azul profundo, faixa de fusos âmbar, cartões de
vidro, verde/amarelo discretos e números grandes da demo.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 960, 540
FUNDO, VIDRO, BORDA = (4, 16, 31), (10, 38, 71), (70, 130, 200)
TEXTO, SUAVE = (234, 244, 255), (147, 180, 216)
VERDE, AMARELO, AZUL = (47, 191, 113), (255, 210, 63), (61, 155, 255)
PAINEL = [("Beatriz", "Lisboa, Portugal", "12:00–22:00"),
          ("Rafael", "Toronto, Canadá", "09:00–20:00"),
          ("Camila", "Nagoya, Japão", "09–10 e 21–22"),
          ("João Pedro", "Berlim, Alemanha", "13:00–22:00"),
          ("Larissa", "Sydney, Austrália", "09:00–12:00")]
RITUAIS = [("Aniversário do pai", "Larissa · 2026-12-18", "2d"),
           ("Aniversário da mãe", "Beatriz · 2026-12-20", "4d"),
           ("Chamada de domingo", "Rafael · 2026-12-21", "5d"),
           ("Natal por vídeo", "João Pedro · 2026-12-25", "9d")]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = "/usr/share/fonts/truetype/dejavu/" + nome
    return ImageFont.truetype(caminho, tamanho) if os.path.exists(caminho) \
        else ImageFont.load_default()


def cena(fase):
    img = Image.new("RGB", (L, A), FUNDO)
    dr = ImageDraw.Draw(img, "RGBA")
    dr.ellipse([560, -260, 1160, 240], fill=(13, 58, 110, 120))
    dr.ellipse([-220, 330, 320, 760], fill=(6, 53, 31, 100))
    dr.text((36, 26), "ARA 274 · Diáspora Conectada", font=fonte(30, True), fill=TEXTO)
    dr.text((36, 64), "Vínculos de quem vive fora do país — fusos e rituais",
            font=fonte(16), fill=SUAVE)
    for i, rotulo in enumerate(("Fusos", "Rituais", "Vínculos")):
        x = 660 + i * 96
        cor = VERDE if i == 0 else VIDRO
        dr.rounded_rectangle([x, 28, x + 86, 60], 16, fill=cor, outline=BORDA)
        dr.text((x + 43, 44), rotulo, font=fonte(13, i == 0),
                fill=(3, 36, 15) if i == 0 else SUAVE, anchor="mm")
    dr.rounded_rectangle([36, 96, 610, 504], 24, fill=VIDRO + (215,), outline=BORDA, width=2)
    for i, (valor, rotulo) in enumerate((("6", "membros"), ("5", "países"), ("9", "rituais"))):
        x = 66 + i * 150
        dr.text((x, 112), valor, font=fonte(42, True), fill=(TEXTO, VERDE, AMARELO)[i])
        dr.text((x + 2, 160), rotulo, font=fonte(14), fill=SUAVE)
    # faixa de fusos: dia na terra natal (9h-21h em UTC-3)
    for h in range(24):
        origem = (h - 3) % 24
        x = 66 + h * 21
        cor = (245, 166, 35) if 9 <= origem <= 21 else (6, 26, 51)
        dr.rounded_rectangle([x, 196, x + 17, 232], 5, fill=cor)
    marcador = 66 + (fase * 2 % 24) * 21
    dr.polygon([(marcador + 8, 240), (marcador + 2, 252), (marcador + 14, 252)], fill=AMARELO)
    dr.text((66, 258), "00h UTC", font=fonte(11), fill=SUAVE)
    dr.text((540, 258), "23h", font=fonte(11), fill=SUAVE)
    y = 292
    dr.text((66, y), "Janelas de ligação", font=fonte(18, True), fill=TEXTO)
    y += 34
    for nome, onde, janela in PAINEL:
        dr.text((66, y), nome, font=fonte(15, True), fill=TEXTO)
        dr.text((66, y + 20), onde, font=fonte(12), fill=SUAVE)
        dr.text((580, y + 4), janela, font=fonte(17, True), fill=AMARELO, anchor="ra")
        y += 42
    dr.rounded_rectangle([634, 96, 924, 504], 24, fill=VIDRO + (215,), outline=BORDA, width=2)
    dr.text((654, 116), "Rituais próximos", font=fonte(18, True), fill=TEXTO)
    y = 156
    for ritual, detalhe, faltam in RITUAIS:
        dr.text((654, y), ritual, font=fonte(14, True), fill=TEXTO)
        dr.text((654, y + 22), detalhe, font=fonte(12), fill=SUAVE)
        dr.text((904, y), faltam, font=fonte(20, True), fill=VERDE, anchor="ra")
        y += 72
    dr.text((654, 470), "127.0.0.1:2740", font=fonte(12), fill=SUAVE)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("print.png e demo.gif gerados (960x540, 12 quadros)")


if __name__ == "__main__":
    main()

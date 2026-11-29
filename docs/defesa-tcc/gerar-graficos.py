#!/usr/bin/env python3
"""Regenera os gráficos TikZ das distribuições da avaliação."""
from pathlib import Path
import json

ROOT = Path(__file__).resolve().parent
data = json.loads((ROOT / "resultados.json").read_text(encoding="utf-8"))
colors = ["notaUm", "notaDois", "notaTres", "notaQuatro", "notaCinco"]
groups = [("utilizacao", data[:3]), ("visualizacao", data[3:5]), ("utilidade", data[5:])]
assert len(data) == 8
for name, items in groups:
    lines = [r"\begin{tikzpicture}[x=0.42cm,y=1cm,font=\small]"]
    for k, item in enumerate(items):
        label, counts = item["rotulo"], item["contagens"]
        assert len(counts) == 5 and sum(counts) == 16
        assert all(isinstance(v, int) and v >= 0 for v in counts)
        y = (len(items) - 1 - k) * .97
        lines.append(r"\node[anchor=west,font=\small] at (0,%.2f) {%s};" % (y + .33, label))
        start = 0
        for j, v in enumerate(counts):
            if v:
                lines.append(r"\fill[%s] (%d,%.2f) rectangle (%d,%.2f);" % (colors[j], start, y - .17, start + v, y + .17))
                lines.append(r"\node[text=%s,font=\scriptsize] at (%.2f,%.2f) {%d};" % ("white" if j in [0, 4] else "black", start + v / 2, y, v))
                start += v
        lines.append(r"\node[anchor=west,font=\small] at (16.5,%.2f) {\textbf{%d/16} com nota 4 ou 5};" % (y, sum(counts[3:])))
    for tick in [0, 4, 8, 12, 16]:
        lines.append(r"\node[font=\scriptsize,below] at (%d,-.3) {%d};" % (tick, tick))
    lines.append(r"\node[font=\scriptsize] at (8,-.85) {Número de respostas};")
    for j, color in enumerate(colors):
        x = j * 5.3
        lines.append(r"\fill[%s] (%.2f,-1.5) rectangle (%.2f,-1.24);" % (color, x, x + .55))
        lines.append(r"\node[anchor=west,font=\scriptsize] at (%.2f,-1.37) {Nota %d};" % (x + .75, j + 1))
    lines.append(r"\end{tikzpicture}")
    (ROOT / "fig" / f"resultados-{name}.tikz").write_text("\n".join(lines) + "\n", encoding="utf-8")

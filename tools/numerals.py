"""Write site/src/light/numerals.json: the outlines of the digits 3, 6 and 0 of Geist, overlaps merged, in units of the capital height.
usage: python tools/numerals.py
"""
import json
import math

import pathops
from fontTools.pens.basePen import decomposeQuadraticSegment
from fontTools.ttLib import TTFont

from source import CRATE, ROOT

OUT = ROOT / "site" / "src" / "light" / "numerals.json"
FONT = CRATE / "assets" / "fonts" / "Geist-Bold.woff2"
PLACES = 5
LEAST = 0.5


def pieces(glyph, glyphs, scale):
    """The outline as M, L and Q records, pieces shorter than `LEAST` font units left out."""
    path = pathops.Path()
    glyph.draw(path.getPen(glyphSet=glyphs))
    path.simplify(fix_winding=True)
    path.convertConicsToQuads()
    out, at = [], None

    def add(verb, *points):
        nonlocal at
        if verb == "M" or math.dist(at, points[-1]) >= LEAST:
            out.append([verb, *(round(n * scale, PLACES) for point in points for n in point)])
            at = points[-1]

    for verb, points in path.segments:
        if verb == "moveTo":
            add("M", points[0])
            start = points[0]
        elif verb == "lineTo":
            add("L", points[0])
        elif verb == "qCurveTo":
            for control, to in decomposeQuadraticSegment(points):
                add("Q", control, to)
        elif verb in ("closePath", "endPath"):
            if math.dist(at, start) >= LEAST:
                add("L", start)
            out[-1][-2:] = [round(n * scale, PLACES) for n in start]
        else:
            raise ValueError(f"a piece of kind {verb}")
    return out


def main():
    font = TTFont(FONT)
    glyphs, names, scale = font.getGlyphSet(), font.getBestCmap(), 1 / font["OS/2"].sCapHeight
    digits = {digit: glyphs[names[ord(digit)]] for digit in "360"}
    text = json.dumps({digit: {"width": round(glyph.width * scale, PLACES), "pieces": pieces(glyph, glyphs, scale)} for digit, glyph in digits.items()})
    OUT.write_text(text + "\n", encoding="utf-8", newline="\n")
    print({digit: len(record["pieces"]) for digit, record in json.loads(text).items()})


if __name__ == "__main__":
    main()

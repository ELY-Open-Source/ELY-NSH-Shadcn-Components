"""Tile gallery shots into one sheet, light and dark side by side.
usage: python tools/sheet.py DIR OUT.png 0001,0013 [columns] [suffix]
"""
import sys
from pathlib import Path

from PIL import Image

GAP, CELL = 12, 760


def main():
    folder, out, numbers = Path(sys.argv[1]), sys.argv[2], sys.argv[3].split(",")
    columns, suffix = int(sys.argv[4]) if len(sys.argv) > 4 else 2, sys.argv[5] if len(sys.argv) > 5 else ""
    pairs = []
    for number in numbers:
        shots = [Image.open(folder / f"{number}-{scheme}{suffix}.png").convert("RGB") for scheme in ("light", "dark") if (folder / f"{number}-{scheme}{suffix}.png").exists()]
        pair = Image.new("RGB", (sum(s.width for s in shots), max(s.height for s in shots)), "#888888")
        x = 0
        for shot in shots:
            pair.paste(shot, (x, 0))
            x += shot.width
        pairs.append(pair.resize((CELL, round(pair.height * CELL / pair.width)), Image.LANCZOS))
    heights, places = [0] * columns, []
    for pair in pairs:
        column = heights.index(min(heights))
        places.append((column * (CELL + GAP), heights[column]))
        heights[column] += pair.height + GAP
    sheet = Image.new("RGB", (columns * (CELL + GAP), max(heights)), "#ff00aa")
    for pair, place in zip(pairs, places):
        sheet.paste(pair, place)
    sheet.save(out)
    print(out, sheet.size)


if __name__ == "__main__":
    main()

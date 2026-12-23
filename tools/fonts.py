"""Build the Geist faces of style/tokens.json: one static, subset woff2 per weight.
usage: python tools/fonts.py    # needs fonttools and brotli
"""
import hashlib
import io
import urllib.parse
import urllib.request

import tokens
from source import CRATE, rel

FONTS = CRATE / "assets" / "fonts"
COMMIT = "ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9"
DIGESTS = {
    "ofl/geist/Geist[wght].ttf": "73894e0448cae90a92b6c2f8732b7bb9acb7b94c418bff559dad4a18e1de9659",
    "ofl/geistmono/GeistMono[wght].ttf": "d00e590b8eb3a59acc329b2d044fd143ae935090b7da33199ebee27cc7de8196",
    "ofl/geist/OFL.txt": "1781d2806a07d91c4edf4740b88449fab7d0eadad53f7c351b94cd4d4eb8c00f",
}
UNICODES = [*range(0x20, 0x7F), *range(0xA0, 0x180), *range(0x2010, 0x2070), 0x20AC, *range(0x2190, 0x2200),
            *range(0x2200, 0x2300), *range(0x2300, 0x2400), *range(0x25A0, 0x2600), 0x2713, 0x2715, 0x2717]
STYLES = {400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}


def fetch(path):
    url = f"https://raw.githubusercontent.com/google/fonts/{COMMIT}/{urllib.parse.quote(path)}"
    data = urllib.request.urlopen(url, timeout=60).read()
    if (digest := hashlib.sha256(data).hexdigest()) != DIGESTS[path]:
        raise ValueError(f"{path}: sha256 is {digest}")
    return data


def build(data, family, weight):
    from fontTools import subset
    from fontTools.ttLib import TTFont
    from fontTools.varLib import instancer

    font = instancer.instantiateVariableFont(TTFont(io.BytesIO(data)), {"wght": weight}, updateFontNames=True)
    options = subset.Options()
    options.flavor, options.layout_features, options.name_IDs = "woff2", ["*"], ["*"]
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=UNICODES)
    subsetter.subset(font)
    font.flavor = "woff2"
    target = FONTS / f"{family.replace(' ', '')}-{STYLES[weight]}.woff2"
    font.save(target)
    print(rel(target), target.stat().st_size)


def main():
    FONTS.mkdir(parents=True, exist_ok=True)
    for face in tokens.load()[0]["font"].values():
        data = fetch(face["file"])
        for weight in face["weights"]:
            build(data, face["value"], weight)
    (FONTS / "OFL.txt").write_bytes(fetch("ofl/geist/OFL.txt"))


if __name__ == "__main__":
    main()

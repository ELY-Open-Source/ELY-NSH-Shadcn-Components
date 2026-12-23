"""CSS colors as linear channels: parsing, compositing, WCAG contrast and OKLCH lightness moves."""
import math
import re

HEX = re.compile(r"#([0-9a-fA-F]{6})([0-9a-fA-F]{2})?$")
OKLCH = re.compile(r"oklch\(([\d.]+) ([\d.]+) ([\d.]+)(?: / ([\d.]+)%)?\)$")
STEP = 0.002


def to_linear(channel):
    return channel / 12.92 if channel <= 0.04045 else ((channel + 0.055) / 1.055) ** 2.4


def to_srgb(channel):
    channel = min(1.0, max(0.0, channel))
    return channel * 12.92 if channel <= 0.0031308 else 1.055 * channel ** (1 / 2.4) - 0.055


def from_oklch(light, chroma, hue):
    a, b = chroma * math.cos(math.radians(hue)), chroma * math.sin(math.radians(hue))
    l, m, s = ((light + x * a + y * b) ** 3 for x, y in ((0.3963377774, 0.2158037573), (-0.1055613458, -0.0638541728), (-0.0894841775, -1.2914855480)))
    return (4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s)


def to_oklch(rgb):
    r, g, b = rgb
    l, m, s = (math.cbrt(x) for x in (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b, 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b,
                                     0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b))
    light = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s
    a, b = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s
    return light, math.hypot(a, b), math.degrees(math.atan2(b, a)) % 360


def parse(text):
    """`(rgb, alpha)` with `rgb` in linear light."""
    if found := HEX.match(text):
        return tuple(to_linear(int(found[1][i:i + 2], 16) / 255) for i in (0, 2, 4)), int(found[2] or "ff", 16) / 255
    if found := OKLCH.match(text):
        return from_oklch(*map(float, found.groups()[:3])), float(found[4] or 100) / 100
    raise ValueError(f"unknown color {text}")


def to_hex(rgb, alpha=1.0):
    text = "#" + "".join(f"{round(to_srgb(c) * 255):02x}" for c in rgb)
    return text if alpha >= 1 else text + f"{round(alpha * 255):02x}"


def luminance(text):
    rgb, alpha = parse(text)
    if alpha < 1:
        raise ValueError(f"{text} is translucent")
    return sum(weight * min(1, max(0, c)) for weight, c in zip((0.2126, 0.7152, 0.0722), rgb))


def over(text, background, alpha):
    """`text` at `alpha` over an opaque `background`, blended as screens do: in sRGB."""
    channels = zip(parse(text)[0], parse(background)[0])
    return to_hex([to_linear(to_srgb(a) * alpha + to_srgb(b) * (1 - alpha)) for a, b in channels])


def contrast(a, b):
    low, high = sorted((luminance(a), luminance(b)))
    return (high + 0.05) / (low + 0.05)


def fit(text, backgrounds, minimum, alpha=1.0):
    """`text` itself, or the nearest OKLCH lightness of its hue and chroma that holds `minimum` on every background, drawn at `alpha`."""
    light, chroma, hue = to_oklch(parse(text)[0])
    step = -STEP if luminance(backgrounds[0]) > 0.18 else STEP
    candidate = to_hex(parse(text)[0])
    while min(contrast(over(candidate, b, alpha), b) for b in backgrounds) < minimum:
        light += step
        if not 0 <= light <= 1:
            raise ValueError(f"{text} cannot reach {minimum} on {backgrounds}")
        candidate = to_hex(from_oklch(light, chroma, hue))
    return candidate

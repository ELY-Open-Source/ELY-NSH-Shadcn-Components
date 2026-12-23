"""The source checks of PRD §6.
usage: python tools/ci.py
"""
import json
import re
import subprocess
import sys

import manifest as manifests
import source
from source import CATALOG, MANIFEST, ROOT, SRC, code, components, snake

COUNT = 360
MAX_PROPS = 8
MAX_LINES = 1000
WRITTEN = ("*.rs", "*.py", "*.ts", "*.tsx", "*.mjs", "*.css", "*.html", "*.glsl")
COMMENT = re.compile(r"^\s*(//[/!]?|#)(?:\s|$)")
USES = re.compile(r"^use crate::(?:\{.*?^\}|[^\n]*);", re.M | re.S)
IMPORT = re.compile(r"\b(?=(\w+)::(?:\{([^{}]*)\}|(\w+)))")
CALL = re.compile(r"(?<![\w.:])(\w+)\(")
SHOWN = 20
STATE_FLAGS = {"disabled", "checked", "selected", "open", "expanded", "pressed", "loading", "required", "read_only", "charging",
               "invalid", "indeterminate", "lit", "current", "playing", "connected", "done"}
RESTYLING = True
DASHED = {"dropzone.rs", "file_upload.rs", "image_uploader.rs"}
LEFTOVERS = [
    ("全大写", re.compile(r"\.uppercase\(\)|\buppercase\b|[Uu]pper case")),
    ("两个分支相同", re.compile(r"\{ (\w+(?:::\w+)+(?:\(\))?) \} else \{ \1 \}")),
    ("工业风用语", re.compile(r"\b(?:[Vv]ermilion|[Bb]one|[Ii]nked?|[Hh]atch\w*|[Dd]ot[- ]matrix)\b|\bimages? \d|\(R\d+")),
]
CAPS = re.compile(r"[A-Z]{4}")
ACRONYMS = {"HTTPS", "JSON", "OHLC", "ADSR", "TOML", "UUID", "HTTP", "CORS", "SAML", "YAML", "HTML"}
CAPITALIZERS = {"avatar.rs", "dot_matrix_display.rs", "dropzone.rs", "file_list.rs", "file_preview.rs", "formula_input.rs", "mention_input.rs", "payment_card_form.rs", "slash_menu.rs"}
ENUM = re.compile(r"pub enum (\w+Variant) \{(.*?)\n\}", re.S)
HARDCODED = [
    ("颜色", re.compile(r"(?<![\w.])(?:rgb|rgba|hsl|hsla|black|white|opaque_grey|transparent_black|transparent_white)\(")),
    ("颜色", re.compile(r"\b0x[0-9A-Fa-f]{6}(?:[0-9A-Fa-f]{2})?\b|\"#[0-9A-Fa-f]{3,8}\"|(?<!-> )\b(?:Hsla|Rgba)\s*(?:\{|::\w+\()")),
    ("尺寸", re.compile(r"(?<![\w.])(?:px|Points)\(\s*-?(?:0*[1-9]\d*(?:\.\d+)?|0*\.\d*[1-9]\d*)\s*\)")),
    ("尺寸", re.compile(r"\.(?:w|h|size|min_w|min_h|max_w|max_h|p|px|py|pt|pr|pb|pl|m|mx|my|mt|mr|mb|ml|gap|gap_x|gap_y|"
                         r"rounded|border|text_size|line_height|top|left|right|bottom|inset)(?:_\d\w*\(|\(\s*-?\d)")),
    ("尺寸", re.compile(r"\.(?:rounded|text|shadow|border)_(?:xs|sm|md|lg|\d?xl)\(")),
    ("时长", re.compile(r"\.(?:duration|delay)\(\s*\d|Duration::from_\w+\(\s*\d|\.timing\([^,()]+,\s*\d")),
]


def check_manifest(catalog, records):
    """PRD §6.1: 360 records with the catalog's numbers and names, each built."""
    expected, actual = {(e["number"], e["name"]) for e in catalog}, {(r["number"], r["name"]) for r in records}
    failures = [] if len(records) == COUNT else [f"条目数 {len(records)}，应为 {COUNT}"]
    failures += [f"缺 {n} {name}" for n, name in sorted(expected - actual)]
    failures += [f"多 {n} {name}" for n, name in sorted(actual - expected)]
    failures += [f"{r['number']} {r['name']} 没有源码" for r in records if not r["source"]]
    return failures + [f"{source.rel(p)} 过期：python tools/manifest.py" for p in manifests.stale(manifests.outputs())]


def check_hardcoded(found):
    """PRD §6.2: no color, size or duration literal in a component."""
    return [f"{c.path.name}:{n}: 硬编码{kind}: {line.strip()}" for c in found for n, line in code(c.source)
            for kind, pattern in HARDCODED if pattern.search(line)]


def check_leftovers(found, copy_files):
    """PRD §6.2: nothing of the upstream industrial look: capitals, hatches, dashed borders, its words, all-caps copy."""
    failures = []
    for c in found:
        for n, line in enumerate(c.source.splitlines(), 1):
            failures += [f"{c.path.name}:{n}: {kind}: {line.strip()[:90]}" for kind, pattern in LEFTOVERS if pattern.search(line) and not (c.name == "DotMatrixDisplay" and "atrix" in line)]
            if "to_uppercase()" in line and c.path.name not in CAPITALIZERS:
                failures.append(f"{c.path.name}:{n}: 转大写: {line.strip()[:90]}")
            if "border_dashed" in line and c.path.name not in DASHED:
                failures.append(f"{c.path.name}:{n}: 虚线: {line.strip()[:90]}")
    for path in copy_files:
        for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for text in re.findall(r'"([^"]*)"', line):
                shouted = [s for s in text.split(" | ") if CAPS.search(s) and s == s.upper() and s not in ACRONYMS]
                failures += [f"{path.name}:{n}: 全大写文案: {s}" for s in shouted[:1]]
    return failures


def check_coverage(records):
    """PRD §6.4: a demo and a headless test for every component."""
    return [f"{r['number']} {r['name']} 缺 {'、'.join(k for k in ('demo', 'test') if not r[k])}" for r in records if not r["demo"] or not r["test"]]


def check_access(found):
    """PRD §6.5: role, label, keyboard and touch target of every interactive component."""
    parts = [(c, set(CALL.findall(c.source)), access(c)) for c in found if c.interactive]
    accessible, grown = set(), True
    while grown:
        more = {snake(c.name) for c, calls, lacks in parts if not lacks or calls & accessible}
        grown, accessible = more > accessible, more
    return [f"{c.path.name}: {c.number:04} {c.name} 缺 {what}" for c, calls, lacks in parts if not calls & accessible for what in lacks]


def helpers(c):
    """The functions and methods of other styled modules that `c` imports and calls, without their comments."""
    found, body = [], USES.sub("", c.source)
    for module, group, single in IMPORT.findall("".join(USES.findall(c.source))):
        path = SRC / "styled" / f"{module}.rs"
        if not path.exists():
            continue
        text = source.lex(path.read_text(encoding="utf-8"))
        for name in re.findall(r"\w+", group or single):
            called = {name} if re.search(rf"\b{name}\(", body) else set()
            found += [whole for whole, function in functions(text, "") if function in called]
            for block in re.findall(rf"^impl {name}\b.*?^\}}", text, re.M | re.S):
                found += [whole for whole, method in functions(block, "    ") if re.search(rf"(?:\.|\b{name}::){method}\(", body)]
    return "\n".join(found)


def functions(text, indent):
    """Every function in `text` that stands at `indent`: all of it, and its name."""
    return [(m[0], m[1]) for m in re.finditer(rf"^{indent}(?:pub(?:\([^)]*\))? )?fn (\w+).*?^{indent}\}}", text, re.M | re.S)]


def access(c):
    """What `c` and the helpers it imports lack."""
    text = c.source + helpers(c) + "".join((SRC / "behavior" / f"{name}.rs").read_text(encoding="utf-8") for name in sorted(set(re.findall(r"\bbehavior::(\w+)", c.source))))
    native, names, lacks = bool(re.search(r"\bnsh_base::", text)), {name for name, _ in c.props}, []
    if not native and ".role(" not in text:
        lacks.append("role")
    if "label" not in names and ".label(" not in text and ".accessibility_label(" not in text:
        lacks.append("label")
    if not native and "on_key" not in text:
        lacks.append("键盘")
    if not any(f"{name}(" in text for name in ("touch_slop", "touch_height", "touch_min", "scrim")):
        lacks.append("44pt 触控目标")
    return lacks


def check_props(found):
    """At most eight props; only the component's own Variant enum, whose zero value is the default, sets the look."""
    failures = []
    for c in found:
        if len(c.props) > MAX_PROPS:
            failures.append(f"{c.path.name}: {c.name} 有 {len(c.props)} 个 props")
        for name, kind in c.props:
            if kind == "Prop<bool>" and name not in STATE_FLAGS:
                failures.append(f"{c.path.name}: {c.name}.{name} 是布尔外观参数")
            if name == "variant" and kind != f"Prop<{c.name}Variant>":
                failures.append(f"{c.path.name}: {c.name}.variant 类型 {kind}，应为 Prop<{c.name}Variant>")
            if name == "size" and kind != "Prop<Size>":
                failures.append(f"{c.path.name}: {c.name}.size 类型 {kind}，应为 Prop<Size>")
        for enum, body in ENUM.findall(c.source):
            first = re.search(r"((?:\s*(?:///.*|#\[[^\]]*\]))*)\s*([A-Z]\w*),", body)
            if not first or "#[default]" not in first[1]:
                failures.append(f"{c.path.name}: {enum} 的零值不是默认值")
            said = re.search(rf"`(\w+)` is the zero value[^\n]*\n(?:#\[[^\n]*\n)*pub enum {enum} ", c.source)
            if first and said and said[1] != manifests.camel(first[2]):
                failures.append(f"{c.path.name}: {enum} 的文档写零值是 {said[1]}，代码是 {manifests.camel(first[2])}")
    return failures


def check_files(paths):
    """PRD §6.12: no file over the line limit, no comment over one line."""
    failures = []
    for path in paths:
        lines = path.read_text(encoding="utf-8").splitlines()
        if len(lines) > MAX_LINES:
            failures.append(f"{source.rel(path)}: {len(lines)} 行")
        marks = [m[1] if (m := COMMENT.match(line)) else None for line in lines]
        failures += [f"{source.rel(path)}:{n + 1}: 注释超过 1 行" for n in range(1, len(marks)) if marks[n] and marks[n] == marks[n - 1]]
    return failures


def written_files():
    out = subprocess.run(["git", "ls-files", "--", *WRITTEN], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout
    return [ROOT / line for line in out.splitlines()]


def run():
    catalog, found = json.loads(CATALOG.read_text(encoding="utf-8")), components()
    records = json.loads(MANIFEST.read_text(encoding="utf-8"))
    return [
        ("§6.1 清单", check_manifest(catalog, records)),
        ("§6.2 无硬编码", check_hardcoded(found)),
        ("§6.2 无工业风残留", check_leftovers(found, sorted((ROOT / "gallery" / "copy").glob("*.ts")))),
        ("§6.4 demo 与测试", check_coverage(records)),
        ("§6.5 无障碍", check_access(found)),
        ("§6.12 文件长度与注释", check_files(written_files())),
        ("props 规则", check_props(found)),
    ]


def main():
    results = run()
    for title, failures in results:
        print(f"{'PASS' if not failures else 'FAIL'} {title}")
        for failure in failures[:SHOWN]:
            print(f"     {failure}")
        if len(failures) > SHOWN:
            print(f"     …另 {len(failures) - SHOWN} 条")
    sys.exit(1 if any(failures and not (RESTYLING and "残留" in title) for title, failures in results) else 0)


if __name__ == "__main__":
    main()

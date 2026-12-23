"""The components declared in the crate: number, name, props and whether they are interactive."""
import re
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "catalog.json"
MANIFEST = ROOT / "manifest.json"
CRATE = ROOT / "crates" / "ely-shadcn"
SRC = CRATE / "src"
GENERATED = {"tokens.rs", "themes.rs"}

HEADER = re.compile(r"^//! (\d{4}) ([A-Z][A-Za-z0-9]*):", re.M)
COMPONENT = re.compile(r"#\[component\]\s*pub fn (\w+)\(([^)]*)\)")
PROPS = re.compile(r"pub struct (\w+)Props \{(.*?)\n\}", re.S)
FIELD = re.compile(r"^\s*pub (\w+): (.+),$", re.M)
LEXEME = re.compile(r"""r(#*)"[\s\S]*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\\n])'|(?P<comment>//[^\n]*|/\*[\s\S]*?\*/)""")
SNAKE = re.compile(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])")
HANDLER = re.compile(r"\.on_(?:press|long_press|key\w*|pointer_\w+|mouse_\w+|drag\w*|change|scroll)\(|(?<![\w.:])on_key\(")


@dataclass
class Component:
    number: int
    name: str
    path: Path
    source: str
    interactive: bool
    props: list = field(default_factory=list)


def snake(name):
    return SNAKE.sub("_", name).lower()


def rel(path):
    return path.relative_to(ROOT).as_posix()


def lex(text):
    """Rust `text` with comments blanked, lines kept."""
    def blank(match):
        return re.sub(r"[^\n]", " ", match[0]) if match["comment"] is not None else match[0]
    return LEXEME.sub(blank, text)


def code(text):
    """Lines of `text` without comments, numbered from 1."""
    return list(enumerate(lex(text).splitlines(), 1))


def parse(path, source):
    header, component = HEADER.search(source), COMPONENT.search(source)
    if not header and not component:
        return None
    if not header or not component:
        raise ValueError(f"{path}: a component file needs both `//! NNNN Name:` and `#[component] pub fn Name`")
    if header[2] != component[1]:
        raise ValueError(f"{path}: header names {header[2]}, the component is {component[1]}")
    props = PROPS.search(source)
    fields = FIELD.findall(props[2]) if props and props[1] == header[2] else []
    interactive = "Scope<" in component[2] or bool(HANDLER.search(lex(source)))
    return Component(int(header[1]), header[2], path, source, interactive, fields)


def source_files():
    return [p for p in sorted(SRC.rglob("*.rs")) if p.name not in GENERATED]


def components():
    parsed = (parse(path, path.read_text(encoding="utf-8")) for path in source_files())
    return [component for component in parsed if component]

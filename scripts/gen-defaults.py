#!/usr/bin/env python3
"""Write the engine's defaults into the header and every wrapper.

`crates/qvp-core/src/defaults.rs` (and the passage limits in `passage.rs`) is the only place a
value is changed. Run this after a change; `--check` writes nothing and fails if a copy differs.
Each file keeps its own spelling of the constant: only the value is written.
"""
from __future__ import annotations

import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CORE = ROOT / "crates/qvp-core/src/defaults.rs"
HEADER = "crates/qvp-ffi/include/qvp.h"
HEADER_COPY = "packages/android/qvp/src/main/cpp/qvp.h"
LITERAL = r"0x[0-9a-fA-F]+|-?[0-9]+(?:\.[0-9]+)?"


def parity():
    spec = importlib.util.spec_from_file_location("check_parity", ROOT / "scripts/check-parity.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def core_value(name: str, path: Path = CORE) -> str:
    """The literal of one constant of the core, without digit separators or a type suffix."""
    m = re.search(rf"\bconst {name}\s*:\s*\w+\s*=\s*([0-9a-fA-Fx_.]+)", path.read_text())
    if not m:
        sys.exit(f"{path.relative_to(ROOT)} has no constant {name}")
    return m.group(1).replace("_", "")


def number(literal: str) -> float:
    return float(int(literal, 16)) if literal.lower().startswith("0x") else float(literal)


def spelled(value: str, like: str) -> str:
    """`value` written as `like` is: hexadecimal stays hexadecimal, and a number that already
    has the value keeps its spelling."""
    if number(value) == number(like):
        return like
    if like.lower().startswith("0x"):
        return f"0x{int(number(value)):08x}"
    text = f"{number(value):g}"
    return text + ".0" if "." in like and "." not in text else text


def put(text: str, pattern: str, value: str, where: str) -> str:
    """Write `value` over group 1 of the first match of `pattern`."""
    m = re.search(pattern, text)
    if not m:
        sys.exit(f"{where}: nothing to write for /{pattern}/")
    a, b = m.span(1)
    return text[:a] + spelled(value, m.group(1)) + text[b:]


def main() -> int:
    check = "--check" in sys.argv[1:]
    p = parity()
    names = list(p.header_defaults())
    values = {name: core_value(name) for name in names}
    wanted: dict[str, str] = {}

    def text_of(path: str) -> str:
        return wanted.get(path) or (ROOT / path).read_text()

    for path in (HEADER, HEADER_COPY):
        text = text_of(path)
        for name in names:
            text = put(text, rf"#define QVP_DEFAULT_{name}\s+({LITERAL})", values[name], path)
        wanted[path] = text

    for site, path in p.DEFAULT_SITES.items():
        if site == "core":
            continue
        text = text_of(path)
        start = next((text.index(m) for m in ("QvpDefaults", "DEFAULTS = ") if m in text), 0)
        head, body = text[:start], text[start:]
        for name in names:
            camel = name.split("_")[0].lower() + "".join(w.capitalize() for w in name.split("_")[1:])
            pattern = rf"\b(?:{name}|{camel})\b(?:\s*:\s*[A-Za-z0-9<>]+)?\s*[=:]\s*({LITERAL})"
            body = put(body, pattern, values[name], f"{path} {name}")
        wanted[path] = head + body

    passage = ROOT / "crates/qvp-core/src/passage.rs"
    css = lambda name, digits: "#" + f"{int(number(values[name])):08x}"[:digits]
    text = text_of("web/lite-passage.mjs")
    for name in ("MAX_SURAH", "MAX_AYAH", "MAX_WORDS"):
        text = put(text, rf"\b{name} = ([0-9]+)", core_value(name, passage), "web/lite-passage.mjs")
    text = put(text, r"\bMAX_STRETCH = ([0-9.]+)", values["REFLOW_MAX_STRETCH"], "web/lite-passage.mjs")
    wanted["web/lite-passage.mjs"] = re.sub(r"\bINK = '#[0-9a-f]+'", f"INK = '{css('INK', 6)}'", text)
    text = re.sub(r"\bINK = '#[0-9a-f]+'", f"INK = '{css('INK', 6)}'", text_of("web/lite.mjs"))
    wanted["web/lite.mjs"] = re.sub(r"\bHIGHLIGHT_BAND = '#[0-9a-f]+'", f"HIGHLIGHT_BAND = '{css('HIGHLIGHT_BAND', 8)}'", text)

    stale = [path for path, text in wanted.items() if text != (ROOT / path).read_text()]
    for path in stale:
        if not check:
            (ROOT / path).write_text(wanted[path])
        print(f"{'stale' if check else 'wrote'}  {path}")
    if not stale:
        print(f"ok    {len(names)} defaults are the core's in {len(wanted)} files")
    elif check:
        print("run scripts/gen-defaults.py")
    return 1 if check and stale else 0


if __name__ == "__main__":
    sys.exit(main())

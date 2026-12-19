#!/usr/bin/env python3
"""Capture, verify and update the nsh-glyph L0 snapshot matrix."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
APP = ROOT / "examples" / "snapshots"
GOLD = APP / "l0"
OUT = APP / ".out"
RAW = OUT / "raw"
DIFFS = OUT / "diffs"
MATRIX_PATH = GOLD / "matrix.json"

STATES = ["default", "hover", "focus", "disabled", "selected", "invalid"]
THEMES = ["light", "dark", "mono"]

THEME_CONFIG = {
    "light": {
        "id": "ascii",
        "scheme": "light",
        "file": ROOT / "src/theme/themes/ascii/theme.json",
        "mode": "light",
    },
    "dark": {
        "id": "ascii",
        "scheme": "dark",
        "file": ROOT / "src/theme/themes/ascii/theme.json",
        "mode": "dark",
    },
    "mono": {
        "id": "monochrome",
        "scheme": "light",
        "file": ROOT / "src/theme/themes/monochrome/theme.json",
        "mode": "light",
    },
}

ROLE_TOKENS = [
    "foreground",
    "background",
    "card",
    "popover",
    "primary",
    "primary-foreground",
    "secondary",
    "secondary-foreground",
    "muted",
    "muted-foreground",
    "accent",
    "accent-foreground",
    "destructive",
    "border",
    "input",
    "ring",
]

FILE_NAMES = {
    "light": {
        "tui": "tui.txt",
        "cells": "tui.cells.json",
        "tui.80x24": "tui.80x24.txt",
        "cells.80x24": "tui.80x24.cells.json",
        "gui": "gui.png",
    },
    "dark": {
        "tui": "dark.tui.txt",
        "cells": "dark.tui.cells.json",
        "tui.80x24": "dark.tui.80x24.txt",
        "cells.80x24": "dark.tui.80x24.cells.json",
        "gui": "dark.gui.png",
    },
    "mono": {
        "tui": "mono.tui.txt",
        "cells": "mono.tui.cells.json",
        "tui.80x24": "mono.tui.80x24.txt",
        "cells.80x24": "mono.tui.80x24.cells.json",
        "gui": "mono.gui.png",
    },
}


def load_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def state_reason(entry, dialect: str) -> str | None:
    if isinstance(entry, str):
        return entry
    return entry.get(dialect)


def load_matrix():
    return load_json(MATRIX_PATH)


def component_names(matrix) -> list[str]:
    return list(matrix["components"].keys())


def captures(matrix, dialect: str):
    result = []
    for component in component_names(matrix):
        for state in STATES:
            entry = matrix["components"][component].get(state)
            if entry is None:
                raise SystemExit(f"matrix is missing {component}/{state}")
            if state_reason(entry, dialect) is not None:
                continue
            for theme in THEMES:
                result.append((component, state, theme))
    return result


def theme_palette(theme_key: str) -> dict[str, str]:
    config = THEME_CONFIG[theme_key]
    data = load_json(config["file"])
    mode = data["cssVars"][config["mode"]]
    return {role: mode[role].lower() for role in ROLE_TOKENS}


def stdout_role(raw: str, field: str, palette: dict[str, str]) -> str:
    value = raw.lower()
    if value == "reset":
        return "foreground" if field == "fg" else "background"
    if value in ("#4f46e5", "#8f9bff", "blue", "lightblue"):
        return "primary"
    if value in ("red", "lightred"):
        return "destructive"
    if value in ("yellow", "lightyellow"):
        return "accent-foreground"
    if value in ("darkgray", "gray"):
        return "muted-foreground" if field == "fg" else "secondary"
    if value in ("white", "lightgray"):
        return "foreground" if field == "fg" else "background"
    if value in ("black",):
        return "background" if field == "fg" else "foreground"
    if value in ("green", "lightgreen"):
        return "primary" if field == "fg" else "secondary"
    if value in ("cyan", "lightcyan", "magenta", "lightmagenta"):
        return "primary" if field == "fg" else "secondary"
    for role, token in palette.items():
        if value == token:
            return role
    raise SystemExit(
        f"unmapped TUI {field} color {raw!r}: it must be a terminal semantic "
        "or a glyph theme token"
    )


def trim_row(row) -> str:
    symbols = [cell["symbol"] for cell in row]
    while symbols and symbols[-1] in (" ", ""):
        symbols.pop()
    return "".join(symbols)


def convert_cells(raw, theme_key: str, width: int, height: int):
    if raw.get("format") != "nsh-tui-cells":
        raise SystemExit(f"not an nsh-tui-cells frame: {raw.get('format')!r}")
    rows = raw["rows"]
    if len(rows) != height or any(len(row) != width for row in rows):
        raise SystemExit(
            f"expected {width}x{height} cells, got "
            f"{len(rows[0]) if rows else 0}x{len(rows)}"
        )
    palette = theme_palette(theme_key)
    config = THEME_CONFIG[theme_key]
    lines = []
    out_rows = []
    for row in rows:
        lines.append(trim_row(row))
        runs = []
        for col, cell in enumerate(row):
            modifiers = set(cell.get("modifiers") or [])
            style = {
                "bold": "bold" in modifiers,
                "dim": "dim" in modifiers,
                "reverse": "reversed" in modifiers,
                "underline": "underlined" in modifiers
                or cell.get("underline") not in (None, "reset"),
            }
            run = {
                "fg": stdout_role(cell.get("fg", "reset"), "fg", palette),
                "bg": stdout_role(cell.get("bg", "reset"), "bg", palette),
                **style,
            }
            if runs and runs[-1]["_key"] == json.dumps(run, sort_keys=True):
                runs[-1]["len"] += 1
            else:
                runs.append({"col": col, "len": 1, "_key": json.dumps(run, sort_keys=True), **run})
        for run in runs:
            run.pop("_key", None)
        out_rows.append({"text": lines[-1], "runs": runs})
    frame = "\n".join(lines) + "\n"
    document = {
        "format": "nsh-glyph-roles",
        "version": 1,
        "width": width,
        "height": height,
        "theme": config["id"],
        "scheme": config["scheme"],
        "palette": palette,
        "rows": out_rows,
    }
    return frame.encode("utf-8"), (
        json.dumps(document, indent=2, ensure_ascii=False) + "\n"
    ).encode("utf-8")


def png_mode_name(theme_key: str) -> str:
    return theme_key


def raw_tui_path(component: str, state: str, theme: str, width: int, height: int) -> Path:
    return RAW / "tui" / f"{component}__{state}__{theme}__{width}x{height}.json"


def raw_gui_path(component: str, state: str, theme: str) -> Path:
    return RAW / "gui" / f"{component}__{state}__{theme}.png"


def build_artifacts(matrix, targets) -> dict[str, bytes]:
    artifacts: dict[str, bytes] = {}
    if "tui" in targets:
        for component, state, theme in captures(matrix, "tui"):
            names = FILE_NAMES[theme]
            for (width, height, key) in (
                (120, 40, "tui"),
                (80, 24, "tui.80x24"),
            ):
                raw_path = raw_tui_path(component, state, theme, width, height)
                if not raw_path.exists():
                    raise SystemExit(f"missing TUI capture: {raw_path}")
                raw = load_json(raw_path)
                frame, cells = convert_cells(raw, theme, width, height)
                artifacts[f"{component}/{state}/{names[key]}"] = frame
                cells_key = "cells" if key == "tui" else "cells.80x24"
                artifacts[f"{component}/{state}/{names[cells_key]}"] = cells
    if "gui" in targets:
        for component, state, theme in captures(matrix, "gui"):
            raw_path = raw_gui_path(component, state, theme)
            if not raw_path.exists():
                raise SystemExit(f"missing GUI capture: {raw_path}")
            data = raw_path.read_bytes()
            width, height = png_dimensions(data)
            if (width, height) != (1200, 800):
                raise SystemExit(
                    f"{raw_path}: expected a 1200x800 screenshot, got {width}x{height}"
                )
            artifacts[f"{component}/{state}/{FILE_NAMES[theme]['gui']}"] = data
    return dict(sorted(artifacts.items()))


def expected_golden_paths(matrix) -> dict[str, str]:
    paths: dict[str, str] = {}
    for component, state, theme in captures(matrix, "tui"):
        names = FILE_NAMES[theme]
        for key in ("tui", "cells", "tui.80x24", "cells.80x24"):
            paths[f"{component}/{state}/{names[key]}"] = "tui"
    for component, state, theme in captures(matrix, "gui"):
        paths[f"{component}/{state}/{FILE_NAMES[theme]['gui']}"] = "gui"
    return paths


def fill_from_goldens(matrix, targets, artifacts: dict[str, bytes]):
    expected = expected_golden_paths(matrix)
    for relative, dialect in expected.items():
        if dialect in targets or relative in artifacts:
            continue
        path = GOLD / relative
        if not path.exists():
            raise SystemExit(f"missing golden for untouched target: {path}")
        artifacts[relative] = path.read_bytes()
    return dict(sorted(artifacts.items()))


def png_dimensions(data: bytes) -> tuple[int, int]:
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit("not a PNG screenshot")
    return struct.unpack(">II", data[16:24])


def png_decode(data: bytes):
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    pos = 8
    idat = bytearray()
    width = height = color_type = bit_depth = None
    while pos < len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        kind = data[pos + 4 : pos + 8]
        body = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            (
                width,
                height,
                bit_depth,
                color_type,
                _compression,
                _filter,
                interlace,
            ) = struct.unpack(">IIBBBBB", body)
            if bit_depth != 8 or interlace != 0 or color_type not in (2, 6):
                raise ValueError(
                    f"unsupported PNG (depth {bit_depth}, type {color_type}, interlace {interlace})"
                )
        elif kind == b"IDAT":
            idat.extend(body)
        elif kind == b"IEND":
            break
    channels = 4 if color_type == 6 else 3
    raw = zlib.decompress(bytes(idat))
    stride = width * channels
    rows = []
    previous = bytearray(stride)
    offset = 0
    for _ in range(height):
        filter_type = raw[offset]
        offset += 1
        line = bytearray(raw[offset : offset + stride])
        offset += stride
        if filter_type == 1:
            for i in range(channels, stride):
                line[i] = (line[i] + line[i - channels]) & 0xFF
        elif filter_type == 2:
            for i in range(stride):
                line[i] = (line[i] + previous[i]) & 0xFF
        elif filter_type == 3:
            for i in range(stride):
                left = line[i - channels] if i >= channels else 0
                line[i] = (line[i] + ((left + previous[i]) >> 1)) & 0xFF
        elif filter_type == 4:
            for i in range(stride):
                left = line[i - channels] if i >= channels else 0
                above = previous[i]
                upper_left = previous[i - channels] if i >= channels else 0
                pa = abs(above - upper_left)
                pb = abs(left - upper_left)
                pc = abs(left + above - 2 * upper_left)
                predictor = (
                    left if (pa <= pb and pa <= pc) else (above if pb <= pc else upper_left)
                )
                line[i] = (line[i] + predictor) & 0xFF
        elif filter_type != 0:
            raise ValueError(f"unsupported PNG filter {filter_type}")
        rows.append(line)
        previous = line
    return width, height, channels, rows


def png_encode(width: int, height: int, rows: list[bytes]) -> bytes:
    def chunk(kind: bytes, body: bytes) -> bytes:
        return (
            struct.pack(">I", len(body))
            + kind
            + body
            + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)
        )

    raw = b"".join(b"\x00" + bytes(row) for row in rows)
    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 6))
        + chunk(b"IEND", b"")
    )


def gui_diff(expected: bytes, actual: bytes):
    ew, eh, ec, erows = png_decode(expected)
    aw, ah, ac, arows = png_decode(actual)
    if (ew, eh) != (aw, ah):
        return None, f"size mismatch: expected {ew}x{eh}, got {aw}x{ah}"
    diff_rows = []
    changed = 0
    first = None
    for y in range(eh):
        row = bytearray()
        for x in range(ew):
            e = bytes(erows[y][x * ec : x * ec + 3])
            a = bytes(arows[y][x * ac : x * ac + 3])
            if e != a:
                changed += 1
                if first is None:
                    first = (
                        x,
                        y,
                        "#" + e.hex(),
                        "#" + a.hex(),
                    )
                row.extend((255, 0, 255))
            else:
                lum = (a[0] * 30 + a[1] * 59 + a[2] * 11) // 100
                gray = 214 + lum * 41 // 255
                row.extend((gray, gray, gray))
        diff_rows.append(row)
    if first is None:
        return None, "pixels match (PNG encoding differs)"
    return png_encode(ew, eh, diff_rows), (
        f"first pixel diff at ({first[0]},{first[1]}): "
        f"expected {first[2]}, got {first[3]}; {changed} pixels differ"
    )


def first_line_difference(expected: bytes, actual: bytes):
    try:
        e_lines = expected.decode("utf-8").splitlines()
        a_lines = actual.decode("utf-8").splitlines()
    except UnicodeDecodeError:
        for i, (left, right) in enumerate(zip(expected, actual)):
            if left != right:
                return i + 1, f"byte {left:#04x}", f"byte {right:#04x}"
        return min(len(expected), len(actual)) + 1, "<end>", "<end>"
    for i in range(max(len(e_lines), len(a_lines))):
        e = e_lines[i] if i < len(e_lines) else "<missing line>"
        a = a_lines[i] if i < len(a_lines) else "<missing line>"
        if e != a:
            return i + 1, e, a
    return None


def build_manifest(matrix, artifacts: dict[str, bytes]):
    matrix_out = {}
    applicable = {"tui": 0, "gui": 0}
    for component in component_names(matrix):
        states_out = {}
        for state in STATES:
            entry = matrix["components"][component].get(state)
            if entry is None:
                raise SystemExit(f"matrix is missing {component}/{state}")
            dialect_out = {}
            for dialect in ("tui", "gui"):
                reason = state_reason(entry, dialect)
                if reason is None:
                    dialect_out[dialect] = {"status": "applicable"}
                    applicable[dialect] += 1
                else:
                    dialect_out[dialect] = {"status": "n/a", "reason": reason}
            states_out[state] = dialect_out
        matrix_out[component] = states_out
    files = {}
    for relative, data in artifacts.items():
        files[relative] = {
            "sha256": hashlib.sha256(data).hexdigest(),
            "bytes": len(data),
        }
    return {
        "schema": 1,
        "matrix": "matrix.json",
        "coordinate": {
            "tui": {
                "width": 120,
                "height": 40,
                "narrow": {"width": 80, "height": 24},
                "formats": ["txt", "cells.json"],
            },
            "gui": {"width": 1200, "height": 800, "formats": ["png"]},
        },
        "themes": {
            key: {
                "id": THEME_CONFIG[key]["id"],
                "scheme": THEME_CONFIG[key]["scheme"],
                "files": FILE_NAMES[key],
            }
            for key in THEMES
        },
        "applicability": {
            "themes": THEMES,
            "dialects": ["tui", "gui"],
            "components": matrix_out,
        },
        "summary": {
            "components": len(component_names(matrix)),
            "states": len(STATES),
            "applicable": applicable,
            "files": len(artifacts),
        },
        "files": files,
    }


def run_capture(targets):
    if DIFFS.exists():
        shutil.rmtree(DIFFS)
    for target in targets:
        path = RAW / target
        if path.exists():
            shutil.rmtree(path)
        path.mkdir(parents=True, exist_ok=True)
    if "tui" in targets:
        subprocess.run(
            [
                "nsh",
                "test",
                "examples/snapshots",
                "--target",
                "tui",
                "--filter",
                "snapshot: L0 TUI",
            ],
            cwd=ROOT,
            check=True,
        )
    if "gui" in targets:
        subprocess.run(
            [
                "nsh",
                "test",
                "examples/snapshots",
                "--target",
                "linux",
                "--headless",
                "--filter",
                "snapshot: L0 GUI",
            ],
            cwd=ROOT,
            check=True,
        )


def write_goldens(artifacts: dict[str, bytes], manifest: dict):
    for component in component_names(load_matrix()):
        target = GOLD / component
        if target.exists():
            shutil.rmtree(target)
    for relative, data in artifacts.items():
        path = GOLD / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    (GOLD / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def report_text_diff(label: str, expected: bytes, actual: bytes):
    diff = first_line_difference(expected, actual)
    if diff is None:
        print(f"FAIL {label}: bytes differ", file=sys.stderr)
        return
    line, e, a = diff
    print(f"FAIL {label}", file=sys.stderr)
    print(f"  first difference at line {line}", file=sys.stderr)
    print(f"  expected: {e!r}", file=sys.stderr)
    print(f"  actual:   {a!r}", file=sys.stderr)


def check_goldens(artifacts: dict[str, bytes], manifest: dict):
    failures = 0
    for relative, actual in artifacts.items():
        path = GOLD / relative
        label = f"examples/snapshots/l0/{relative}"
        if not path.exists():
            print(f"FAIL {label}: missing golden", file=sys.stderr)
            failures += 1
            if failures >= 1:
                return False
            continue
        expected = path.read_bytes()
        if expected == actual:
            continue
        if relative.endswith(".png"):
            diff_png, message = gui_diff(expected, actual)
            if diff_png is None and message.startswith("pixels match"):
                continue
            diff_path = DIFFS / relative
            if diff_png is not None:
                diff_path.parent.mkdir(parents=True, exist_ok=True)
                diff_path.write_bytes(diff_png)
            print(f"FAIL {label}: {message}", file=sys.stderr)
            if diff_png is not None:
                print(
                    f"  diff image: {diff_path.relative_to(ROOT)}",
                    file=sys.stderr,
                )
        else:
            report_text_diff(label, expected, actual)
        return False
    expected_files = set(artifacts)
    if GOLD.exists():
        for path in sorted(GOLD.rglob("*")):
            if not path.is_file() or path == MATRIX_PATH or path.name == "manifest.json":
                continue
            relative = path.relative_to(GOLD).as_posix()
            if relative not in expected_files:
                print(
                    f"FAIL examples/snapshots/l0/{relative}: golden is not in the matrix",
                    file=sys.stderr,
                )
                return False
    manifest_path = GOLD / "manifest.json"
    expected_manifest = (
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n"
    ).encode("utf-8")
    if not manifest_path.exists():
        print(
            "FAIL examples/snapshots/l0/manifest.json: missing manifest",
            file=sys.stderr,
        )
        return False
    if manifest_path.read_bytes() != expected_manifest:
        report_text_diff(
            "examples/snapshots/l0/manifest.json",
            expected_manifest,
            manifest_path.read_bytes(),
        )
        return False
    print(f"OK: {len(artifacts)} snapshot artifacts match")
    return True


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["check", "update"], nargs="?", default="check")
    parser.add_argument(
        "--targets",
        default="tui,gui",
        help="comma-separated dialects to run (default: tui,gui)",
    )
    parser.add_argument(
        "--no-run",
        action="store_true",
        help="reuse the captures already in examples/snapshots/.out/raw",
    )
    args = parser.parse_args()
    targets = [item.strip() for item in args.targets.split(",") if item.strip()]
    for target in targets:
        if target not in ("tui", "gui"):
            raise SystemExit(f"unknown target {target!r}")
    if args.mode == "update" and (
        os.environ.get("CI") or os.environ.get("GITHUB_ACTIONS")
    ):
        raise SystemExit("--update is refused in CI; only commit reviewed goldens")
    if args.mode == "update" and sorted(targets) != ["gui", "tui"]:
        raise SystemExit("--update needs both targets: tui,gui")
    matrix = load_matrix()
    if not args.no_run:
        run_capture(targets)
    artifacts = build_artifacts(matrix, targets)
    if args.mode == "check":
        artifacts = fill_from_goldens(matrix, targets, artifacts)
    manifest = build_manifest(matrix, artifacts)
    if args.mode == "update":
        write_goldens(artifacts, manifest)
        print(f"updated {len(artifacts)} snapshot artifacts and manifest")
        return 0
    ok = check_goldens(artifacts, manifest)
    if not ok:
        print(
            "hint: run `python3 examples/snapshots/tools/snapshot.py update` "
            "locally after reviewing the visual diff",
            file=sys.stderr,
        )
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())

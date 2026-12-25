#!/usr/bin/env python3
"""Generate SVGs and the Rust icon inventory from SimpMusic's Compose vectors."""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT.parent / "composeApp/src/commonMain/kotlin/com/maxrave/simpmusic/ui/icon"
ASSETS = ROOT / "assets/icons"
RUST = ROOT / "src/icons/generated.rs"
COMMANDS = {
    "moveTo": ("M", 2), "lineTo": ("L", 2), "horizontalLineTo": ("H", 1),
    "verticalLineTo": ("V", 1), "quadTo": ("Q", 4), "reflectiveQuadTo": ("T", 2),
    "curveTo": ("C", 6), "reflectiveCurveTo": ("S", 4), "arcTo": ("A", 7),
    "close": ("Z", 0),
}
COLORED = {"BaselineDownloaded": "baseline_downloaded", "BaselineFavorite24": "baseline_favorite_24"}


def commands(body):
    for row in body.splitlines():
        row = row.strip()
        if not row or row.startswith("//"):
            continue
        name, args = re.fullmatch(r"(\w+)\((.*)\)", row).groups()
        op, size = COMMANDS[name.removesuffix("Relative")]
        if name.endswith("Relative"):
            op = op.lower()
        values = [float(x.strip().removesuffix("f")) for x in args.split(",")] if args else []
        if len(values) != size:
            raise ValueError(f"Invalid arity for {name}")
        yield op, values


def extent(path, cx, cy):
    far = x = y = sx = sy = ctrl_x = ctrl_y = 0.0
    previous = ""
    for op, args in path:
        relative = op.islower()
        op = op.upper()
        if op == "Z":
            x, y = sx, sy
        elif op in "HV":
            if op == "H":
                x = args[0] + (x if relative else 0)
            else:
                y = args[0] + (y if relative else 0)
            far = max(far, abs(x - cx), abs(y - cy))
        elif op == "A":
            return None
        else:
            points = [(a + (x if relative else 0), b + (y if relative else 0))
                      for a, b in zip(args[::2], args[1::2])]
            if op in "ML":
                x, y = points[-1]
                if op == "M":
                    sx, sy = x, y
                far = max(far, abs(x - cx), abs(y - cy))
            else:
                if op in "TS":
                    same = previous in ("Q", "T") if op == "T" else previous in ("C", "S")
                    points.insert(0, (2*x-ctrl_x, 2*y-ctrl_y) if same else (x, y))
                ctrl_x, ctrl_y = points[-2]
                for sample in range(1, 17):
                    t = sample / 16
                    u = 1 - t
                    weights = (u*u, 2*u*t, t*t) if len(points) == 2 else (u**3, 3*u*u*t, 3*u*t*t, t**3)
                    bx, by = (sum(p[axis]*v for p, v in zip([(x,y), *points], weights)) for axis in range(2))
                    far = max(far, abs(bx-cx), abs(by-cy))
                x, y = points[-1]
        previous = op
    return far


def icon(source, kept, tolerance, min_scale):
    text = source.read_text()
    name = re.search(r"val SimpIcons\.(\w+): ImageVector", text)[1]
    width, height = (float(re.search(rf"viewport{side}\s*=\s*([\d.]+)f", text)[1]) for side in ("Width", "Height"))
    paths = [list(commands(body)) for body in re.findall(r"\bpath\(.*?\)\s*\{(.*?)\}", text, re.S)]
    if not paths or any(not path for path in paths):
        raise ValueError(f"No paths in {source.name}")
    extents = [extent(path, width/2, height/2) for path in paths]
    limit = min(width, height) * (20/24) / 2
    measured = max(extents) if None not in extents else 0
    scale = 1 if name in kept or measured <= limit + tolerance or limit / measured < min_scale else limit / measured
    data = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:g} {height:g}">']
    transform = '' if scale == 1 else f' transform="matrix({scale:.9f} 0 0 {scale:.9f} {width/2*(1-scale):.9f} {height/2*(1-scale):.9f})"'
    for path in paths:
        d = ' '.join(op + ' '.join(f'{arg:.10g}' for arg in args) for op, args in path)
        data.append(f'<path d="{d}"{transform}/>')
    data.extend(['</svg>', ''])
    stem = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', re.sub(r'([A-Z])([A-Z][a-z])', r'\1_\2', name)).lower()
    return name, stem, '\n'.join(data)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--check', action='store_true')
    check = cli.parse_args().check
    fit = (SOURCE / 'SimpIcons.kt').read_text()
    kept = set(re.findall(r'"(\w+)"', re.search(r'KEEP_AS_DRAWN = setOf\((.*?)\)', fit)[1]))
    tolerance, min_scale = (float(re.search(rf'{key} = ([\d.]+)f', fit)[1]) for key in ('FIT_TOLERANCE', 'MIN_FIT_SCALE'))
    header = (ROOT / 'src/main.rs').read_text().split('\n\n', 1)[0]
    generated = {}
    inventory = dict(COLORED)
    for source in sorted(SOURCE.glob('*.kt')):
        if source.name == 'SimpIcons.kt':
            continue
        name, stem, svg = icon(source, kept, tolerance, min_scale)
        inventory[name] = stem
        generated[ASSETS / f'{stem}.svg'] = svg
    names = sorted(inventory)
    table = '\n'.join(f'    (Icon::{name}, "{inventory[name]}", include_bytes!("../../assets/icons/{inventory[name]}.svg")),' for name in names)
    variants = '\n'.join(f'    {name},' for name in names)
    generated[RUST] = f'''{header}

// Generated by tools/gen_icons.py.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Icon {{
{variants}
}}

#[rustfmt::skip]
pub const ICONS: &[(Icon, &str, &[u8])] = &[
{table}
];
'''
    stale = set(ASSETS.glob('*.svg')) - generated.keys() - {ASSETS / f'{stem}.svg' for stem in COLORED.values()}
    mismatches = stale | {path for path, contents in generated.items() if not path.is_file() or path.read_text() != contents}
    missing_colored = [stem for stem in COLORED.values() if not (ASSETS / f'{stem}.svg').is_file()]
    if missing_colored:
        raise SystemExit(f'Missing source SVGs: {missing_colored}')
    if check:
        for path in sorted(mismatches):
            print(path.relative_to(ROOT))
        return int(bool(mismatches))
    for path in stale:
        path.unlink()
    for path in mismatches - stale:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(generated[path])
    return 0


if __name__ == '__main__':
    raise SystemExit(main())

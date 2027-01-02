#!/usr/bin/env python3
"""Prints the licences of what is built into simpmusic-mcp, out of the crates cargo has fetched."""
import json
import os
import subprocess

command = ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", "mcp/Cargo.toml"]
metadata = json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout)
packages = {package["id"]: package for package in metadata["packages"]}
nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
root = metadata["resolve"]["root"]

# What only the tests or the build need is not in the program.
inside, left = set(), [root]
while left:
    crate = left.pop()
    if crate not in inside:
        inside.add(crate)
        left += [it["pkg"] for it in nodes[crate]["deps"] if any(kind["kind"] is None for kind in it["dep_kinds"])]
inside.discard(root)

texts = {}
for package in sorted((packages[crate] for crate in inside), key=lambda it: it["name"]):
    folder = os.path.dirname(package["manifest_path"])
    files = [name for name in sorted(os.listdir(folder)) if name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE"))]
    # Where a crate leaves the choice, the shorter one is enough. All others are of code it took from elsewhere.
    has_mit = any("MIT" in name.upper() for name in files)
    chosen = [name for name in files if not has_mit or "APACHE" not in name.upper()]
    for name in chosen:
        with open(os.path.join(folder, name), encoding="utf-8", errors="replace") as file:
            text = file.read().replace("\r\n", "\n").strip()
        texts.setdefault(text, []).append(f"{package['name']} {package['version']} ({package['license']})")
    if not chosen:
        texts.setdefault(package["license"], []).append(f"{package['name']} {package['version']}")

for text, crates in texts.items():
    print(*crates, "", text, "", "-" * 80, "", sep="\n")

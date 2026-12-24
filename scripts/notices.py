#!/usr/bin/env python3
"""Prints the licenses of all that is compiled into the program for a target."""
import json
import pathlib
import subprocess
import sys

target = sys.argv[1]
sys.stdout.reconfigure(encoding="utf-8", newline="\n")


def out(*command):
    return subprocess.run(command, check=True, capture_output=True, text=True, encoding="utf-8").stdout


tree = out("cargo", "tree", "--locked", "--edges", "normal", "--prefix", "none", "--target", target, "--format", "{p}")
wanted = {tuple(line.split()[:2]) for line in tree.splitlines() if line}

packages = json.loads(out("cargo", "metadata", "--locked", "--format-version", "1"))["packages"]
missing = []
print("Agent Lamp contains the following software.\n")
for package in sorted(packages, key=lambda p: (p["name"], p["version"])):
    if (package["name"], "v" + package["version"]) not in wanted or package["name"] == "agent-lamp":
        continue
    folder = pathlib.Path(package["manifest_path"]).parent
    texts = sorted(f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT")))
    if not texts:
        missing.append(package["name"])
    print("=" * 78)
    print(f"{package['name']} {package['version']} ({package['license']})\n{package['repository'] or ''}\n")
    for text in texts:
        print(f"--- {text.name}\n{text.read_text(encoding='utf-8', errors='replace').strip()}\n")

rust = pathlib.Path(out("rustc", "--print", "sysroot").strip()) / "share/doc/rust"
print("=" * 78)
print("The Rust standard library (MIT OR Apache-2.0)\nhttps://github.com/rust-lang/rust\n")
license = next((f for f in (rust / "LICENSE-MIT", rust / "licenses/MIT.txt") if f.is_file()), None)
if license:
    print(license.read_text(encoding='utf-8').strip())
else:
    missing.append("the Rust standard library")
if missing:
    sys.exit("no license text found for: " + ", ".join(missing))

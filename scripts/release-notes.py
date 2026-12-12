#!/usr/bin/env python3
# Prints the release notes of a version from CHANGELOG.md / Muestra las novedades de una versión de CHANGELOG.md
# Usage / Uso: python3 scripts/release-notes.py 1.1.4

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FILES = ("CHANGELOG.md", "docs/CHANGELOG.es.md")


def notes(file, version):
    text = (ROOT / file).read_text(encoding="utf-8")
    found = re.findall(rf"^## {re.escape(version)}[ \t]*\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if len(found) != 1:
        sys.exit(f"::error::{file} has {len(found)} entries for {version} / {file} tiene {len(found)} entradas para la {version}")
    body = found[0].strip()
    if not body or re.match(r"[-*] ", body):
        sys.exit(f"::error::{version} has no summary in {file} / A la {version} le falta el resumen en {file}")
    if re.search(r"^[ \t]+[-*] ", body, re.M):
        sys.exit(f"::error::{version} has a nested list in {file} / La {version} tiene una sublista en {file}")
    return body


def main():
    if len(sys.argv) != 2:
        sys.exit("Usage / Uso: release-notes.py 1.1.4")
    version = sys.argv[1].removeprefix("v")
    english, spanish = (notes(f, version) for f in FILES)
    items = [len(re.findall(r"^[-*] ", t, re.M)) for t in (english, spanish)]
    if items[0] != items[1]:
        print(f"::warning::{version} has {items[0]} changes in English and {items[1]} in Spanish / "
              f"La {version} tiene {items[0]} cambios en inglés y {items[1]} en español", file=sys.stderr)
    print(english)


if __name__ == "__main__":
    main()

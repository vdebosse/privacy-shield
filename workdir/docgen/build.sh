#!/bin/sh
# Rebuild the figures and every document of docs/src into docs/ (DOCX + PDF).
# Needs: repo .venv with python-docx, matplotlib; graphviz (dot); libreoffice-writer; python3-uno.
set -e
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
PY="$ROOT/.venv/bin/python"
cd "$ROOT"
[ -x "$PY" ] || { echo "Missing Linux virtual environment: $PY" >&2; exit 1; }
set -- docs/src/*.md
[ -f "$1" ] || { echo "No Markdown files found in docs/src" >&2; exit 1; }
"$PY" workdir/docgen/figures.py docs/src/img
for src in docs/src/*.md; do
    name=$(basename "$src" .md)
    "$PY" workdir/docgen/md2docx.py workdir/template.docx "$src" "docs/$name.docx"
    /usr/bin/python3 workdir/docgen/docx2pdf.py "docs/$name.docx" "docs/$name.pdf"
    echo "built docs/$name.pdf"
done

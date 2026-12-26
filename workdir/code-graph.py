#!/usr/bin/env python3
"""Build, incrementally update, outline, and query a Tree-sitter JSONL code graph."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Iterable

DEFAULT_PARSERS_DIR = Path.home() / "parsers"
DEFAULT_CACHE_DIR = Path("workdir/cache")
DEFAULT_GRAPH_FILE = DEFAULT_CACHE_DIR / "code-graph.jsonl"
DEFAULT_MANIFEST_FILE = DEFAULT_CACHE_DIR / "code-graph-manifest.json"

EXT_TO_LANG: dict[str, str] = {
    ".java": "java",
    ".kt": "kotlin",
    ".kts": "kotlin",
    ".rs": "rust",
    ".js": "javascript",
    ".mjs": "javascript",
    ".cjs": "javascript",
    ".jsx": "javascript",
    ".ts": "typescript",
    ".tsx": "tsx",
    ".py": "python",
    ".json": "json",
    ".xml": "xml",
    ".html": "html",
    ".htm": "html",
    ".css": "css",
    ".scss": "scss",
}

QUERIES: dict[str, str] = {
    "java": """
(class_declaration
  name: (identifier) @class.name) @class.def
(interface_declaration
  name: (identifier) @interface.name) @interface.def
(method_declaration
  name: (identifier) @method.name) @method.def
(constructor_declaration
  name: (identifier) @constructor.name) @constructor.def
(import_declaration) @import.def
""",
    "kotlin": """
(class_declaration
  name: (identifier) @class.name) @class.def
(function_declaration
  name: (identifier) @function.name) @function.def
(import) @import.def
""",
    "rust": """
(struct_item
  name: (type_identifier) @struct.name) @struct.def
(enum_item
  name: (type_identifier) @enum.name) @enum.def
(trait_item
  name: (type_identifier) @trait.name) @trait.def
(impl_item
  type: (_) @impl.name) @impl.def
(function_item
  name: (identifier) @function.name) @function.def
(mod_item
  name: (identifier) @module.name) @module.def
(use_declaration) @import.def
""",
    "javascript": """
(class_declaration
  name: (identifier) @class.name) @class.def
(function_declaration
  name: (identifier) @function.name) @function.def
(method_definition
  name: (_) @method.name) @method.def
(variable_declarator
  name: (identifier) @function.name
  value: (arrow_function)) @function.def
(import_statement) @import.def
""",
    "typescript": """
(class_declaration
  name: (type_identifier) @class.name) @class.def
(interface_declaration
  name: (type_identifier) @interface.name) @interface.def
(type_alias_declaration
  name: (type_identifier) @type.name) @type.def
(function_declaration
  name: (identifier) @function.name) @function.def
(method_definition
  name: (_) @method.name) @method.def
(import_statement) @import.def
""",
    "tsx": """
(class_declaration
  name: (type_identifier) @class.name) @class.def
(interface_declaration
  name: (type_identifier) @interface.name) @interface.def
(function_declaration
  name: (identifier) @function.name) @function.def
(method_definition
  name: (_) @method.name) @method.def
(import_statement) @import.def
""",
    "python": """
(class_definition
  name: (identifier) @class.name) @class.def
(function_definition
  name: (identifier) @function.name) @function.def
(import_statement) @import.def
(import_from_statement) @import.def
""",
    "xml": """
(element
  (STag
    (Name) @element.name)) @element.def
""",
    "html": """
(element
  (start_tag
    (tag_name) @element.name)) @element.def
""",
    "css": """
(rule_set) @rule.def
""",
    "scss": """
(rule_set) @rule.def
""",
}

HEADER_RE = re.compile(
    r"^\s*pattern:\s*\d+,\s*capture:?\s*\d+\s*-\s*(?P<cap>[\w.-]+),\s*start:\s*\((?P<srow>\d+),\s*(?P<scol>\d+)\),\s*end:\s*\((?P<erow>\d+),\s*(?P<ecol>\d+)\),\s*text:\s*`(?P<rest>.*)$"
)


def parse_capture_output(stdout: str, rel_file: Path, lang: str) -> list[dict]:
    """Parse `tree-sitter query -c` output, including multi-line backtick text."""
    records: list[dict] = []
    lines = stdout.splitlines()
    i = 0
    n = len(lines)

    while i < n:
        m = HEADER_RE.match(lines[i])
        if not m:
            i += 1
            continue

        cap = m.group("cap")
        start_line = int(m.group("srow")) + 1
        end_line = int(m.group("erow")) + 1
        rest = m.group("rest")

        if rest.endswith("`") and not rest.endswith("\\`"):
            captured_text = rest[:-1]
        else:
            buf = [rest]
            i += 1
            while i < n:
                line = lines[i]
                if line.endswith("`") and not line.endswith("\\`"):
                    buf.append(line[:-1])
                    break
                buf.append(line)
                i += 1
            captured_text = "\n".join(buf)

        if "." in cap:
            kind, role = cap.rsplit(".", 1)
        else:
            kind, role = cap, "def"

        if role == "name":
            name = captured_text.strip()
        else:
            first_line = captured_text.strip().splitlines()[0].strip() if captured_text.strip() else ""
            name = first_line[:120]

        if name:
            records.append(
                {
                    "file": rel_file.as_posix(),
                    "lang": lang,
                    "kind": kind,
                    "role": role,
                    "name": name,
                    "start_line": start_line,
                    "end_line": end_line,
                }
            )
        i += 1

    return records


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def discover_files(root: Path) -> list[Path]:
    """List tracked and unignored source files, falling back to a filtered walk."""
    skip_dirs = {
        ".git",
        ".agent",
        ".cache",
        "node_modules",
        "target",
        "dist",
        "build",
        ".venv",
        "venv",
    }
    try:
        res = subprocess.run(
            ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
            cwd=root,
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=True,
        )
        files: list[Path] = []
        for line in res.stdout.split("\0"):
            if not line:
                continue
            p = Path(line)
            if ".agent" in p.parts:
                continue
            if p.suffix.lower() in EXT_TO_LANG and (root / p).is_file():
                files.append(p)
        return sorted(files)
    except (subprocess.SubprocessError, FileNotFoundError):
        files = []
        for dirpath, dirnames, filenames in os.walk(root):
            dirnames[:] = [d for d in dirnames if d not in skip_dirs]
            for fn in filenames:
                full = Path(dirpath) / fn
                if full.suffix.lower() in EXT_TO_LANG:
                    files.append(full.relative_to(root))
        return sorted(files)


def write_query_files(cache_dir: Path) -> dict[str, Path]:
    qdir = cache_dir / "queries"
    qdir.mkdir(parents=True, exist_ok=True)
    paths: dict[str, Path] = {}
    for lang, qtext in QUERIES.items():
        qp = qdir / f"{lang}.scm"
        qp.write_text(qtext.strip() + "\n", encoding="utf-8")
        paths[lang] = qp
    return paths


def run_query_entries(
    root: Path,
    rel_file: Path,
    lang: str,
    parsers_dir: Path,
    query_file: Path,
    debug: bool = False,
) -> list[dict]:
    """Extract compact symbol records for one file using `tree-sitter query`."""
    parser_path = parsers_dir / f"{lang}{'.dll' if sys.platform == 'win32' else '.so'}"
    if not parser_path.is_file():
        raise FileNotFoundError(f"Missing parser: {parser_path}")

    cmd = [
        "tree-sitter",
        "query",
        "--lib-path",
        str(parser_path),
        "--lang-name",
        lang,
        "-c",
        str(query_file),
        str(root / rel_file),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
    if proc.returncode != 0:
        raise RuntimeError(
            f"Query failed for {rel_file} ({lang}): {proc.stderr.strip()}"
        )

    return parse_capture_output(proc.stdout, rel_file, lang)


def load_graph(graph_file: Path) -> list[dict]:
    if not graph_file.exists():
        return []
    entries: list[dict] = []
    with graph_file.open("r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                entries.append(json.loads(line))
    return entries


def save_graph(graph_file: Path, entries: Iterable[dict]) -> None:
    graph_file.parent.mkdir(parents=True, exist_ok=True)
    sorted_entries = sorted(
        entries,
        key=lambda r: (r["file"], r["start_line"], r["kind"], r["name"]),
    )
    with graph_file.open("w", encoding="utf-8") as f:
        for rec in sorted_entries:
            f.write(json.dumps(rec, separators=(",", ":")) + "\n")


def load_manifest(manifest_file: Path) -> dict[str, str]:
    if not manifest_file.exists():
        return {}
    return json.loads(manifest_file.read_text(encoding="utf-8"))


def save_manifest(manifest_file: Path, manifest: dict[str, str]) -> None:
    manifest_file.parent.mkdir(parents=True, exist_ok=True)
    manifest_file.write_text(
        json.dumps(dict(sorted(manifest.items())), indent=2) + "\n",
        encoding="utf-8",
    )


def build_or_update(
    root: Path,
    parsers_dir: Path,
    graph_file: Path,
    manifest_file: Path,
    full_rebuild: bool,
    debug: bool = False,
) -> None:
    qfiles = write_query_files(graph_file.parent)
    current_files = discover_files(root)
    current_hashes = {p.as_posix(): sha256_file(root / p) for p in current_files}

    if full_rebuild:
        prev_hashes: dict[str, str] = {}
        existing: list[dict] = []
    else:
        prev_hashes = load_manifest(manifest_file)
        existing = load_graph(graph_file)

    changed_or_new = {
        fp for fp, h in current_hashes.items() if prev_hashes.get(fp) != h
    }
    deleted = set(prev_hashes.keys()) - set(current_hashes.keys())

    if not full_rebuild and not changed_or_new and not deleted:
        print(
            f"Code graph up to date ({len(existing)} symbols across {len(current_hashes)} files)."
        )
        return

    kept = [
        rec
        for rec in existing
        if rec["file"] not in changed_or_new and rec["file"] not in deleted
    ]

    added_records: list[dict] = []
    for fp in sorted(changed_or_new):
        rel_path = Path(fp)
        lang = EXT_TO_LANG.get(rel_path.suffix.lower())
        if not lang or lang not in qfiles:
            continue
        added_records.extend(
            run_query_entries(
                root, rel_path, lang, parsers_dir, qfiles[lang], debug=debug
            )
        )

    merged = kept + added_records
    save_graph(graph_file, merged)
    save_manifest(manifest_file, current_hashes)
    print(
        f"Updated {graph_file}: {len(merged)} total symbols "
        f"(re-indexed {len(changed_or_new)} files, removed {len(deleted)} deleted files)."
    )


def cmd_query(graph_file: Path, pattern: str, kind_filter: str | None) -> None:
    entries = load_graph(graph_file)
    if not entries:
        print(
            "Graph is empty or missing. Run: python workdir/code-graph.py build",
            file=sys.stderr,
        )
        sys.exit(1)

    rx = re.compile(pattern, re.IGNORECASE)
    matches = 0
    for rec in entries:
        if kind_filter and rec.get("kind") != kind_filter:
            continue
        if rx.search(rec.get("name", "")) or rx.search(rec.get("file", "")):
            print(
                f"{rec['file']}:{rec['start_line']}-{rec['end_line']} "
                f"[{rec['kind']}] {rec['name']}"
            )
            matches += 1
    if matches == 0:
        print(f"No matches for '{pattern}'.")


def cmd_outline(graph_file: Path, target_file: str) -> None:
    entries = load_graph(graph_file)
    norm = target_file.replace("\\", "/").lstrip("./")
    rows = [r for r in entries if r["file"] == norm or r["file"].endswith("/" + norm)]
    if not rows:
        print(f"No symbols indexed for '{target_file}'.")
        return
    for rec in rows:
        print(
            f"L{rec['start_line']}-{rec['end_line']}  "
            f"{rec['kind']:<11} {rec['name']}"
        )


def main() -> None:
    parser = argparse.ArgumentParser(description="Tree-sitter JSONL code graph tool")
    parser.add_argument("--root", type=Path, default=Path("."), help="Repository root")
    parser.add_argument(
        "--parsers-dir",
        type=Path,
        default=DEFAULT_PARSERS_DIR,
        help="Directory with parser libraries (*.dll on Windows, *.so elsewhere)",
    )
    parser.add_argument(
        "--graph-file",
        type=Path,
        default=DEFAULT_GRAPH_FILE,
        help="Output JSONL graph path",
    )
    parser.add_argument(
        "--manifest-file",
        type=Path,
        default=DEFAULT_MANIFEST_FILE,
        help="File hash manifest path",
    )
    parser.add_argument(
        "--debug",
        action="store_true",
        help="Print query or parser diagnostics to stderr",
    )

    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("build", help="Build full JSONL code graph")
    sub.add_parser("update", help="Incrementally update JSONL code graph")

    q_parser = sub.add_parser("query", help="Search symbols by regex/name")
    q_parser.add_argument("pattern", help="Symbol name or regex pattern")
    q_parser.add_argument(
        "--kind",
        default=None,
        help="Optional symbol kind filter (class, method, function, ...)",
    )

    o_parser = sub.add_parser("outline", help="Show symbol outline for a single file")
    o_parser.add_argument("file", help="File path relative to repo root")

    args = parser.parse_args()
    root = args.root.resolve()
    parsers_dir = args.parsers_dir.expanduser().resolve()
    graph_file = (
        (root / args.graph_file).resolve()
        if not args.graph_file.is_absolute()
        else args.graph_file.resolve()
    )
    manifest_file = (
        (root / args.manifest_file).resolve()
        if not args.manifest_file.is_absolute()
        else args.manifest_file.resolve()
    )

    if args.command == "build":
        build_or_update(
            root,
            parsers_dir,
            graph_file,
            manifest_file,
            full_rebuild=True,
            debug=args.debug,
        )
    elif args.command == "update":
        build_or_update(
            root,
            parsers_dir,
            graph_file,
            manifest_file,
            full_rebuild=False,
            debug=args.debug,
        )
    elif args.command == "query":
        cmd_query(graph_file, args.pattern, args.kind)
    elif args.command == "outline":
        cmd_outline(graph_file, args.file)


if __name__ == "__main__":
    main()
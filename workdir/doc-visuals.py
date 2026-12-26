#!/usr/bin/env python3
"""Extract images from documents, filter/dedupe by SHA-256, run OCR, and cache Markdown."""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

DEFAULT_CACHE_DIR = Path("workdir/cache/visuals")
IMAGE_EXTS = {".png", ".jpg", ".jpeg", ".webp", ".tif", ".tiff", ".bmp"}


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    return sha256_bytes(path.read_bytes())


def image_dimensions(path: Path) -> tuple[int, int] | None:
    """Return (width, height) using ImageMagick."""
    if shutil.which("magick"):
        command = ["magick", "identify"]
    elif shutil.which("identify"):
        command = ["identify"]
    else:
        raise FileNotFoundError("ImageMagick `magick` or `identify` is not on PATH")
    proc = subprocess.run(
        [*command, "-format", "%w %h\n", str(path)],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"ImageMagick failed for {path}: {proc.stderr.strip()}")
    first = proc.stdout.strip().splitlines()
    if not first:
        raise RuntimeError(f"ImageMagick returned no dimensions for {path}")
    parts = first[0].split()
    if len(parts) != 2 or not all(p.isdigit() for p in parts):
        raise RuntimeError(f"ImageMagick returned invalid dimensions for {path}: {first[0]}")
    return int(parts[0]), int(parts[1])


def is_decorative_size(
    dims: tuple[int, int] | None,
    min_width: int,
    min_height: int,
    max_aspect: float,
) -> tuple[bool, str]:
    """Filter tiny icons/logos and thin divider banners before OCR/vision."""
    if dims is None:
        return False, "dims-unknown"
    w, h = dims
    if w < min_width or h < min_height:
        return True, f"too-small ({w}x{h} < {min_width}x{min_height})"
    ratio = max(w / max(h, 1), h / max(w, 1))
    if ratio > max_aspect:
        return True, f"extreme-aspect ({ratio:.1f} > {max_aspect:.1f})"
    return False, f"ok ({w}x{h})"


def extract_images(source: Path, work_dir: Path) -> list[Path]:
    """Extract images from a PDF via `pdfimages -png`, or collect image files."""
    work_dir.mkdir(parents=True, exist_ok=True)
    if source.is_file() and source.suffix.lower() == ".pdf":
        if shutil.which("pdfimages") is None:
            print("Error: `pdfimages` (poppler-utils) is not installed.", file=sys.stderr)
            sys.exit(1)
        prefix = work_dir / source.stem
        proc = subprocess.run(
            ["pdfimages", "-png", str(source), str(prefix)],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            print(f"Error running pdfimages: {proc.stderr.strip()}", file=sys.stderr)
            sys.exit(1)
        return sorted(work_dir.glob(f"{source.stem}-*.png"))

    if source.is_file() and source.suffix.lower() in IMAGE_EXTS:
        dest = work_dir / source.name
        if source.resolve() != dest.resolve():
            shutil.copy2(source, dest)
        return [dest]

    if source.is_dir():
        found: list[Path] = []
        for p in sorted(source.rglob("*")):
            if p.is_file() and p.suffix.lower() in IMAGE_EXTS:
                found.append(p)
        return found

    print(f"Unsupported or missing input: {source}", file=sys.stderr)
    sys.exit(1)


def run_ocr(image_path: Path, lang: str) -> str:
    """Run local Tesseract OCR and return normalized text."""
    proc = subprocess.run(
        ["tesseract", str(image_path), "stdout", "-l", lang, "--psm", "6"],
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    if proc.returncode != 0:
        raise RuntimeError(f"Tesseract failed for {image_path}: {proc.stderr.strip()}")
    lines = [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]
    return re.sub(r"\s+", " ", " ".join(lines)).strip()


def format_markdown_block(
    digest: str,
    source_name: str,
    dims: tuple[int, int] | None,
    ocr_text: str,
    needs_diagram_review: bool,
) -> str:
    """Format a compact, token-efficient Markdown block for a unique image."""
    dim_str = f"{dims[0]}x{dims[1]}" if dims else "unknown"
    kind_label = "Diagram/Visual" if needs_diagram_review else "Image/OCR"
    lines = [
        f"<!-- {kind_label}: sha256={digest[:12]} source={source_name} size={dim_str} -->",
        f"**{kind_label} (`{source_name}`, {dim_str}):**",
    ]
    if ocr_text:
        snippet = ocr_text[:600] + ("..." if len(ocr_text) > 600 else "")
        lines.append(f"- **OCR text:** {snippet}")
    else:
        lines.append("- **OCR text:** *(none detected)*")

    if needs_diagram_review:
        lines.append(
            "- **Visual structure:** *(flagged for optional diagram/vision summary — sparse OCR text)*"
        )
    return "\n".join(lines) + "\n"


def process_inputs(
    inputs: list[Path],
    cache_dir: Path,
    ocr_lang: str,
    min_width: int,
    min_height: int,
    max_aspect: float,
    min_ocr_chars: int,
    out_md: Path | None,
) -> None:
    if shutil.which("tesseract") is None:
        raise FileNotFoundError("Tesseract is not on PATH")
    languages = subprocess.run(
        ["tesseract", "--list-langs"], capture_output=True, text=True, check=True
    ).stdout.splitlines()[1:]
    missing = set(ocr_lang.split("+")) - {line.strip() for line in languages}
    if missing:
        raise ValueError(f"Tesseract language data not installed: {', '.join(sorted(missing))}")

    raw_extract_dir = cache_dir / "extracted"
    entries_dir = cache_dir / "entries"
    entries_dir.mkdir(parents=True, exist_ok=True)

    seen_hashes: dict[str, str] = {}
    blocks: list[str] = []
    stats = {
        "extracted": 0,
        "skipped_size": 0,
        "skipped_dupe": 0,
        "cache_hits": 0,
        "ocr_computed": 0,
        "flagged_diagram": 0,
    }

    for src in inputs:
        candidates = extract_images(src.resolve(), raw_extract_dir / src.stem)
        stats["extracted"] += len(candidates)

        for img_path in candidates:
            digest = sha256_file(img_path)
            if digest in seen_hashes:
                stats["skipped_dupe"] += 1
                blocks.append(
                    f"<!-- Duplicate visual: sha256={digest[:12]} same-as={seen_hashes[digest]} source={img_path.name} -->\n"
                )
                continue

            dims = image_dimensions(img_path)
            skip, reason = is_decorative_size(dims, min_width, min_height, max_aspect)
            if skip:
                stats["skipped_size"] += 1
                continue

            seen_hashes[digest] = img_path.name
            meta_path = entries_dir / f"{digest}.json"
            md_path = entries_dir / f"{digest}.md"

            if (
                md_path.exists()
                and meta_path.exists()
                and json.loads(meta_path.read_text(encoding="utf-8")).get("ocr_lang") == ocr_lang
            ):
                stats["cache_hits"] += 1
                blocks.append(md_path.read_text(encoding="utf-8"))
                continue

            ocr_text = run_ocr(img_path, ocr_lang)
            stats["ocr_computed"] += 1
            needs_diagram = len(ocr_text) < min_ocr_chars
            if needs_diagram:
                stats["flagged_diagram"] += 1

            md_block = format_markdown_block(
                digest=digest,
                source_name=img_path.name,
                dims=dims,
                ocr_text=ocr_text,
                needs_diagram_review=needs_diagram,
            )
            md_path.write_text(md_block, encoding="utf-8")
            meta_path.write_text(
                json.dumps(
                    {
                        "sha256": digest,
                        "source_input": str(src),
                        "image_file": str(img_path),
                        "dimensions": dims,
                        "filter_status": reason,
                        "ocr_lang": ocr_lang,
                        "ocr_chars": len(ocr_text),
                        "needs_diagram_review": needs_diagram,
                    },
                    indent=2,
                )
                + "\n",
                encoding="utf-8",
            )
            blocks.append(md_block)

    combined = "\n".join(b.strip() for b in blocks if b.strip())
    if combined:
        combined += "\n"

    if out_md:
        out_md.parent.mkdir(parents=True, exist_ok=True)
        out_md.write_text(combined, encoding="utf-8")
    else:
        sys.stdout.write(combined)

    print(
        f"[summary] extracted={stats['extracted']} "
        f"skipped_size={stats['skipped_size']} skipped_dupe={stats['skipped_dupe']} "
        f"cache_hits={stats['cache_hits']} ocr_computed={stats['ocr_computed']} "
        f"flagged_diagram={stats['flagged_diagram']}",
        file=sys.stderr,
    )


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Extract, filter, OCR, and cache document visuals into Markdown."
    )
    parser.add_argument("inputs", nargs="+", type=Path, help="PDF files or image files/dirs")
    parser.add_argument(
        "--cache-dir", type=Path, default=DEFAULT_CACHE_DIR, help="Visual cache directory"
    )
    parser.add_argument(
        "--ocr-lang", default="eng+fra", help="Tesseract language(s), e.g. eng, fra, eng+fra"
    )
    parser.add_argument("--min-width", type=int, default=180, help="Minimum image width in px")
    parser.add_argument("--min-height", type=int, default=120, help="Minimum image height in px")
    parser.add_argument(
        "--max-aspect", type=float, default=6.0, help="Skip banners with aspect ratio above this"
    )
    parser.add_argument(
        "--min-ocr-chars",
        type=int,
        default=40,
        help="Flag image for diagram/vision review when OCR text has fewer chars",
    )
    parser.add_argument(
        "-o", "--output", type=Path, default=None, help="Optional output Markdown file path"
    )

    args = parser.parse_args()
    process_inputs(
        inputs=args.inputs,
        cache_dir=args.cache_dir,
        ocr_lang=args.ocr_lang,
        min_width=args.min_width,
        min_height=args.min_height,
        max_aspect=args.max_aspect,
        min_ocr_chars=args.min_ocr_chars,
        out_md=args.output,
    )


if __name__ == "__main__":
    main()
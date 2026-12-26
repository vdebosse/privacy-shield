#!/usr/bin/env python3
"""Render restricted Markdown into a Word template or a default document.

Supported Markdown subset:
  front matter (key: value lines between '---' markers): title, subtitle, folder,
      version, date, ref, status, author, recipients (';'-separated), history (rows
      separated by ';;', cells by '|')
  '#'..'####' headings, paragraphs, '-' bullets (2 spaces per level), '1.' numbered
  items (hanging-indent paragraphs), pipe tables ('<br>' for cell line
  breaks), '> ' callouts, fenced code blocks, '![caption](image.png)' figures,
  '\\pagebreak', inline **bold**, *italic* and `code`.

Usage: md2docx.py <template.docx> <input.md> <output.docx>
"""
import os
import re
import sys

import docx
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_BREAK
from docx.oxml.ns import qn
from docx.shared import Cm, Pt, RGBColor

BODY_START_STYLE = "_Titre 1"
STYLE = {
    1: "_Titre 1", 2: "_Titre 2", 3: "_Titre 3", 4: "_Titre 4",
    "text": "_Texte courant", "caption": "_Légende", "quote": "Intense Quote",
    "table": "_Tableau",
}
DEFAULT_STYLE = {
    1: "Heading 1", 2: "Heading 2", 3: "Heading 3", 4: "Heading 4",
    "text": "Normal", "caption": "Caption", "quote": "Intense Quote",
    "table": "Table Grid",
}
INTRO_TITLES = {"Destinataire(s)": "Recipients", "Historique": "Document history", "Sommaire": "Contents"}
HISTORY_HEADER = ["Version", "Date", "Change", "Author", "Approved by"]
MAX_IMAGE_WIDTH = Cm(16)
TABLE_WIDTH = Cm(16.5)
INLINE = re.compile(r"(\*\*[^*]+\*\*|`[^`]+`|\*[^*\s][^*]*\*)")


def parse_front_matter(lines):
    meta = {}
    if lines and lines[0].strip() == "---":
        end = next(i for i in range(1, len(lines)) if lines[i].strip() == "---")
        for line in lines[1:end]:
            if ":" in line:
                key, value = line.split(":", 1)
                meta[key.strip()] = value.strip()
        lines = lines[end + 1:]
    return meta, lines


def set_paragraph_text(paragraph, text):
    """Replace a paragraph's runs and fields with one plain run, keeping its style."""
    for child in list(paragraph._p):
        if child.tag != qn("w:pPr"):
            paragraph._p.remove(child)
    lines = text.split("\n")
    run = paragraph.add_run(lines[0])
    for line in lines[1:]:
        run.add_break()
        run = paragraph.add_run(line)


def set_cell_text(cell, text):
    set_paragraph_text(cell.paragraphs[0], text)
    for extra in cell.paragraphs[1:]:
        extra._p.getparent().remove(extra._p)


def fill_cover(document, meta):
    by_style = {}
    for p in document.paragraphs:
        by_style.setdefault(p.style.name, []).append(p)
    set_paragraph_text(by_style["_Titre du document"][0], meta.get("title", ""))
    set_paragraph_text(by_style["_Sous-titre"][0], meta.get("subtitle", ""))
    set_paragraph_text(by_style["Version"][0], f"Version {meta.get('version', '1.00')}")
    set_paragraph_text(by_style["Date"][0], meta.get("date", ""))
    set_paragraph_text(by_style["Référence Document"][0], f"Ref.: {meta.get('ref', '')}")
    set_paragraph_text(by_style["Etat document couveture"][0], f"Status: {meta.get('status', 'Draft')}")
    for p in by_style.get("_Titre Intro", []):
        if p.text.strip() in INTRO_TITLES:
            set_paragraph_text(p, INTRO_TITLES[p.text.strip()])

    folder_table, recipients_table, history_table = document.tables[0], document.tables[1], document.tables[2]
    set_cell_text(folder_table.cell(0, 0), meta.get("folder", ""))
    recipients = [r.strip() for r in meta.get("recipients", "").split(";") if r.strip()]
    half = (len(recipients) + 1) // 2
    set_cell_text(recipients_table.cell(0, 0), "\n".join(recipients[:half]))
    set_cell_text(recipients_table.cell(0, 1), "\n".join(recipients[half:]))
    for i, header in enumerate(HISTORY_HEADER):
        set_cell_text(history_table.cell(0, i), header)
    rows = [r.split("|") for r in meta.get("history", "").split(";;") if r.strip()]
    for r in range(1, len(history_table.rows)):
        cells = rows[r - 1] if r - 1 < len(rows) else []
        for c in range(len(HISTORY_HEADER)):
            set_cell_text(history_table.cell(r, c), cells[c].strip() if c < len(cells) else "")


def fill_footers(document, meta):
    replacements = {
        "Version 1.00": f"Version {meta.get('version', '1.00')}",
        "État : Travail": f"Status: {meta.get('status', 'Draft')}",
        "Ref. : 20230419-160420-LM": f"Ref.: {meta.get('ref', '')}",
    }
    for section in document.sections:
        for part in (section.footer, section.first_page_footer, section.even_page_footer):
            for t in part._element.iter(qn("w:t")):
                if t.text in replacements:
                    t.text = replacements[t.text]


def fill_headers(document, meta):
    """Replace the localized 'Le <DATE field>' in running headers with the document date."""
    for section in document.sections:
        for part in (section.header, section.first_page_header, section.even_page_header):
            for p in part._element.iter(qn("w:p")):
                runs = list(p.iter(qn("w:r")))
                instr = [r for r in runs if any("DATE" in (t.text or "") and "MMMM" in (t.text or "")
                                               for t in r.iter(qn("w:instrText")))]
                if not instr:
                    continue
                pivot = runs.index(instr[0])

                def has_fld(run, kind):
                    return any(fc.get(qn("w:fldCharType")) == kind for fc in run.iter(qn("w:fldChar")))

                start = max(i for i in range(pivot + 1) if has_fld(runs[i], "begin"))
                end = min(i for i in range(pivot, len(runs)) if has_fld(runs[i], "end"))
                for r in runs[start + 1:end + 1]:
                    r.getparent().remove(r)
                for t in runs[start].iter(qn("w:t")):
                    t.text = ""
                for fc in list(runs[start].iter(qn("w:fldChar"))):
                    fc.getparent().remove(fc)
                text = runs[start].makeelement(qn("w:t"), {})
                text.text = meta.get("date", "")
                runs[start].append(text)
                for r in runs[:start]:
                    for t in r.iter(qn("w:t")):
                        if t.text and t.text.strip() == "Le":
                            t.text = ""


def clear_sample_body(document):
    body = document.element.body
    start = next(p._p for p in document.paragraphs if p.style.name == BODY_START_STYLE)
    remove = False
    for child in list(body):
        if child is start:
            remove = True
        if remove and child.tag != qn("w:sectPr"):
            body.remove(child)


def add_inline(paragraph, text):
    for token in INLINE.split(text):
        if not token:
            continue
        if token.startswith("**") and token.endswith("**"):
            paragraph.add_run(token[2:-2]).bold = True
        elif token.startswith("`") and token.endswith("`"):
            run = paragraph.add_run(token[1:-1])
            run.font.name = "Consolas"
            run.font.size = Pt(8.5)
        elif token.startswith("*") and token.endswith("*") and len(token) > 2:
            paragraph.add_run(token[1:-1]).italic = True
        else:
            paragraph.add_run(token)


class Renderer:
    def __init__(self, document, base_dir, use_default_styles=False):
        self.doc = document
        self.base_dir = base_dir
        self.figure = 0
        self.styles = DEFAULT_STYLE if use_default_styles else STYLE
        self.use_default_styles = use_default_styles

    def para(self, text, style=None):
        style = style or self.styles["text"]
        p = self.doc.add_paragraph(style=style)
        add_inline(p, text)
        if text.startswith("**") and text.endswith("**"):
            # A bold lead-in line titles the block that follows it.
            p.paragraph_format.keep_with_next = True
        return p

    def heading(self, level, text):
        self.doc.add_paragraph(text, style=self.styles[min(level, 4)])

    def bullet(self, level, text):
        if self.use_default_styles:
            bullet_level = min(level, 3)
            style = "List Bullet" if bullet_level == 1 else f"List Bullet {bullet_level}"
        else:
            style = f"_Bullet points Niveau {min(level, 4)}"
        self.para(text, style)

    def numbered(self, level, number, text):
        p = self.para(f"{number}.\t{text}")
        p.paragraph_format.left_indent = Cm(1.0 + 0.6 * level)
        p.paragraph_format.first_line_indent = Cm(-0.6)
        p.paragraph_format.tab_stops.add_tab_stop(Cm(1.0 + 0.6 * level))
        p.paragraph_format.space_before = Pt(1)

    def code(self, lines):
        lines = lines or [""]
        for index, line in enumerate(lines):
            p = self.doc.add_paragraph(style=self.styles["text"])
            p.paragraph_format.keep_with_next = len(lines) <= 40 and index < len(lines) - 1
            p.paragraph_format.space_after = Pt(0)
            p.paragraph_format.space_before = Pt(0)
            p.paragraph_format.left_indent = Cm(0.5)
            run = p.add_run(line.replace("\t", "    ") or " ")
            run.font.name = "Consolas"
            run.font.size = Pt(7.5)
            run.font.color.rgb = RGBColor(0x1F, 0x3A, 0x5F)
        self.doc.add_paragraph(style=self.styles["text"])

    def image(self, caption, path):
        p = self.doc.add_paragraph(style=self.styles["text"])
        p.paragraph_format.keep_with_next = True
        p.add_run().add_picture(os.path.join(self.base_dir, path), width=MAX_IMAGE_WIDTH)
        self.figure += 1
        self.para(f"Figure {self.figure} – {caption}", self.styles["caption"])

    def table(self, rows):
        header, body = rows[0], rows[1:]
        table = self.doc.add_table(rows=1 + len(body), cols=len(header))
        table.style = self.doc.styles[self.styles["table"]]
        table.autofit = False
        widths = column_widths([header] + body, len(header))
        for c, width in enumerate(widths):
            table.columns[c].width = width
        keep_together = len(body) <= 12
        for r, cells in enumerate([header] + body):
            for c in range(len(header)):
                cell = table.cell(r, c)
                cell.width = widths[c]
                cell.paragraphs[0].style = self.doc.styles[self.styles["text"]]
                text = cells[c] if c < len(cells) else ""
                for i, chunk in enumerate(text.split("<br>")):
                    p = cell.paragraphs[0] if i == 0 else cell.add_paragraph(style=self.styles["text"])
                    p.alignment = WD_ALIGN_PARAGRAPH.LEFT
                    # The body-text style is indented by 1 cm; cells must not inherit it.
                    p.paragraph_format.left_indent = Cm(0)
                    p.paragraph_format.space_after = Pt(1)
                    p.paragraph_format.keep_with_next = keep_together and r < len(body)
                    add_inline(p, chunk.strip())
                    for run in p.runs:
                        run.font.size = Pt(8)
                        if r == 0:
                            run.bold = True
        self.doc.add_paragraph(style=self.styles["text"])

    def page_break(self):
        self.doc.add_paragraph().add_run().add_break(WD_BREAK.PAGE)


def split_row(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def column_widths(rows, count, total=TABLE_WIDTH):
    """Give each column room for its longest word, then share the rest by content length."""
    minimums, weights = [], []
    for c in range(count):
        texts = [re.sub(r"[*`]", "", r[c]) if c < len(r) else "" for r in rows]
        longest_word = max((len(w) for t in texts for part in t.split("<br>") for w in part.split()), default=2)
        minimums.append(min(Cm(0.45) + longest_word * Cm(0.165), Cm(5)))
        lengths = [len(t) for t in texts]
        weights.append(min(0.4 * max(lengths) + 0.6 * sum(lengths) / len(lengths), 90))
    spare = max(total - sum(minimums), 0)
    weight_sum = sum(weights) or 1
    return [int(m + spare * w / weight_sum) for m, w in zip(minimums, weights)]


def render(renderer, lines):
    i = 0
    paragraph = []

    def flush():
        if paragraph:
            renderer.para(" ".join(paragraph))
            paragraph.clear()

    while i < len(lines):
        line = lines[i].rstrip("\n")
        stripped = line.strip()
        if stripped.startswith("```"):
            flush()
            block = []
            i += 1
            while i < len(lines) and not lines[i].strip().startswith("```"):
                block.append(lines[i].rstrip("\n"))
                i += 1
            renderer.code(block)
        elif not stripped:
            flush()
        elif stripped == "\\pagebreak":
            flush()
            renderer.page_break()
        elif m := re.match(r"^(#{1,4})\s+(.*)", stripped):
            flush()
            renderer.heading(len(m.group(1)), m.group(2))
        elif m := re.match(r"^!\[(.*)\]\((.*)\)$", stripped):
            flush()
            renderer.image(m.group(1), m.group(2))
        elif stripped.startswith("|"):
            flush()
            rows = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                if not re.match(r"^\|?\s*:?-{2,}", lines[i].strip()):
                    rows.append(split_row(lines[i]))
                i += 1
            renderer.table(rows)
            continue
        elif m := re.match(r"^(\s*)[-*]\s+(.*)", line):
            flush()
            renderer.bullet(len(m.group(1)) // 2 + 1, m.group(2))
        elif m := re.match(r"^(\s*)(\d+)\.\s+(.*)", line):
            flush()
            renderer.numbered(len(m.group(1)) // 2 + 1, m.group(2), m.group(3))
        elif stripped.startswith(">"):
            flush()
            renderer.para(stripped.lstrip(">").strip(), renderer.styles["quote"])
        else:
            paragraph.append(stripped)
        i += 1
    flush()


def replace_cover_image(document, meta, base_dir):
    """Swap the template's grey cover placeholder (media/image3.jpg) for a document visual."""
    if not meta.get("cover_image"):
        return
    with open(os.path.join(base_dir, meta["cover_image"]), "rb") as fh:
        blob = fh.read()
    for part in document.part.package.iter_parts():
        if str(part.partname).endswith("/media/image3.jpg"):
            part._blob = blob


def main(template, source, output):
    with open(source, encoding="utf-8") as fh:
        lines = fh.read().split("\n")
    meta, body = parse_front_matter(lines)
    base_dir = os.path.dirname(os.path.abspath(source))
    try:
        os.stat(template)
    except FileNotFoundError:
        print(f"Template not found: {template}; using default document formatting.", file=sys.stderr)
        document = docx.Document()
        use_default_styles = True
        for key, style in (("title", "Title"), ("subtitle", "Subtitle")):
            if meta.get(key):
                document.add_paragraph(meta[key], style=style)
        for key in ("folder", "version", "date", "ref", "status", "author", "recipients", "history"):
            if meta.get(key):
                document.add_paragraph(f"{key.capitalize()}: {meta[key]}")
    else:
        document = docx.Document(template)
        use_default_styles = False
        fill_cover(document, meta)
        replace_cover_image(document, meta, base_dir)
        fill_footers(document, meta)
        fill_headers(document, meta)
        clear_sample_body(document)
    document.core_properties.title = meta.get("title", "")
    document.core_properties.subject = meta.get("subtitle", "")
    document.core_properties.author = meta.get("author", "")
    render(Renderer(document, base_dir, use_default_styles), body)
    body_el = document.element.body
    sect = body_el.find(qn("w:sectPr"))
    if sect is not None:
        # The body-level section properties must remain the last child.
        body_el.remove(sect)
        body_el.append(sect)
    document.save(output)


if __name__ == "__main__":
    main(*sys.argv[1:4])

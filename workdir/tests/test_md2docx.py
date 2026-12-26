import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from docx import Document
from docx.enum.style import WD_STYLE_TYPE
from PIL import Image


SCRIPT = Path(__file__).resolve().parents[1] / "docgen" / "md2docx.py"


class MarkdownDocumentTest(unittest.TestCase):
    def run_converter(self, template, source, output):
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(template), str(source), str(output)],
            capture_output=True, text=True, encoding="utf-8",
        )

    def test_missing_template_uses_default_styles_and_preserves_content(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, output = root / "input.md", root / "output.docx"
            Image.new("RGB", (20, 20), "white").save(root / "sample.png")
            source.write_text(
                "---\ntitle: Test title\nsubtitle: Subtitle\nversion: 2\nauthor: Example\n---\n"
                "# Heading\n\nParagraph **bold**.\n\n- First\n  - Nested\n\n"
                "> Quotation\n\n| A | B |\n| -- | -- |\n| One | Two |\n\n"
                "```python\nprint('hello')\n```\n\n![Sample](sample.png)\n",
                encoding="utf-8",
            )
            result = self.run_converter(root / "missing.docx", source, output)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("using default document formatting", result.stderr)
            document = Document(output)
            paragraphs = {p.text: p.style.name for p in document.paragraphs}
            self.assertEqual(paragraphs["Test title"], "Title")
            self.assertEqual(paragraphs["Subtitle"], "Subtitle")
            self.assertEqual(paragraphs["Version: 2"], "Normal")
            self.assertEqual(paragraphs["Heading"], "Heading 1")
            self.assertEqual(paragraphs["First"], "List Bullet")
            self.assertEqual(paragraphs["Nested"], "List Bullet 2")
            self.assertEqual(paragraphs["Quotation"], "Intense Quote")
            self.assertIn("print('hello')", paragraphs)
            self.assertEqual(document.tables[0].cell(1, 1).text, "Two")
            self.assertEqual(len(document.inline_shapes), 1)
            self.assertEqual(paragraphs["Figure 1 – Sample"], "Caption")
            self.assertEqual(document.core_properties.author, "Example")

    def test_existing_template_is_used_and_invalid_template_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            document = Document()
            styles = (
                "_Titre du document", "_Sous-titre", "Version", "Date",
                "Référence Document", "Etat document couveture", "_Titre 1",
                "_Texte courant",
            )
            for style in styles:
                if style not in document.styles:
                    document.styles.add_style(style, WD_STYLE_TYPE.PARAGRAPH)
            for style in styles[:6]:
                document.add_paragraph("placeholder", style=style)
            document.add_table(rows=1, cols=1)
            document.add_table(rows=1, cols=2)
            document.add_table(rows=2, cols=5)
            document.add_paragraph("template sample", style="_Titre 1")
            template = root / "template.docx"
            document.save(template)
            source, output = root / "input.md", root / "output.docx"
            source.write_text("---\ntitle: Template title\n---\n# Heading\n\nBody\n", encoding="utf-8")
            result = self.run_converter(template, source, output)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertNotIn("using default document formatting", result.stderr)
            rendered = Document(output)
            self.assertEqual(rendered.paragraphs[0].text, "Template title")
            self.assertIn(("Heading", "_Titre 1"), [(p.text, p.style.name) for p in rendered.paragraphs])
            self.assertNotIn("template sample", [p.text for p in rendered.paragraphs])

            invalid = root / "invalid.docx"
            invalid.write_text("not a document", encoding="utf-8")
            result = self.run_converter(invalid, source, root / "invalid-output.docx")
            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn("using default document formatting", result.stderr)


if __name__ == "__main__":
    unittest.main()

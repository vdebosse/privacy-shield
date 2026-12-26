import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "doc-visuals.py"
SPEC = importlib.util.spec_from_file_location("doc_visuals", SCRIPT)
visuals = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(visuals)


class VisualPreprocessingTest(unittest.TestCase):
    def test_missing_ocr_language_is_reported(self):
        languages = subprocess.CompletedProcess([], 0, stdout="Available languages:\neng\n", stderr="")
        with tempfile.TemporaryDirectory() as directory, \
             patch.object(visuals.shutil, "which", return_value="tesseract"), \
             patch.object(visuals.subprocess, "run", return_value=languages):
            with self.assertRaisesRegex(ValueError, "fra"):
                visuals.process_inputs([], Path(directory), "eng+fra", 0, 0, 6, 40, None)

    def test_image_and_ocr_failures_are_reported(self):
        failure = subprocess.CompletedProcess([], 1, stdout="", stderr="bad input")
        with patch.object(visuals.shutil, "which", return_value="tool"), \
             patch.object(visuals.subprocess, "run", return_value=failure):
            with self.assertRaisesRegex(RuntimeError, "bad input"):
                visuals.image_dimensions(Path("image.png"))
            with self.assertRaisesRegex(RuntimeError, "bad input"):
                visuals.run_ocr(Path("image.png"), "eng")

    def test_ocr_decodes_utf8(self):
        success = subprocess.CompletedProcess([], 0, stdout="caf\u00e9\n", stderr="")
        with patch.object(visuals.subprocess, "run", return_value=success) as run:
            self.assertEqual(visuals.run_ocr(Path("image.png"), "fra"), "caf\u00e9")
            self.assertEqual(run.call_args.kwargs["encoding"], "utf-8")

    def test_changed_input_and_language_refresh_cache(self):
        languages = subprocess.CompletedProcess([], 0, stdout="Available languages:\neng\nfra\n", stderr="")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "image.png"
            source.write_bytes(b"first")
            cache = root / "cache"
            output = root / "result.md"
            with patch.object(visuals.shutil, "which", return_value="tool"), \
                 patch.object(visuals.subprocess, "run", return_value=languages), \
                 patch.object(visuals, "image_dimensions", return_value=(300, 200)), \
                 patch.object(visuals, "run_ocr", side_effect=["english", "francais", "updated"]) as ocr:
                args = ([source], cache, "eng", 0, 0, 6, 40, output)
                visuals.process_inputs(*args)
                visuals.process_inputs(*args)
                self.assertEqual(ocr.call_count, 1)
                visuals.process_inputs([source], cache, "fra", 0, 0, 6, 40, output)
                self.assertIn("francais", output.read_text(encoding="utf-8"))
                source.write_bytes(b"changed")
                visuals.process_inputs(*args)
                self.assertIn("updated", output.read_text(encoding="utf-8"))
                self.assertEqual(ocr.call_count, 3)
                metadata = list((cache / "entries").glob("*.json"))
                self.assertEqual(len(metadata), 2)
                languages_seen = {json.loads(path.read_text(encoding="utf-8"))["ocr_lang"] for path in metadata}
                self.assertEqual(languages_seen, {"eng", "fra"})


if __name__ == "__main__":
    unittest.main()

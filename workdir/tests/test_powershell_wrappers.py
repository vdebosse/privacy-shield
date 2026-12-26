import os
from pathlib import Path
import subprocess
import tempfile
import unittest


WORKDIR = Path(__file__).resolve().parents[1]
WRAPPERS = (
    "code-graph.ps1",
    "doc-visuals.ps1",
    "docgen/figures.ps1",
    "docgen/md2docx.ps1",
    "docgen/docx2pdf.ps1",
)


@unittest.skipUnless(os.name == "nt", "PowerShell wrapper tests require Windows")
class PowerShellWrapperTest(unittest.TestCase):
    def test_libreoffice_wrapper_and_converter_find_installed_executable(self):
        office_dir = Path(os.environ["ProgramFiles"]) / "LibreOffice" / "program"
        executable = office_dir / "soffice.exe"
        if not executable.is_file() or not (office_dir / "soffice.com").is_file():
            self.skipTest("LibreOffice is not installed at the standard location")
        with tempfile.TemporaryDirectory() as directory:
            interpreter = Path(directory) / "fake python.cmd"
            interpreter.write_text("@echo off\r\nwhere soffice.exe\r\nexit /b %errorlevel%\r\n")
            env = {
                **os.environ,
                "PATH": str(Path(os.environ["SystemRoot"]) / "System32"),
                "WORKDIR_PYTHON": str(interpreter),
            }
            converter = subprocess.run(
                ["powershell.exe", "-NoProfile", "-NonInteractive", "-File",
                 str(WORKDIR / "docgen" / "docx2pdf.ps1")],
                capture_output=True, text=True, env=env,
            )
            self.assertEqual(converter.returncode, 0, converter.stderr)
            self.assertIn(str(executable).lower(), converter.stdout.lower())
            version = subprocess.run(
                ["powershell.exe", "-NoProfile", "-NonInteractive", "-File",
                 str(WORKDIR / "soffice.ps1"), "--version"],
                capture_output=True, text=True, env=env,
            )
            self.assertEqual(version.returncode, 0, version.stderr)
            self.assertIn("LibreOffice", version.stdout)

    def test_tesseract_wrapper_and_visual_helper_find_installed_executable(self):
        executable = Path(os.environ["ProgramFiles"]) / "Tesseract-OCR" / "tesseract.exe"
        if not executable.is_file():
            self.skipTest("Tesseract is not installed at the standard location")
        with tempfile.TemporaryDirectory() as directory:
            interpreter = Path(directory) / "fake python.cmd"
            interpreter.write_text("@echo off\r\nwhere tesseract.exe\r\nexit /b %errorlevel%\r\n")
            env = {
                **os.environ,
                "PATH": str(Path(os.environ["SystemRoot"]) / "System32"),
                "WORKDIR_PYTHON": str(interpreter),
            }
            visual = subprocess.run(
                ["powershell.exe", "-NoProfile", "-NonInteractive", "-File",
                 str(WORKDIR / "doc-visuals.ps1"), "--help"],
                capture_output=True, text=True, env=env,
            )
            self.assertEqual(visual.returncode, 0, visual.stderr)
            self.assertIn(str(executable).lower(), visual.stdout.lower())
            version = subprocess.run(
                ["powershell.exe", "-NoProfile", "-NonInteractive", "-File",
                 str(WORKDIR / "tesseract.ps1"), "--version"],
                capture_output=True, text=True, env=env,
            )
            self.assertEqual(version.returncode, 0, version.stderr)
            self.assertIn("tesseract", version.stdout.lower())

    def test_forward_arguments_and_exit_code(self):
        with tempfile.TemporaryDirectory(prefix="wrapper test ") as directory:
            interpreter = Path(directory) / "fake python.cmd"
            interpreter.write_text(
                "@echo off\r\necho ARG1=%~1\r\necho ARG2=%~2\r\n"
                "echo ARG3=%~3\r\necho ARG4=%~4\r\nexit /b 37\r\n"
            )
            env = {**os.environ, "WORKDIR_PYTHON": str(interpreter)}
            for wrapper in WRAPPERS:
                with self.subTest(wrapper=wrapper):
                    result = subprocess.run(
                        ["powershell.exe", "-NoProfile", "-NonInteractive", "-File",
                         str(WORKDIR / wrapper), "--flag", "value with spaces"],
                        capture_output=True, text=True, env=env,
                    )
                    self.assertEqual(result.returncode, 37, result.stderr)
                    self.assertIn("ARG1=" + str((WORKDIR / wrapper).with_suffix(".py")), result.stdout)
                    self.assertIn("ARG2=--flag", result.stdout)
                    self.assertIn("ARG3=value with spaces", result.stdout)
                    self.assertIn("ARG4=\n", result.stdout)

    def test_missing_interpreter_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            env = {**os.environ, "WORKDIR_PYTHON": str(Path(directory) / "missing.exe")}
            for wrapper in WRAPPERS:
                with self.subTest(wrapper=wrapper):
                    result = subprocess.run(
                        ["powershell.exe", "-NoProfile", "-NonInteractive", "-File",
                         str(WORKDIR / wrapper)],
                        capture_output=True, text=True, env=env,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertTrue(result.stderr)


if __name__ == "__main__":
    unittest.main()

import importlib.util
import io
from contextlib import redirect_stdout
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "code-graph.py"
SPEC = importlib.util.spec_from_file_location("code_graph", SCRIPT)
graph = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(graph)


class CodeGraphTest(unittest.TestCase):
    def test_outline_accepts_windows_paths(self):
        with tempfile.TemporaryDirectory() as directory:
            graph_file = Path(directory) / "graph.jsonl"
            graph.save_graph(graph_file, [{
                "file": "src/example.py",
                "start_line": 1,
                "end_line": 2,
                "kind": "function",
                "name": "example",
            }])
            for path in (r"src\example.py", r".\src\example.py", "example.py"):
                with self.subTest(path=path):
                    output = io.StringIO()
                    with redirect_stdout(output):
                        graph.cmd_outline(graph_file, path)
                    self.assertIn("function    example", output.getvalue())

    def test_platform_parser_and_capture(self):
        output = "pattern: 0, capture: 0 - function.name, start: (0, 4), end: (0, 8), text: `café`\n"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for platform, extension in (("win32", ".dll"), ("linux", ".so")):
                with self.subTest(platform=platform):
                    parser = root / ("python" + extension)
                    parser.touch()
                    result = subprocess.CompletedProcess([], 0, stdout=output, stderr="")
                    with patch.object(graph.sys, "platform", platform), \
                         patch.object(graph.subprocess, "run", return_value=result) as run:
                        records = graph.run_query_entries(root, Path("sample.py"), "python", root, root / "query.scm")
                    self.assertIn(str(parser), run.call_args.args[0])
                    self.assertEqual(records[0]["name"], "café")

    def test_missing_parser_and_failed_query_are_errors(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            extension = ".dll" if sys.platform == "win32" else ".so"
            with self.assertRaisesRegex(FileNotFoundError, "Missing parser"):
                graph.run_query_entries(root, Path("sample.py"), "python", root, root / "query.scm")
            (root / ("python" + extension)).touch()
            result = subprocess.CompletedProcess([], 1, stdout="", stderr="invalid query")
            with patch.object(graph.subprocess, "run", return_value=result), \
                 self.assertRaisesRegex(RuntimeError, "invalid query"):
                graph.run_query_entries(root, Path("sample.py"), "python", root, root / "query.scm")

    def test_discovers_untracked_but_not_ignored_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            (root / ".gitignore").write_text("ignored.py\n", encoding="utf-8")
            (root / "tracked.py").write_text("pass\n", encoding="utf-8")
            (root / "café.kt").write_text("class Example\n", encoding="utf-8")
            (root / "ignored.py").write_text("pass\n", encoding="utf-8")
            subprocess.run(["git", "-C", str(root), "add", "tracked.py"], check=True)
            self.assertEqual(
                set(graph.discover_files(root)),
                {Path("tracked.py"), Path("café.kt")},
            )


if __name__ == "__main__":
    unittest.main()

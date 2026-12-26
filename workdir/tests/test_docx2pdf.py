import importlib.util
import os
from pathlib import Path
import sys
import types
import unittest
from unittest.mock import MagicMock, patch


SCRIPT = Path(__file__).resolve().parents[1] / "docgen" / "docx2pdf.py"


def load_converter():
    uno = types.ModuleType("uno")
    uno.systemPathToFileUrl = lambda path: path
    beans = types.ModuleType("com.sun.star.beans")
    beans.PropertyValue = type("PropertyValue", (), {})
    modules = {
        "uno": uno,
        "com": types.ModuleType("com"),
        "com.sun": types.ModuleType("com.sun"),
        "com.sun.star": types.ModuleType("com.sun.star"),
        "com.sun.star.beans": beans,
    }
    spec = importlib.util.spec_from_file_location("docx2pdf", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    with patch.dict(sys.modules, modules):
        spec.loader.exec_module(module)
    return module


class ConversionTest(unittest.TestCase):
    def test_portable_profile_and_conversion(self):
        module = load_converter()
        office = MagicMock()
        document = MagicMock()
        document.getDocumentIndexes.return_value.getCount.return_value = 1
        context = MagicMock()
        context.ServiceManager.createInstanceWithContext.return_value.loadComponentFromURL.return_value = document

        with patch.object(module, "connect", return_value=context), \
             patch.object(module.subprocess, "Popen", return_value=office) as popen:
            module.main("source file.docx", "output file.pdf")

        args, kwargs = popen.call_args
        profile_arg = next(arg for arg in args[0] if arg.startswith("-env:UserInstallation="))
        self.assertIn("file:///", profile_arg)
        if os.name == "nt":
            self.assertEqual(kwargs["env"].get("FONTCONFIG_FILE"), os.environ.get("FONTCONFIG_FILE"))
        else:
            self.assertTrue(kwargs["env"]["FONTCONFIG_FILE"].endswith("fonts.conf"))
        self.assertEqual(document.getTextFields.return_value.refresh.call_count, 2)
        self.assertEqual(document.getDocumentIndexes.return_value.getByIndex.return_value.update.call_count, 2)
        self.assertEqual(document.storeToURL.call_count, 2)
        self.assertEqual(document.storeToURL.call_args_list[1].args[1][0].Value, "writer_pdf_Export")
        document.close.assert_called_once_with(True)
        office.terminate.assert_called_once()
        office.wait.assert_called_once_with(timeout=30)

    def test_office_stops_when_connection_fails(self):
        module = load_converter()
        office = MagicMock()
        with patch.object(module, "connect", side_effect=RuntimeError("connection failed")), \
             patch.object(module.subprocess, "Popen", return_value=office):
            with self.assertRaisesRegex(RuntimeError, "connection failed"):
                module.main("source.docx", "output.pdf")
        office.terminate.assert_called_once()
        office.wait.assert_called_once_with(timeout=30)


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/python3
"""Refresh TOC/fields of a .docx with headless LibreOffice and export it to PDF.

Requires a Python interpreter with the 'uno' module and soffice on PATH.
Usage: docx2pdf.py <input.docx> <output.pdf>
"""
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import uno
from com.sun.star.beans import PropertyValue

PORT = 2087
# The template uses Tahoma (not installed on Linux); DejaVu Sans has close metrics.
FONTCONFIG = """<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig><include ignore_missing="yes">/etc/fonts/fonts.conf</include>
<alias binding="same"><family>Tahoma</family><prefer><family>DejaVu Sans</family></prefer></alias>
<alias binding="same"><family>Consolas</family><prefer><family>DejaVu Sans Mono</family></prefer></alias>
</fontconfig>"""


def prop(name, value):
    p = PropertyValue()
    p.Name, p.Value = name, value
    return p


def connect():
    local = uno.getComponentContext()
    resolver = local.ServiceManager.createInstanceWithContext("com.sun.star.bridge.UnoUrlResolver", local)
    for _ in range(60):
        try:
            return resolver.resolve(f"uno:socket,host=localhost,port={PORT};urp;StarOffice.ComponentContext")
        except Exception:
            time.sleep(0.5)
    raise RuntimeError("LibreOffice did not start")


def main(source, target):
    with tempfile.TemporaryDirectory(prefix="lo-docgen-") as temp_dir:
        temp_path = Path(temp_dir)
        env = os.environ.copy()
        if os.name != "nt":
            fonts_conf = temp_path / "fonts.conf"
            fonts_conf.write_text(FONTCONFIG, encoding="utf-8")
            env["FONTCONFIG_FILE"] = str(fonts_conf)
        office = subprocess.Popen([
            "soffice", "--headless", "--invisible", "--nologo", "--norestore",
            f"-env:UserInstallation={(temp_path / 'profile').as_uri()}",
            f"--accept=socket,host=localhost,port={PORT};urp;",
        ], env=env)
        try:
            ctx = connect()
            desktop = ctx.ServiceManager.createInstanceWithContext("com.sun.star.frame.Desktop", ctx)
            doc = desktop.loadComponentFromURL(uno.systemPathToFileUrl(os.path.abspath(source)), "_blank", 0,
                                               (prop("Hidden", True),))
            # Two passes: page numbers in the TOC depend on the TOC's own length.
            for _ in range(2):
                doc.getTextFields().refresh()
                indexes = doc.getDocumentIndexes()
                for i in range(indexes.getCount()):
                    indexes.getByIndex(i).update()
            doc.storeToURL(uno.systemPathToFileUrl(os.path.abspath(source)), (prop("FilterName", "MS Word 2007 XML"),))
            doc.storeToURL(uno.systemPathToFileUrl(os.path.abspath(target)), (prop("FilterName", "writer_pdf_Export"),))
            doc.close(True)
        finally:
            office.terminate()
            office.wait(timeout=30)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])

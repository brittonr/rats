from __future__ import annotations

import json
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

from folio_tts.config import ExporterConfig
from folio_tts.exporter import ExportError, run_export, validate_export

from .helpers import make_export, write_epub


class ExportContractTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-export-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.epub = write_epub(self.tmp / "books")
        self.export = make_export(self.epub, [[("alpha", 0)], [("bravo", 0)]])
        self.fixture = self.tmp / "fixture.json"
        self.fixture.write_text(json.dumps(self.export.raw), encoding="utf-8")
        self.args = self.tmp / "args.txt"
        self.script = self.tmp / "stub-exporter.py"
        self.script.write_text(
            "import hashlib, json, os, pathlib, sys\n"
            "fixture = json.load(open(sys.argv[1], encoding='utf-8'))\n"
            "assert sys.argv[2] == 'export'\n"
            "epub = pathlib.Path(sys.argv[3])\n"
            f"pathlib.Path({str(self.args)!r}).write_text(' '.join(sys.argv[2:]), encoding='utf-8')\n"
            "fixture['book_sha256'] = hashlib.sha256(epub.read_bytes()).hexdigest()\n"
            "if os.environ.get('STUB_BAD_SHA'):\n"
            "    fixture['book_sha256'] = '0' * 64\n"
            "if os.environ.get('STUB_BAD_TEXT'):\n"
            "    fixture['chapters'][0]['sentences'][0]['text'] += 'x'\n"
            "print(json.dumps(fixture))\n",
            encoding="utf-8",
        )
        self.config = ExporterConfig(command=(sys.executable, str(self.script), str(self.fixture)))

    def test_export_invocation_and_optional_spine(self) -> None:
        result = run_export(self.epub, config=self.config)
        self.assertEqual(result.book_sha256, self.export.book_sha256)
        self.assertEqual(result.chapters[0].sentences[0].text, "alpha")
        self.assertEqual(self.args.read_text(encoding="utf-8"), f"export {self.epub}")
        result = run_export(self.epub, spine=1, config=self.config)
        self.assertEqual(result.chapter_count, 2)
        self.assertEqual(self.args.read_text(encoding="utf-8"), f"export {self.epub} 1")

    def test_sha_mismatch_is_rejected(self) -> None:
        os.environ["STUB_BAD_SHA"] = "1"
        try:
            with self.assertRaises(ExportError):
                run_export(self.epub, config=self.config)
        finally:
            os.environ.pop("STUB_BAD_SHA", None)

    def test_text_must_match_its_byte_range(self) -> None:
        os.environ["STUB_BAD_TEXT"] = "1"
        try:
            with self.assertRaises(ExportError):
                run_export(self.epub, config=self.config)
        finally:
            os.environ.pop("STUB_BAD_TEXT", None)

    def test_missing_exporter_is_reported(self) -> None:
        with self.assertRaises(ExportError):
            run_export(self.epub, config=ExporterConfig(command=("/nonexistent/folio-audio",)))

    def test_validate_rejects_duplicate_or_unordered_chapters(self) -> None:
        raw = json.loads(json.dumps(self.export.raw))
        raw["chapters"][1]["spine"] = 0
        with self.assertRaises(ExportError):
            validate_export(raw)
        raw = json.loads(json.dumps(self.export.raw))
        raw["chapters"][0]["sentences"][0]["end"] += 1
        with self.assertRaises(ExportError):
            validate_export(raw)


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env python3
"""Build an original two-chapter EPUB and matching Opus pack for Android tests."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile, ZipInfo


def render(request):
    """The companion's callable backend: local eSpeak NG, with no model download."""
    from folio_tts.pcm import Pcm

    rate = request["sample_rate"]
    speech = subprocess.run(
        ["espeak-ng", "-v", "en-us", "-s", "198", "--stdin", "--stdout"],
        input=request["text"].encode(), check=True, stdout=subprocess.PIPE, timeout=15,
    ).stdout
    pcm = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", "pipe:0", "-ar", str(rate), "-ac", "1", "-f", "s16le", "pipe:1"],
        input=speech, check=True, stdout=subprocess.PIPE, timeout=15,
    ).stdout
    return Pcm(rate, pcm)


def write_epub(path):
    def xhtml(title, body):
        return ('<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">'
                f"<head><title>{title}</title></head><body>{body}</body></html>")

    first = "The first lantern is green. We are walking toward the harbor. When this chapter ends, the next lantern lights up."
    colors = "amber violet crimson silver gold blue copper indigo scarlet yellow white pink"
    second = "".join(f"<p>The {color} lantern is our landmark. Keep walking toward the tower. "
                     "The harbor wall is on the right, and the tide is slowly coming in.</p>"
                     for color in colors.split())
    files = {
        "mimetype": "application/epub+zip",
        "META-INF/container.xml": (
            '<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0"><rootfiles>'
            '<rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>'),
        "book.opf": (
            '<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uuid">'
            '<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">'
            '<dc:identifier id="uuid">urn:folio:lantern-proof</dc:identifier><dc:title>Lantern Passage</dc:title>'
            '<dc:creator>Folio fixture</dc:creator><dc:language>en-US</dc:language>'
            '<meta property="dcterms:modified">2000-01-01T00:00:00Z</meta></metadata><manifest>'
            '<item id="one" href="one.xhtml" media-type="application/xhtml+xml"/>'
            '<item id="two" href="two.xhtml" media-type="application/xhtml+xml"/>'
            '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>'
            '</manifest><spine><itemref idref="one"/><itemref idref="two"/></spine></package>'),
        "nav.xhtml": xhtml("Contents", '<nav epub:type="toc"><ol><li><a href="one.xhtml">First lantern</a></li>'
                           '<li><a href="two.xhtml">Harbor lights</a></li></ol></nav>'),
        "one.xhtml": xhtml("First lantern", f"<p>{first}</p>"),
        "two.xhtml": xhtml("Harbor lights", second),
    }
    with ZipFile(path, "x") as archive:
        for name, content in files.items():
            archive.writestr(ZipInfo(name, (2000, 1, 1, 0, 0, 0)), content,
                             ZIP_STORED if name == "mimetype" else ZIP_DEFLATED)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, help="new output directory to expose in Android's file picker")
    parser.add_argument("exporter", type=Path, help="compiled folio-audio CLI")
    parser.add_argument("--part-ms", type=int, default=4200, help="target audio part length in milliseconds")
    args = parser.parse_args()
    exporter = args.exporter.resolve()
    if not exporter.is_file() or not os.access(exporter, os.X_OK):
        parser.error(f"not an executable folio-audio CLI: {exporter}")
    for command in ("espeak-ng", "ffmpeg"):
        if not shutil.which(command):
            parser.error(f"{command} is required on PATH")
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    epub = out / "Lantern.epub"
    write_epub(epub)
    edition = hashlib.sha256(epub.read_bytes()).hexdigest()
    script = Path(__file__).resolve()
    companion = script.parents[2] / "deploy" / "folio-tts"
    env = {**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "PYTHONPATH": str(script.parent)}
    with TemporaryDirectory() as directory:
        scratch = Path(directory)
        packs = scratch / "packs"
        config = scratch / "config.json"
        config.write_text(json.dumps({
            "library": {"roots": [str(out)]},
            "output": str(packs),
            "exporter": {"command": [str(exporter)]},
            "encoder": {"target_part_ms": args.part_ms},
            "voices": {"lantern": {
                "label": "Folio chapter-turn fixture", "backend": "callable", "model": "eSpeak NG",
                "voice": "lantern", "lang": "en-US", "licence": "Synthetic test audio", "lazy": False,
                "backend_config": {"callable": "lantern_fixture:render"},
            }},
        }), encoding="utf-8")
        subprocess.run([sys.executable, "-m", "folio_tts", "--config", str(config),
                        "synth", str(epub), "--voice", "lantern"],
                       cwd=companion, env=env, check=True, timeout=120)
        voice = packs / edition / "lantern"
        manifest = voice / "manifest.json"
        subprocess.run([str(exporter), "verify", str(epub), str(manifest)], check=True, timeout=15)
        target = out / "Lantern.folio-audio" / "lantern"
        target.mkdir(parents=True)
        shutil.copyfile(manifest, target / manifest.name)
        chapters = json.loads(manifest.read_text(encoding="utf-8"))["chapters"]
        for chapter in chapters:
            for part in chapter["parts"]:
                name = part["audio"]
                shutil.copyfile(voice / name, target / name)
    print(out)


if __name__ == "__main__":
    main()

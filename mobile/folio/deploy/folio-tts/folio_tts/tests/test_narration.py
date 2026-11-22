from __future__ import annotations

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

from folio_tts.catalog import voice_catalogue
from folio_tts.fsutil import sha256_file
from folio_tts.narration import (
    NarrationError,
    NarrationOptions,
    import_narration,
    refine_words,
)
from folio_tts.store import AudioStore

from .helpers import FakeCutter, asr_words, make_config, make_export, write_epub


A = "The lantern keeper counted every silver gull beside the quiet harbor."
B = "A common phrase repeated in the town."
C = "Amber compass needles trembled under the observatory dome."
D = "Midnight ferries carried folded letters across the black water."
E = "The archive bell rang twice for the returning cartographers."


class NarrationTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-narration-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.epub = write_epub(self.tmp / "books")
        self.export = make_export(
            self.epub,
            [
                [(A, 0), (B, 0), (C, 0)],
                [(D, 0), (E, 0)],
            ],
        )
        self.audio = self.tmp / "narration.wav"
        self.audio.write_bytes(b"RIFF-fake-narration")
        self.config = make_config(self.tmp, target_part_ms=5000)
        self.store = AudioStore(self.config.output)

    def _options(self, voice: str = "narrated", *, drm: bool = True, replace: bool = False) -> NarrationOptions:
        return NarrationOptions(
            voice_id=voice,
            narrator="Test Narrator",
            label="Test Narration",
            licence="CC0-1.0",
            attribution="Read by Test Narrator",
            drm_free_confirmed=drm,
            replace=replace,
            model="narration",
            method="asr-json",
        )

    def test_alignment_omits_unvoiced_sentence_and_tracks_coverage(self) -> None:
        words = asr_words(["welcome to this recording", A, C, D, E])
        cutter = FakeCutter()
        result = import_narration(
            self.config,
            self.store,
            self.export,
            audio=self.audio,
            words=words,
            options=self._options(),
            cutter=cutter,
            generation_factory=lambda: "aaaaaaaaaaaa",
        )
        self.assertGreater(result.anchors, 0)
        self.assertEqual(result.chapters, 2)
        self.assertEqual(result.omitted_chapters, 0)
        self.assertLess(result.coverage, 1.0)
        self.assertLess(result.confidence, 1.0)
        manifest = result.manifest
        self.assertEqual(manifest.voice.kind, "narration")
        self.assertEqual(manifest.voice.licence, "CC0-1.0")
        self.assertEqual(manifest.voice.attribution, "Read by Test Narrator")
        chapter0 = manifest.chapter(0)
        assert chapter0 is not None
        self.assertFalse(chapter0.complete)
        chapter1 = manifest.chapter(1)
        assert chapter1 is not None
        self.assertTrue(chapter1.complete)
        self.assertEqual(len(chapter0.segments), 2)
        sentence_texts = [
            A,
            C,
        ]
        previous_start = -1
        for cue, text in zip(chapter0.segments, sentence_texts):
            self.assertGreater(cue[1], previous_start)
            self.assertEqual(cue[2] - cue[1], len(text.encode("utf-8")))
            previous_start = cue[1]
        self.assertLess(chapter0.coverage, 1.0)
        self.assertEqual(len(cutter.calls), 2)
        for chapter in manifest.chapters:
            for part in chapter.parts:
                self.assertTrue(part.audio.endswith(".opus"))
                self.assertNotIn("/", part.audio)
                path = self.store.voice_dir(self.export.book_sha256, "narrated") / part.audio
                self.assertEqual(sha256_file(path), part.sha256)
            for cue in chapter.segments:
                containing = [
                    part
                    for part in chapter.parts
                    if part.t0 <= cue[3] < part.t0 + part.duration_ms
                ]
                self.assertEqual(len(containing), 1)
                self.assertLessEqual(cue[4], containing[0].t0 + containing[0].duration_ms)
            previous_end = 0
            for cue in chapter.segments:
                self.assertGreaterEqual(cue[3], previous_end)
                self.assertGreater(cue[4], cue[3])
                previous_end = cue[4]
            for word in chapter.words:
                self.assertTrue(
                    any(
                        cue[0] == word[0]
                        and cue[1] <= word[1]
                        and word[2] <= cue[2]
                        and cue[3] <= word[3]
                        and word[4] <= cue[4]
                        for cue in chapter.segments
                    )
                )
        state = self.store.load_narration_state(self.export.book_sha256, "narrated")
        assert state is not None
        self.assertTrue(state["complete"])
        self.assertEqual(state["omitted_chapters"], [])

    def test_missing_chapter_is_omitted_and_voice_is_ready_for_the_rest(self) -> None:
        words = asr_words([A, C])
        result = import_narration(
            self.config,
            self.store,
            self.export,
            audio=self.audio,
            words=words,
            options=self._options(),
            cutter=FakeCutter(),
            generation_factory=lambda: "aaaaaaaaaaaa",
        )
        self.assertEqual([chapter.spine for chapter in result.manifest.chapters], [0])
        self.assertEqual(result.omitted_chapters, 1)
        state = self.store.load_narration_state(self.export.book_sha256, "narrated")
        assert state is not None
        self.assertEqual(state["omitted_chapters"], [1])
        voices = voice_catalogue(
            self.export.book_sha256,
            config=self.config,
            store=self.store,
            active=lambda sha, voice: None,
        )
        narration = next(voice for voice in voices if voice["id"] == "narrated")
        self.assertEqual(narration["status"], "ready")
        self.assertEqual(narration["kind"], "narration")
        self.assertEqual(narration["licence"], "CC0-1.0")
        self.assertEqual(narration["narrator"], "Test Narrator")

    def test_parts_are_cut_between_sentences(self) -> None:
        config = make_config(self.tmp, target_part_ms=1000)
        store = AudioStore(config.output)
        result = import_narration(
            config,
            store,
            self.export,
            audio=self.audio,
            words=asr_words([A, C, D, E]),
            options=self._options(),
            cutter=FakeCutter(),
            generation_factory=lambda: "aaaaaaaaaaaa",
        )
        chapter0 = result.manifest.chapter(0)
        assert chapter0 is not None
        self.assertGreaterEqual(len(chapter0.parts), 2)
        for chapter in result.manifest.chapters:
            for cue in chapter.segments:
                self.assertTrue(
                    any(part.t0 <= cue[3] < part.t0 + part.duration_ms for part in chapter.parts)
                )
                self.assertTrue(
                    any(
                        part.t0 <= cue[3] and cue[4] <= part.t0 + part.duration_ms
                        for part in chapter.parts
                    )
                )

    def test_drm_confirmation_is_required(self) -> None:
        with self.assertRaises(NarrationError):
            import_narration(
                self.config,
                self.store,
                self.export,
                audio=self.audio,
                words=asr_words([A]),
                options=self._options(drm=False),
                cutter=FakeCutter(),
            )

    def test_replace_failure_leaves_previous_manifest_intact(self) -> None:
        import_narration(
            self.config,
            self.store,
            self.export,
            audio=self.audio,
            words=asr_words([A, C, D, E]),
            options=self._options(),
            cutter=FakeCutter(),
            generation_factory=lambda: "aaaaaaaaaaaa",
        )
        path = self.store.manifest_path(self.export.book_sha256, "narrated")
        before = path.read_bytes()
        old = self.store.load_manifest(self.export.book_sha256, "narrated")
        assert old is not None
        with self.assertRaises(RuntimeError):
            import_narration(
                self.config,
                self.store,
                self.export,
                audio=self.audio,
                words=asr_words([A, C, D, E]),
                options=self._options(replace=True),
                cutter=FakeCutter(fail_on_call=2),
                generation_factory=lambda: "bbbbbbbbbbbb",
            )
        self.assertEqual(path.read_bytes(), before)
        after = self.store.load_manifest(self.export.book_sha256, "narrated")
        assert after is not None
        self.assertEqual(
            [part.audio for chapter in old.chapters for part in chapter.parts],
            [part.audio for chapter in after.chapters for part in chapter.parts],
        )

    def test_external_refinement_command_contract(self) -> None:
        script = self.tmp / "refine.py"
        marker = self.tmp / "refined.marker"
        script.write_text(
            "import json, sys\n"
            "request = json.load(open(sys.argv[1], encoding='utf-8'))\n"
            "json.dump({'words': request['words']}, open(sys.argv[2], 'w', encoding='utf-8'))\n"
            f"open({str(marker)!r}, 'w', encoding='utf-8').write('called')\n",
            encoding="utf-8",
        )
        words = asr_words([A])
        refined = refine_words(
            f"{sys.executable} {script} {{input}} {{output}}",
            export=self.export,
            audio=self.audio,
            words=words,
        )
        self.assertEqual(len(refined), len(words))
        self.assertEqual(marker.read_text(encoding="utf-8"), "called")


if __name__ == "__main__":
    unittest.main()

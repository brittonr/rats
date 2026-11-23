from __future__ import annotations

import shutil
import tempfile
import unittest
from dataclasses import replace
from pathlib import Path
from unittest import mock

from folio_tts.backends import BackendUtterance
from folio_tts.config import AsrConfig, ExpressiveConfig, QualityConfig, TimingConfig
from folio_tts.exporter import Sentence
from folio_tts.pcm import Pcm
from folio_tts.quality import AsrResult
from folio_tts.store import AudioStore
from folio_tts.synth import SynthesisEngine, SynthesisError, plan_units

from .helpers import FakeBackend, FakeEncoder, FixedExports, make_config, make_export, write_epub


def _sentence(text: str, start: int, *, block: int = 0, after_ms: int = 0) -> Sentence:
    return Sentence(
        block=block,
        start=start,
        end=start + len(text.encode("utf-8")),
        text=text,
        after_ms=after_ms,
    )


class GrowingBackend:
    def __init__(self, durations: list[int]):
        self.durations = durations
        self.calls = 0

    def synthesize(self, text: str, voice) -> Pcm:
        duration = self.durations[min(self.calls, len(self.durations) - 1)]
        self.calls += 1
        return Pcm(1000, b"\x00\x00" * duration)


class GroupedBackend:
    def __init__(self):
        self.group_calls: list[tuple[str, ...]] = []

    def synthesize(self, text: str, voice) -> Pcm:
        raise AssertionError("grouped backend should receive one paragraph call")

    def synthesize_group(self, texts: tuple[str, ...], voice) -> BackendUtterance:
        self.group_calls.append(texts)
        return BackendUtterance(
            pcm=Pcm(1000, b"\x00\x00" * 1000),
            sentence_times_ms=((0, 300), (300, 1000)),
        )


def _fake_timing(request: dict) -> dict:
    return {
        "words": [
            {"text": "hello", "start_ms": 0, "end_ms": 200, "confidence": 0.9},
            {"text": "world", "start_ms": 300, "end_ms": 500, "confidence": 0.9},
        ]
    }


class ExpressiveSynthesisTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-expressive-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def _setup(self, chapters, *, backend=None, config=None):
        epub = write_epub(self.tmp / "books")
        export = make_export(epub, chapters)
        config = config or make_config(self.tmp, target_part_ms=5000)
        store = AudioStore(config.output)
        backend = backend or FakeBackend()
        engine = SynthesisEngine(
            config,
            store,
            FixedExports(export),
            encoder=FakeEncoder(),
            backend_factory=lambda voice: backend,
        )
        return config, store, export, engine, backend

    def test_default_stays_one_call_per_sentence_without_words(self) -> None:
        backend = FakeBackend()
        config, store, export, engine, _backend = self._setup(
            [[("alpha", 0), ("bravo", 0)]], backend=backend
        )
        entry = engine.synthesize_chapter(export, config.voices["reader"], 0)
        self.assertEqual(backend.calls, ["alpha", "bravo"])
        self.assertEqual(entry.words, ())
        self.assertEqual(
            [segment[3:5] for segment in entry.segments],
            [(0, 600), (600, 1200)],
        )

    def test_bounded_retry_never_publishes_the_rejected_attempt(self) -> None:
        backend = GrowingBackend([100, 200])
        config = replace(
            make_config(self.tmp, target_part_ms=5000),
            quality=QualityConfig(enabled=True, min_accuracy=1.0, retries=1),
            asr=AsrConfig(mode="callable", callable="unused"),
        )
        _config, store, export, engine, _backend = self._setup(
            [[("alpha", 0)]], backend=backend, config=config
        )
        calls: list[int] = []

        def fake_asr(asr_config, pcm, *, reference_text, language, voice, ffmpeg="ffmpeg"):
            calls.append(pcm.frames)
            return AsrResult(text="wrong" if len(calls) == 1 else "alpha")

        with mock.patch("folio_tts.synth.quality.run_asr", side_effect=fake_asr):
            entry = engine.synthesize_chapter(export, config.voices["reader"], 0)
        self.assertEqual(backend.calls, 2)
        self.assertEqual(calls, [100, 200])
        self.assertEqual(entry.duration_ms, 200)
        self.assertEqual([segment[3:5] for segment in entry.segments], [(0, 200)])
        self.assertEqual(len(entry.parts), 1)

    def test_rejected_unit_is_not_published(self) -> None:
        backend = GrowingBackend([100])
        config = replace(
            make_config(self.tmp, target_part_ms=5000),
            quality=QualityConfig(enabled=True, min_accuracy=1.0, retries=0),
            asr=AsrConfig(mode="callable", callable="unused"),
        )
        _config, store, export, engine, _backend = self._setup(
            [[("alpha", 0)]], backend=backend, config=config
        )

        with mock.patch(
            "folio_tts.synth.quality.run_asr",
            return_value=AsrResult(text="wrong"),
        ):
            with self.assertRaises(SynthesisError):
                engine.synthesize_chapter(export, config.voices["reader"], 0)

        self.assertIsNone(store.load_manifest(export.book_sha256, "reader"))
        directory = store.voice_dir(export.book_sha256, "reader")
        self.assertEqual(list(directory.glob("*.opus")), [])

    def test_rejected_later_unit_leaves_only_a_truthful_prefix(self) -> None:
        backend = FakeBackend(durations_ms={"alpha": 200, "bravo": 100})
        config = replace(
            make_config(self.tmp, target_part_ms=150),
            quality=QualityConfig(enabled=True, min_accuracy=1.0, retries=0),
            asr=AsrConfig(mode="callable", callable="unused"),
        )
        _config, store, export, engine, _backend = self._setup(
            [[("alpha", 0), ("bravo", 0)]], backend=backend, config=config
        )

        def fake_asr(asr_config, pcm, *, reference_text, language, voice, ffmpeg="ffmpeg"):
            return AsrResult(text="alpha" if reference_text == "alpha" else "wrong")

        with mock.patch("folio_tts.synth.quality.run_asr", side_effect=fake_asr):
            with self.assertRaises(SynthesisError):
                engine.synthesize_chapter(export, config.voices["reader"], 0)

        manifest = store.load_manifest(export.book_sha256, "reader")
        self.assertIsNotNone(manifest)
        chapter = manifest.chapter(0)
        self.assertIsNotNone(chapter)
        self.assertFalse(chapter.complete)
        self.assertEqual(len(chapter.parts), 1)
        self.assertEqual(len(chapter.segments), 1)
        self.assertEqual(chapter.segments[0][1:3], (0, 5))
        self.assertEqual(chapter.duration_ms, 200)

    def test_paragraph_call_and_parts_shape(self) -> None:
        backend = GroupedBackend()
        config = replace(
            make_config(self.tmp, target_part_ms=5000),
            expressive=ExpressiveConfig(enabled=True, max_chars=200, max_sentences=4),
        )
        config, store, export, engine, _backend = self._setup(
            [[("hello", 0), ("world", 0)]], backend=backend, config=config
        )
        entry = engine.synthesize_chapter(export, config.voices["reader"], 0)
        self.assertEqual(backend.group_calls, [("hello", "world")])
        self.assertEqual(len(entry.parts), 1)
        self.assertEqual(
            [segment[3:5] for segment in entry.segments], [(0, 300), (300, 1000)]
        )
        self.assertEqual(entry.duration_ms, 1000)
        self.assertEqual(entry.words, ())

    def test_voice_level_expressive_override_drives_grouping(self) -> None:
        backend = GroupedBackend()
        base = make_config(self.tmp, target_part_ms=5000)
        voice = replace(
            base.voices["reader"],
            expressive=ExpressiveConfig(enabled=True, max_chars=200, max_sentences=4),
        )
        config = replace(base, voices={"reader": voice})
        config, store, export, engine, _backend = self._setup(
            [[("hello", 0), ("world", 0)]], backend=backend, config=config
        )
        entry = engine.synthesize_chapter(export, config.voices["reader"], 0)
        self.assertEqual(backend.group_calls, [("hello", "world")])
        self.assertEqual(len(entry.segments), 2)

    def test_operator_timing_hook_maps_words_and_sentences(self) -> None:
        backend = GroupedBackend()
        backend.synthesize_group = lambda texts, voice: BackendUtterance(
            pcm=Pcm(1000, b"\x00\x00" * 1000)
        )
        config = replace(
            make_config(self.tmp, target_part_ms=5000),
            expressive=ExpressiveConfig(enabled=True, max_chars=200, max_sentences=4),
            timing=TimingConfig(mode="callable", callable=f"{__name__}:_fake_timing"),
        )
        config, store, export, engine, _backend = self._setup(
            [[("hello", 0), ("world", 0)]], backend=backend, config=config
        )
        entry = engine.synthesize_chapter(export, config.voices["reader"], 0)
        self.assertEqual([segment[3:5] for segment in entry.segments], [(0, 250), (250, 1000)])
        self.assertEqual(entry.words, ((0, 0, 5, 0, 200), (0, 6, 11, 300, 500)))


class PlanUnitsTests(unittest.TestCase):
    def test_disabled_is_one_sentence_per_unit(self) -> None:
        sentences = (_sentence("one", 0), _sentence("two", 4))
        units = plan_units(sentences, ExpressiveConfig(enabled=False))
        self.assertEqual([unit.text for unit in units], ["one", "two"])

    def test_same_block_is_grouped(self) -> None:
        # Ordinary sentences from folio-audio export carry a nonzero pause.
        sentences = (_sentence("Ready?", 0, after_ms=450), _sentence("Ready.", 7, after_ms=400))
        units = plan_units(sentences, ExpressiveConfig(enabled=True, max_chars=100))
        self.assertEqual([unit.text for unit in units], ["Ready? Ready."])

    def test_block_boundary_forced_word_split_and_limits_split_units(self) -> None:
        second_block = _sentence("two", 4, block=1)
        units = plan_units(
            (_sentence("one", 0), second_block),
            ExpressiveConfig(enabled=True, max_chars=100),
        )
        self.assertEqual(len(units), 2)

        forced = (_sentence("unbroken", 0), _sentence("word", 8))
        units = plan_units(forced, ExpressiveConfig(enabled=True, max_chars=100))
        self.assertEqual(len(units), 2)

        too_long = (_sentence("one", 0), _sentence("two", 4))
        units = plan_units(too_long, ExpressiveConfig(enabled=True, max_chars=6))
        self.assertEqual(len(units), 2)

        one_sentence = (_sentence("one", 0), _sentence("two", 4))
        units = plan_units(
            one_sentence, ExpressiveConfig(enabled=True, max_chars=100, max_sentences=1)
        )
        self.assertEqual(len(units), 2)


if __name__ == "__main__":
    unittest.main()

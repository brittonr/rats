from __future__ import annotations

import json
import shutil
import tempfile
import unittest
from pathlib import Path

from folio_tts.backends import (
    BackendError,
    ChatterboxBackend,
    _chatterbox_model_path,
    create_backend,
)
from folio_tts.config import Config, ConfigError, load_config


class ConfigTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-config-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def _load(self, raw: dict) -> Config:
        path = self.tmp / "config.json"
        path.write_text(json.dumps(raw), encoding="utf-8")
        return load_config(path)

    def _chatterbox(self) -> dict:
        return {
            "backend": "chatterbox",
            "model": "Chatterbox-Turbo-350M",
            "voice": "preset",
            "lang": "en-US",
            "licence": "MIT",
            "attribution": "Chatterbox Turbo by Resemble AI",
            "backend_config": {"device": "cpu"},
        }

    def test_chatterbox_preset_voice_is_accepted(self) -> None:
        config = self._load({"voices": {"turbo": self._chatterbox()}})
        voice = config.voice("turbo")
        self.assertIsNotNone(voice)
        self.assertEqual(voice.backend, "chatterbox")
        self.assertEqual(voice.backend_config["device"], "cpu")
        self.assertIsInstance(create_backend(voice), ChatterboxBackend)

    def test_chatterbox_rejects_non_english_language(self) -> None:
        raw = {"voices": {"turbo": {**self._chatterbox(), "lang": "fr-FR"}}}
        with self.assertRaises(ConfigError):
            self._load(raw)

    def test_chatterbox_model_path_must_be_a_local_directory(self) -> None:
        voice = self._load(
            {
                "voices": {
                    "turbo": {
                        **self._chatterbox(),
                        "backend_config": {"model_path": str(self.tmp / "missing")},
                    }
                }
            }
        ).voice("turbo")
        with self.assertRaises(BackendError):
            _chatterbox_model_path(voice)
        weights = self.tmp / "weights"
        weights.mkdir()
        voice = self._load(
            {
                "voices": {
                    "turbo": {
                        **self._chatterbox(),
                        "backend_config": {"model_path": str(weights)},
                    }
                }
            }
        ).voice("turbo")
        self.assertEqual(_chatterbox_model_path(voice), weights)

    def test_expressive_quality_and_timing_parse(self) -> None:
        config = self._load(
            {
                "voices": {"turbo": self._chatterbox()},
                "expressive": {"enabled": True, "max_chars": 600, "max_sentences": 6},
                "quality": {"enabled": True, "min_accuracy": 0.95, "retries": 2},
                "asr": {"mode": "callable", "callable": "pkg.module:run"},
                "timing": {"mode": "callable", "callable": "pkg.module:align"},
            }
        )
        self.assertTrue(config.expressive.enabled)
        self.assertEqual(config.expressive.max_chars, 600)
        self.assertEqual(config.expressive.max_sentences, 6)
        self.assertTrue(config.quality.enabled)
        self.assertEqual(config.quality.min_accuracy, 0.95)
        self.assertEqual(config.quality.retries, 2)
        self.assertEqual(config.asr.mode, "callable")
        self.assertEqual(config.timing.callable, "pkg.module:align")

    def test_voice_level_overrides_parse(self) -> None:
        voice = {
            **self._chatterbox(),
            "expressive": {"enabled": True, "max_chars": 500, "max_sentences": 5},
            "quality": {"enabled": True, "min_accuracy": 0.99, "retries": 0},
            "asr": {"mode": "callable", "callable": "pkg.module:asr"},
            "timing": {"mode": "callable", "callable": "folio_tts.ctc:align"},
        }
        config = self._load({"voices": {"turbo": voice}})
        parsed = config.voice("turbo")
        self.assertIsNotNone(parsed.expressive)
        self.assertTrue(parsed.expressive.enabled)
        self.assertEqual(parsed.expressive.max_chars, 500)
        self.assertTrue(parsed.quality.enabled)
        self.assertEqual(parsed.asr.callable, "pkg.module:asr")
        self.assertEqual(parsed.timing.callable, "folio_tts.ctc:align")

    def test_quality_requires_real_asr_or_hook(self) -> None:
        with self.assertRaises(ConfigError):
            self._load(
                {
                    "voices": {"turbo": self._chatterbox()},
                    "quality": {"enabled": True},
                }
            )
        with self.assertRaises(ConfigError):
            self._load(
                {
                    "voices": {
                        "turbo": {
                            **self._chatterbox(),
                            "quality": {"enabled": True},
                        }
                    }
                }
            )

    def test_callable_modes_require_callable_specs(self) -> None:
        with self.assertRaises(ConfigError):
            self._load(
                {
                    "voices": {"turbo": self._chatterbox()},
                    "asr": {"mode": "callable"},
                }
            )
        with self.assertRaises(ConfigError):
            self._load(
                {
                    "voices": {"turbo": self._chatterbox()},
                    "timing": {"mode": "callable"},
                }
            )

    def test_invalid_expressive_bounds_are_rejected(self) -> None:
        with self.assertRaises(ConfigError):
            self._load(
                {
                    "voices": {"turbo": self._chatterbox()},
                    "expressive": {"max_chars": 1},
                }
            )

    def test_lazy_defaults_true_and_accepts_false_per_voice(self) -> None:
        config = self._load({"voices": {"turbo": self._chatterbox()}})
        self.assertTrue(config.voice("turbo").lazy)
        config = self._load(
            {"voices": {"turbo": {**self._chatterbox(), "lazy": False}}}
        )
        self.assertFalse(config.voice("turbo").lazy)


if __name__ == "__main__":
    unittest.main()

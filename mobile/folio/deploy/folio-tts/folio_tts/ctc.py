"""Optional English CTC timing callable using TorchAudio 2.6's Wav2Vec2.

Use after the independent ASR quality gate. Forced alignment assumes the supplied
words are present; it is not verification that the synthesizer spoke them.
"""

from __future__ import annotations

import os
import re
import unicodedata
import wave
from functools import lru_cache
from math import exp
from pathlib import Path

from .tokens import TOKEN_RE


class UnsupportedText(ValueError):
    """This checkpoint cannot represent the requested text."""


@lru_cache(maxsize=1)
def _model(device: str):
    import torchaudio

    bundle = torchaudio.pipelines.WAV2VEC2_ASR_BASE_960H
    return bundle.get_model().to(device).eval(), bundle.get_labels(), bundle.sample_rate


def transcript(text: str) -> list[tuple[str, str]]:
    words = TOKEN_RE.findall(text)
    if not words or len(words) > 600:
        raise UnsupportedText("CTC alignment needs one short passage (1–600 words)")
    # This checkpoint has no digit tokens. The user can choose the ASR timing
    # path for numerals, rather than forcing a guessed spoken expansion.
    normalized = []
    for word in words:
        letters = "".join(ch for ch in unicodedata.normalize("NFKD", word) if not unicodedata.combining(ch))
        letters = letters.replace("’", "'").upper()
        if not re.fullmatch(r"[A-Z]+(?:'[A-Z]+)*", letters):
            raise UnsupportedText(f"CTC needs English words written out: {word!r}")
        normalized.append((word, letters))
    return normalized


def align(request: dict) -> dict:
    """Align the supplied English text to a mono PCM WAV and return word ranges."""
    language = str(request.get("language", "en")).lower().replace("_", "-").split("-", 1)[0]
    if language not in ("", "en"):
        raise UnsupportedText("the Wav2Vec2 CTC timing callable only supports English")
    normalized = transcript(request["text"])
    try:
        import torch
        from torchaudio.functional import forced_align, merge_tokens, resample
    except (ImportError, OSError) as error:
        raise ValueError("CTC timing needs compatible PyTorch and TorchAudio 2.6 wheels") from error

    with wave.open(str(Path(request["audio_path"])), "rb") as wav:
        rate = wav.getframerate()
        if wav.getnchannels() != 1 or wav.getsampwidth() != 2 or rate <= 0:
            raise ValueError("CTC alignment needs a mono signed-16-bit PCM WAV")
        if not 0 < wav.getnframes() <= rate * 300:
            raise ValueError("CTC alignment needs positive audio no longer than five minutes")
        audio = bytearray(wav.readframes(wav.getnframes()))

    device = os.environ.get("FOLIO_CTC_DEVICE", "cpu")
    model, labels, sample_rate = _model(device)
    vocabulary = {character: index for index, character in enumerate(labels)}
    expected = [vocabulary[ch] for ch in "|".join(letters for _, letters in normalized)]
    target = torch.tensor([expected], dtype=torch.int32, device=device)
    waveform = torch.frombuffer(audio, dtype=torch.int16).to(device=device, dtype=torch.float32).unsqueeze(0)
    with torch.inference_mode():
        waveform = resample(waveform / 32768.0, rate, sample_rate)
        emission, _ = model(waveform)
        tokens, scores = forced_align(emission.log_softmax(dim=-1), target, blank=0)
        spans = merge_tokens(tokens[0], scores[0], blank=0)
    if [span.token for span in spans] != expected:
        raise ValueError("CTC alignment did not recover every transcript token")

    frame_ms = len(audio) * 500.0 / (rate * emission.size(1))
    result = []
    start = 0
    for original, letters in normalized:
        end = start + len(letters)
        chunk = spans[start:end]
        t0, t1 = round(chunk[0].start * frame_ms), round(chunk[-1].end * frame_ms)
        if t1 <= t0:
            raise ValueError("CTC produced an empty word range")
        result.append({
            "text": original, "start_ms": t0, "end_ms": t1,
            "confidence": exp(sum(token.score for token in chunk) / len(chunk)),
        })
        start = end + 1  # skip the separator token
    return {"words": result}

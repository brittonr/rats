"""Server-side EPUB allow-list resolution by SHA-256.

The HTTP API never accepts a path or bytes. A book is addressable only when a
configured root contains it (or an explicit allow-list names it) and its bytes
hash to the requested identifier.
"""

from __future__ import annotations

import json
import os
import threading
import time
from pathlib import Path
from typing import Any

from .config import LibraryConfig
from .fsutil import sha256_file
from .ids import valid_sha256


class LibraryError(RuntimeError):
    pass


class BookNotFound(LibraryError):
    pass


class BookLibrary:
    def __init__(
        self,
        config: LibraryConfig,
        *,
        refresh_s: float = 30.0,
        clock=time.monotonic,
    ):
        self._config = config
        self._refresh_s = refresh_s
        self._clock = clock
        self._lock = threading.Lock()
        self._index: dict[str, Path] | None = None
        self._indexed_at = 0.0
        self._hashes: dict[tuple[str, int, int], str] = {}
        if config.allowlist is not None and not config.allowlist.is_file():
            raise LibraryError(f"allow-list does not exist: {config.allowlist}")

    def _hash(self, path: Path) -> str | None:
        try:
            stat = path.stat()
        except OSError:
            return None
        if not path.is_file() or path.suffix.lower() != ".epub":
            return None
        key = (str(path.resolve(strict=False)), stat.st_mtime_ns, stat.st_size)
        cached = self._hashes.get(key)
        if cached is not None:
            return cached
        try:
            digest = sha256_file(path)
        except OSError:
            return None
        self._hashes[key] = digest
        return digest

    def _load_allowlist(self) -> dict[str, Path]:
        path = self._config.allowlist
        assert path is not None
        try:
            raw = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise LibraryError(f"cannot read allow-list: {error}") from error
        entries: list[Any]
        if isinstance(raw, dict):
            entries = [{"sha256": key, "path": value} for key, value in raw.items()]
        elif isinstance(raw, list):
            entries = raw
        else:
            raise LibraryError("allow-list must be an object or array")
        index: dict[str, Path] = {}
        for entry in entries:
            if isinstance(entry, str):
                book = Path(entry).expanduser().resolve(strict=False)
                digest = self._hash(book)
                if digest is None:
                    continue
            elif isinstance(entry, dict):
                raw_path = entry.get("path")
                if not isinstance(raw_path, str):
                    raise LibraryError("allow-list entry is missing path")
                book = Path(raw_path).expanduser().resolve(strict=False)
                digest = entry.get("sha256")
                if digest is None:
                    digest = self._hash(book)
                if not valid_sha256(digest):
                    raise LibraryError(f"allow-list entry has an invalid SHA-256: {raw_path}")
                if self._hash(book) != digest:
                    continue
                if not book.is_file() or book.suffix.lower() != ".epub":
                    continue
            else:
                raise LibraryError("allow-list entries must be paths or objects")
            index.setdefault(digest, book)
        return index

    def _scan_roots(self) -> dict[str, Path]:
        index: dict[str, Path] = {}
        for root in self._config.roots:
            try:
                resolved_root = root.resolve(strict=True)
            except OSError:
                continue
            if not resolved_root.is_dir():
                continue
            for directory, dirnames, filenames in os.walk(resolved_root, followlinks=False):
                dirnames[:] = sorted(name for name in dirnames if not name.startswith("."))
                for name in sorted(filenames):
                    if name.startswith(".") or not name.lower().endswith(".epub"):
                        continue
                    candidate = Path(directory) / name
                    try:
                        resolved = candidate.resolve(strict=True)
                    except OSError:
                        continue
                    if not resolved.is_relative_to(resolved_root) or not resolved.is_file():
                        continue
                    digest = self._hash(resolved)
                    if digest is not None:
                        index.setdefault(digest, resolved)
        return index

    def _refresh(self) -> dict[str, Path]:
        now = self._clock()
        if self._index is not None and now - self._indexed_at < self._refresh_s:
            return self._index
        index = self._load_allowlist() if self._config.allowlist else self._scan_roots()
        self._index = index
        self._indexed_at = now
        return index

    def resolve(self, sha: str) -> Path:
        if not valid_sha256(sha):
            raise BookNotFound("unknown book")
        with self._lock:
            index = self._refresh()
            path = index.get(sha)
            if path is None:
                # A new file may have appeared since the last refresh.
                self._index = None
                index = self._refresh()
                path = index.get(sha)
            if path is None or not path.is_file():
                raise BookNotFound("unknown book")
            return path

    def has(self, sha: str) -> bool:
        try:
            self.resolve(sha)
            return True
        except BookNotFound:
            return False

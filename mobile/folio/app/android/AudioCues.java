package ch.robitzs.rats.reader;

import java.util.List;

/**
 * Locator and timing lookups for one prepared chapter part.
 *
 * These are pure functions so the continuation rule and the seek anchor can be
 * checked without Android. A byte offset is always within {@code block}; an
 * audio time is chapter-relative, even when the part's own {@code t0} is not
 * zero.
 */
final class AudioCues {
    static final class Line {
        final int block;
        final int start;
        final int end;
        final float progress;
        final String text;
        final long t0;
        final long t1;
        final long afterMs;

        Line(int block, int start, int end, float progress, String text,
             long t0, long t1, long afterMs) {
            this.block = block;
            this.start = start;
            this.end = end;
            this.progress = progress;
            this.text = text;
            this.t0 = t0;
            this.t1 = t1;
            this.afterMs = afterMs;
        }
    }

    static final class Word {
        final int block;
        final int start;
        final int end;
        final long t0;
        final long t1;

        Word(int block, int start, int end, long t0, long t1) {
            this.block = block;
            this.start = start;
            this.end = end;
            this.t0 = t0;
            this.t1 = t1;
        }
    }

    static final class Part {
        final String path;
        final long t0;
        final long durationMs;

        Part(String path, long t0, long durationMs) {
            this.path = path;
            this.t0 = t0;
            this.durationMs = durationMs;
        }
    }

    private AudioCues() {
    }

    /**
     * Index of the line containing {@code offset}, or the next line at/after
     * it. Returns -1 when the prepared prefix has already ended.
     */
    static int findLine(List<Line> lines, int block, int offset) {
        for (int index = 0; index < lines.size(); index++) {
            Line line = lines.get(index);
            if (line.block == block) {
                if (offset < line.start) {
                    return index;
                }
                if (offset < line.end) {
                    return index;
                }
                continue;
            }
            if (line.block > block) {
                return index;
            }
        }
        return -1;
    }

    /** Index of the word containing the locator, or -1 to use sentence timing. */
    static int findWord(List<Word> words, int block, int offset) {
        for (int index = 0; index < words.size(); index++) {
            Word word = words.get(index);
            if (word.block == block && word.start <= offset && offset < word.end) {
                return index;
            }
        }
        return -1;
    }

    /** Last started word, only if it belongs to the current timed sentence. */
    static int wordAt(List<Word> words, Line line, long chapterMs) {
        int low = 0;
        int high = words.size();
        while (low < high) {
            int middle = (low + high) >>> 1;
            if (words.get(middle).t0 <= chapterMs) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        int index = low - 1;
        return index >= 0 && containsWord(line, words.get(index)) ? index : -1;
    }

    static boolean containsWord(Line line, Word word) {
        return word.block == line.block && word.start >= line.start && word.end <= line.end
            && word.t0 >= line.t0 && word.t0 < line.t1;
    }

    /** Last part whose start is at or before the chapter time. */
    static int partAt(List<Part> parts, long chapterMs) {
        if (parts.isEmpty()) {
            return -1;
        }
        int low = 0;
        int high = parts.size() - 1;
        int found = 0;
        while (low <= high) {
            int middle = (low + high) >>> 1;
            if (parts.get(middle).t0 <= chapterMs) {
                found = middle;
                low = middle + 1;
            } else {
                high = middle - 1;
            }
        }
        return found;
    }

    /** First timed sentence whose cue has not ended, including the next one in a pause. */
    static int lineAtTime(List<Line> lines, long chapterMs) {
        int low = 0;
        int high = lines.size();
        while (low < high) {
            int middle = (low + high) >>> 1;
            if (lines.get(middle).t1 <= chapterMs) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        return low < lines.size() ? low : -1;
    }

    /** Last line whose start is at or before the scrub time. */
    static int seekLine(List<Line> lines, long chapterMs) {
        int lo = 0;
        int hi = lines.size();
        while (lo < hi) {
            int mid = (lo + hi) >>> 1;
            if (lines.get(mid).t0 <= chapterMs) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        return lo - 1;
    }

    /** Last sentence within the completed part, whose end is exclusive. */
    static Line lastLineInPart(List<Line> lines, long startMs, long endMs) {
        int index = seekLine(lines, endMs - 1);
        if (index < 0) {
            return null;
        }
        Line line = lines.get(index);
        return line.t0 >= startMs && line.t1 <= endMs ? line : null;
    }

    /**
     * The next request after one prepared part is exhausted.
     *
     * Returns {@code {spine, block, offset}} for the same spine when the part
     * was not the end of the chapter, the next spine when it was, and
     * {@code null} when the book is finished. An empty, unfinished part
     * returns {@code null} so the caller can retry the request it already has
     * rather than guessing a position.
     */
    static int[] continuation(boolean complete, int spine, int chapterCount, List<Line> lines) {
        if (complete) {
            int next = spine + 1;
            if (next >= 0 && next < chapterCount) {
                return new int[] {next, 0, 0};
            }
            return null;
        }
        if (lines.isEmpty()) {
            return null;
        }
        Line last = lines.get(lines.size() - 1);
        return new int[] {spine, last.block, last.end};
    }

    /**
     * A switch at a confirmed paused cue must actually contain that byte.
     * Other handovers may advance to a following cue, or land at the exact
     * end of a prepared part and continue from there.
     */
    static boolean covers(List<Line> lines, int candidateSpine, int anchorSpine,
                          int block, int offset, boolean requireContainingCue) {
        if (candidateSpine != anchorSpine) {
            return false;
        }
        int index = findLine(lines, block, offset);
        if (index >= 0) {
            Line line = lines.get(index);
            return !requireContainingCue || (line.block == block && line.start <= offset);
        }
        if (requireContainingCue || lines.isEmpty()) {
            return false;
        }
        Line last = lines.get(lines.size() - 1);
        return block == last.block && offset == last.end;
    }
}

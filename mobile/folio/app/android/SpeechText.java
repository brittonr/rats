package ch.robitzs.rats.reader;

import java.util.ArrayList;
import java.util.List;

/**
 * Text slicing shared by the listening service.
 *
 * The Rust seam already supplies canonical sentence text, so this class never
 * invents sentence boundaries. It maps UTF-16 engine offsets to the UTF-8 byte
 * locators used by the reader and, only if an engine rejects a very long line,
 * splits at whitespace under the engine's hard input limit.
 */
final class SpeechText {
    static final class Chunk {
        final int start;
        final int end;
        final String text;

        Chunk(int start, int end, String text) {
            this.start = start;
            this.end = end;
            this.text = text;
        }
    }

    private SpeechText() {
    }

    /**
     * One chunk unless {@code maxUtf16} is exceeded. A forced split prefers the
     * last whitespace in the back half of the window, so punctuation such as
     * "Dr." is never treated as a sentence boundary.
     */
    static List<Chunk> limit(String text, int maxUtf16) {
        List<Chunk> out = new ArrayList<>();
        if (text == null || text.isEmpty()) {
            return out;
        }
        int maximum = Math.max(1, maxUtf16);
        int length = text.length();
        int start = 0;
        while (start < length) {
            int end = Math.min(length, start + maximum);
            if (end < length) {
                int cut = lastSpace(text, start + maximum / 2, end);
                if (cut > start) {
                    end = cut;
                }
                if (end < length && end > start
                        && Character.isHighSurrogate(text.charAt(end - 1))
                        && Character.isLowSurrogate(text.charAt(end))) {
                    end--;
                }
            }
            if (end <= start) {
                end = Math.min(length, start + 1);
            }
            addTrimmed(out, text, start, end);
            start = end;
            while (start < length && Character.isWhitespace(text.charAt(start))) {
                start++;
            }
        }
        return out;
    }

    /** UTF-8 byte length of the first {@code endUtf16} UTF-16 units. */
    static int utf8Length(CharSequence text, int endUtf16) {
        int end = Math.min(endUtf16, text.length());
        int bytes = 0;
        int index = 0;
        while (index < end) {
            int code = Character.codePointAt(text, index);
            bytes += utf8Length(code);
            index += Character.charCount(code);
        }
        return bytes;
    }

    private static int lastSpace(String text, int from, int to) {
        int end = Math.min(to, text.length());
        for (int index = end; index > from; index--) {
            if (Character.isWhitespace(text.charAt(index - 1))) {
                return index - 1;
            }
        }
        return -1;
    }

    private static void addTrimmed(List<Chunk> out, String text, int start, int end) {
        int first = Math.min(start, end);
        int last = Math.min(end, text.length());
        while (first < last && Character.isWhitespace(text.charAt(first))) {
            first++;
        }
        while (last > first && Character.isWhitespace(text.charAt(last - 1))) {
            last--;
        }
        if (first < last) {
            out.add(new Chunk(first, last, text.substring(first, last)));
        }
    }

    private static int utf8Length(int code) {
        if (code < 0x80) {
            return 1;
        }
        if (code < 0x800) {
            return 2;
        }
        if (code < 0x10000) {
            return 3;
        }
        return 4;
    }
}

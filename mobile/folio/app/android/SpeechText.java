package ch.robitzs.rats.reader;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * Text slicing shared by the listening service.
 *
 * The Rust seam already supplies canonical sentence text, so this class never
 * invents sentence boundaries. It maps UTF-16 engine offsets to the UTF-8 byte
 * locators used by the reader. It can start inside a canonical sentence and
 * splits at whitespace only to respect the engine's hard input limit.
 */
final class SpeechText {
    static final class Chunk {
        final int startByte;
        final int endByte;
        final String text;

        Chunk(int startByte, int endByte, String text) {
            this.startByte = startByte;
            this.endByte = endByte;
            this.text = text;
        }
    }

    private SpeechText() {
    }

    /**
     * Speak from the requested byte in the original sentence. A forced split
     * prefers whitespace in the back half of the engine's input window.
     */
    static List<Chunk> limit(String text, int fromByte, int maxUtf16) {
        if (text == null || text.isEmpty()) {
            return Collections.emptyList();
        }
        int maximum = Math.max(2, maxUtf16);
        int length = text.length();
        int start = 0;
        int bytes = 0;
        while (start < length && bytes < fromByte) {
            int code = text.codePointAt(start);
            start += Character.charCount(code);
            bytes += utf8Length(code);
        }
        if (start == length) {
            return Collections.emptyList();
        }
        List<Chunk> out = new ArrayList<>();
        while (start < length) {
            int end = start + Math.min(length - start, maximum);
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
            int first = start;
            int last = end;
            while (first < last && Character.isWhitespace(text.charAt(first))) first++;
            while (last > first && Character.isWhitespace(text.charAt(last - 1))) last--;
            int firstByte = bytes + utf8Length(text, start, first);
            int lastByte = firstByte + utf8Length(text, first, last);
            if (first < last) out.add(new Chunk(firstByte, lastByte, text.substring(first, last)));
            bytes = lastByte + utf8Length(text, last, end);
            start = end;
        }
        return out;
    }

    /** UTF-8 byte length of the first {@code endUtf16} UTF-16 units. */
    static int utf8Length(CharSequence text, int endUtf16) {
        return utf8Length(text, 0, endUtf16);
    }

    private static int utf8Length(CharSequence text, int start, int endUtf16) {
        int end = Math.min(endUtf16, text.length());
        int bytes = 0;
        int index = start;
        while (index < end) {
            int code = Character.codePointAt(text, index);
            index += Character.charCount(code);
            if (index > end) break;
            bytes += utf8Length(code);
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

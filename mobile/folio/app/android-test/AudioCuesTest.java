package ch.robitzs.rats.reader;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * Android-free regression checks for the audio anchor and text mapping.
 *
 * Run after javac has compiled app/android/*.java and this file together:
 *   java -cp <classes> ch.robitzs.rats.reader.AudioCuesTest
 */
public final class AudioCuesTest {
    private AudioCuesTest() {
    }

    public static void main(String[] args) {
        utf8Offsets();
        canonicalSentences();
        resumeInsideSentence();
        longChunks();
        lineAndWordLookups();
        sparseWordsFollowSentenceClock();
        completedPartKeepsItsLastCue();
        partLookup();
        continuationRule();
        switchCoverage();
        System.out.println("AudioCuesTest: ok");
    }

    private static void utf8Offsets() {
        String text = "a\u00e9\uD83D\uDE00z";
        check(SpeechText.utf8Length(text, 0) == 0, "empty prefix");
        check(SpeechText.utf8Length(text, 1) == 1, "ascii prefix");
        check(SpeechText.utf8Length(text, 2) == 3, "two-byte prefix");
        check(SpeechText.utf8Length(text, 3) == 3, "callback never points into a surrogate pair");
        check(SpeechText.utf8Length(text, 4) == 7, "surrogate pair prefix");
        check(SpeechText.utf8Length(text, 5) == 8, "full prefix");
    }

    private static void canonicalSentences() {
        String text = "Dr. Smith left. Then...";
        List<SpeechText.Chunk> chunks = SpeechText.limit(text, 0, 4000);
        check(chunks.size() == 1, "canonical sentence is not re-split");
        check(chunks.get(0).text.equals(text), "sentence text is unchanged");
        check(chunks.get(0).startByte == 0 && chunks.get(0).endByte == text.length(),
            "sentence offsets are unchanged");
    }

    private static void resumeInsideSentence() {
        String text = "Caf\u00e9 \uD83C\uDF0A water, where lamps shine.";
        // A page starts at "water" in the same canonical sentence. Neither
        // the spoken suffix nor its highlight may return to the first page.
        List<SpeechText.Chunk> chunks = SpeechText.limit(text, 11, 4000);
        check(chunks.size() == 1 && chunks.get(0).text.equals("water, where lamps shine."),
            "seek only speaks the visible suffix");
        SpeechText.Chunk first = chunks.get(0);
        check(first.startByte == 11 && first.endByte == text.getBytes(StandardCharsets.UTF_8).length,
            "suffix retains original byte positions");
        check(first.startByte + SpeechText.utf8Length(first.text, 5) == 16,
            "a word callback counts from the resumed byte");
        check(SpeechText.limit(text, 7, 4000).get(0).startByte == 11,
            "a partial Unicode character never reaches the engine");
    }

    private static void longChunks() {
        StringBuilder builder = new StringBuilder();
        for (int index = 0; index < 900; index++) {
            builder.append("caf\u00e9 ");
        }
        builder.append("end");
        String text = builder.toString();
        byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
        List<SpeechText.Chunk> chunks = SpeechText.limit(text, 0, 100);
        check(chunks.size() > 1, "long line is split");
        StringBuilder joined = new StringBuilder();
        for (SpeechText.Chunk chunk : chunks) {
            check(chunk.text.length() <= 100, "chunk bounded");
            check(!chunk.text.isEmpty(), "chunk not empty");
            check(new String(bytes, chunk.startByte, chunk.endByte - chunk.startByte, StandardCharsets.UTF_8)
                .equals(chunk.text), "chunk byte ranges match input");
            joined.append(chunk.text);
        }
        check(joined.toString().replace(" ", "")
            .equals(builder.toString().replace(" ", "")), "forced split keeps text");
    }

    private static void lineAndWordLookups() {
        List<AudioCues.Line> lines = new ArrayList<>();
        lines.add(line(0, 0, 10));
        lines.add(line(0, 10, 20));
        lines.add(line(1, 0, 5));
        check(AudioCues.findLine(lines, 0, 0) == 0, "line start");
        check(AudioCues.findLine(lines, 0, 5) == 0, "line contains");
        check(AudioCues.findLine(lines, 0, 10) == 1, "line end moves to next");
        check(AudioCues.findLine(lines, 0, 20) == 2, "past block moves on");
        check(AudioCues.findLine(lines, 1, 0) == 2, "second block");
        check(AudioCues.findLine(lines, 2, 0) == -1, "beyond prepared prefix");

        List<AudioCues.Word> words = new ArrayList<>();
        words.add(new AudioCues.Word(0, 0, 3, 0, 100));
        words.add(new AudioCues.Word(0, 4, 7, 150, 200));
        words.add(new AudioCues.Word(1, 3, 5, 250, 300));
        check(AudioCues.findWord(words, 0, 2) == 0, "word contains");
        check(AudioCues.findWord(words, 0, 3) == -1, "an exclusive end in a gap must not skip to the next word");
        check(AudioCues.findWord(words, 0, 4) == 1, "word start is inclusive");
        check(AudioCues.findWord(words, 0, 7) == -1, "a word in a later block must not refine the anchor");
        check(AudioCues.findWord(words, 1, 0) == -1, "an untimed sentence opening stays at the sentence start");
        check(AudioCues.findWord(words, 1, 3) == 2, "the timed word still resolves at its own byte");
    }

    private static void sparseWordsFollowSentenceClock() {
        List<AudioCues.Line> lines = new ArrayList<>();
        lines.add(new AudioCues.Line(0, 0, 10, 0.0f, null, 0, 200, 0));
        lines.add(new AudioCues.Line(0, 11, 20, 0.0f, null, 250, 500, 0));
        lines.add(new AudioCues.Line(0, 21, 30, 0.0f, null, 500, 800, 0));
        List<AudioCues.Word> words = new ArrayList<>();
        words.add(new AudioCues.Word(0, 0, 3, 40, 100));
        words.add(new AudioCues.Word(0, 4, 7, 150, 190));
        words.add(new AudioCues.Word(0, 22, 27, 610, 720));

        check(AudioCues.wordAt(words, lines.get(0), 0) == -1, "don't highlight a future word");
        check(AudioCues.wordAt(words, lines.get(0), 120) == 0, "gap within a sentence holds the word");
        check(AudioCues.wordAt(words, lines.get(0), 150) == 1, "word starts at its cue");
        check(AudioCues.lineAtTime(lines, 199) == 0 && AudioCues.lineAtTime(lines, 200) == 1,
            "sentence advances at the exclusive end even in a pause");
        int middle = AudioCues.lineAtTime(lines, 330);
        check(middle == 1 && AudioCues.wordAt(words, lines.get(middle), 330) == -1,
            "the sentence without words must not keep a word from the previous sentence");
        int last = AudioCues.lineAtTime(lines, 500);
        check(last == 2 && AudioCues.wordAt(words, lines.get(last), 500) == -1,
            "a later sentence uses its whole cue until its first timed word");
        check(AudioCues.wordAt(words, lines.get(last), 610) == 2, "word highlighting returns in the later sentence");
        check(AudioCues.lineAtTime(lines, 800) == -1, "the final cue has ended");
    }

    private static void completedPartKeepsItsLastCue() {
        AudioCues.Line last = new AudioCues.Line(0, 20, 40, 0.0f, null, 1000, 1900, 0);
        List<AudioCues.Line> lines = new ArrayList<>();
        lines.add(new AudioCues.Line(0, 0, 19, 0.0f, null, 0, 900, 0));
        lines.add(last);
        lines.add(new AudioCues.Line(1, 0, 20, 0.0f, null, 2000, 2800, 0));
        AudioCues.Line completed = AudioCues.lastLineInPart(lines, 1000, 2000);
        check(completed == last, "completion keeps the spoken sentence, not silence or the next part");
        check(AudioCues.lastLineInPart(lines, 1000, 1900) == last, "sentence can end exactly at completion");
        List<AudioCues.Word> words = Collections.singletonList(new AudioCues.Word(0, 37, 39, 1890, 1900));
        check(AudioCues.wordAt(words, completed, completed.t1 - 1) == 0,
            "the final word survives even when no tick landed inside it");
        check(AudioCues.lastLineInPart(lines, 2800, 3000) == null, "a silent part cannot move the cue");
    }

    private static void partLookup() {
        List<AudioCues.Part> parts = new ArrayList<>();
        parts.add(new AudioCues.Part("part-1.opus", 5000, 4000));
        parts.add(new AudioCues.Part("part-2.opus", 9000, 4000));
        check(AudioCues.partAt(parts, 0) == 0, "chapter start uses first part");
        check(AudioCues.partAt(parts, 5000) == 0, "nonzero part start");
        check(AudioCues.partAt(parts, 8999) == 0, "end of first part");
        check(AudioCues.partAt(parts, 9000) == 1, "second part start");
        check(AudioCues.partAt(parts, 99999) == 1, "after last part");
    }

    private static void continuationRule() {
        List<AudioCues.Line> lines = new ArrayList<>();
        lines.add(line(0, 0, 10));
        lines.add(line(2, 5, 40));
        int[] cue = AudioCues.continuation(false, 1, 5, lines);
        check(cue != null && cue[0] == 1 && cue[1] == 2 && cue[2] == 40,
            "unfinished part resumes at last line end");
        int[] next = AudioCues.continuation(true, 1, 3, lines);
        check(next != null && next[0] == 2 && next[1] == 0 && next[2] == 0,
            "complete chapter moves to next spine");
        check(AudioCues.continuation(true, 2, 3, lines) == null,
            "last chapter finishes the book");
        check(AudioCues.continuation(false, 1, 3, Collections.<AudioCues.Line>emptyList()) == null,
            "empty unfinished part must retry the same request");
    }

    private static void switchCoverage() {
        List<AudioCues.Line> candidate = new ArrayList<>();
        candidate.add(line(0, 0, 10));
        candidate.add(line(2, 5, 40));
        check(AudioCues.covers(candidate, 1, 1, 2, 20, true), "live cue inside candidate");
        check(AudioCues.covers(candidate, 1, 1, 2, 5, true), "paused at the first byte of a recorded sentence");
        check(!AudioCues.covers(candidate, 1, 1, 2, 0, true), "cannot skip later in the same block while paused");
        check(!AudioCues.covers(candidate, 1, 1, 1, 0, true), "cannot skip an omitted block while paused");
        check(!AudioCues.covers(candidate, 1, 1, 2, 40, true), "a paused cue does not extend past its last byte");
        check(AudioCues.covers(candidate, 1, 1, 2, 40, false), "exact continuation end");
        check(!AudioCues.covers(candidate, 1, 1, 2, 41, false), "candidate is behind");
        check(!AudioCues.covers(candidate, 1, 2, 2, 20, true), "wrong spine");
        check(!AudioCues.covers(Collections.<AudioCues.Line>emptyList(), 1, 1, 0, 0, true),
            "empty candidate");
    }

    private static AudioCues.Line line(int block, int start, int end) {
        return new AudioCues.Line(block, start, end, 0.0f, null, -1, -1, 0);
    }

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }
}

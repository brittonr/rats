package ch.robitzs.rats.reader;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.json.JSONArray;
import org.json.JSONObject;
import org.junit.BeforeClass;
import org.junit.Test;

/**
 * On-device narration decision sequences.
 *
 * Run as an Android instrumentation test with the reader's native library and
 * junit-4.13.2 on the test classpath. The same request fixtures are asserted by
 * the host tests in mobile/folio/app/src/narration/.
 */
public final class NarrationDecisionInstrumentedTest {
    @BeforeClass
    public static void loadNativeLibrary() {
        System.loadLibrary("folio_reader");
    }

    private static JSONObject decision(String raw) throws Exception {
        return new JSONObject(raw);
    }

    @Test
    public void focusLossPausesAndUserPauseBlocksGainResume() throws Exception {
        JSONObject loss = decision(AudioService.nativeFocusDecision(
            "{\"change\":\"transient-loss\",\"phase\":\"playing\",\"focus_held\":true}"));
        assertTrue(loss.getBoolean("pause"));
        assertFalse(loss.getBoolean("focus_held"));
        JSONObject gain = decision(AudioService.nativeFocusDecision(
            "{\"change\":\"gain\",\"phase\":\"paused\",\"user_paused\":true,"
                + "\"focus_lost\":true,\"resume_after_focus\":true}"));
        assertFalse(gain.getBoolean("resume"));
    }

    @Test
    public void noisyRoutePausesOnlyWhilePlaying() throws Exception {
        JSONObject playing = decision(AudioService.nativeRouteDecision(
            "{\"active\":true,\"phase\":\"playing\"}"));
        assertTrue(playing.getBoolean("pause"));
        assertTrue(playing.getBoolean("clear_resume_after_focus"));
        JSONObject loading = decision(AudioService.nativeRouteDecision(
            "{\"active\":true,\"phase\":\"loading\"}"));
        assertTrue(loading.getBoolean("pause"));
        JSONObject paused = decision(AudioService.nativeRouteDecision(
            "{\"active\":true,\"phase\":\"paused\"}"));
        assertFalse(paused.getBoolean("pause"));
    }

    @Test
    public void interruptedTransportReturnsTheOrderedCommands() throws Exception {
        JSONObject preserve = decision(AudioService.nativeSeekDecision(
            "{\"event\":\"transport-failed\",\"seek_origin\":true,"
                + "\"continuation\":false,\"seek_ms\":1234}"));
        assertEquals("preserve", preserve.getString("action"));
        assertEquals(1234L, preserve.getLong("failed_seek_ms"));
        JSONArray commands = preserve.getJSONArray("commands");
        String[] expected = {
            "pause-transport",
            "clear-focus-resume",
            "release-wake-lock",
            "abandon-focus",
            "emit-paused",
            "update-session",
            "update-notification",
        };
        assertEquals(expected.length, commands.length());
        for (int index = 0; index < expected.length; index++) {
            assertEquals(expected[index], commands.getString(index));
        }
        JSONObject resume = decision(AudioService.nativeSeekDecision(
            "{\"event\":\"resume\",\"continuation_interrupted\":false,"
                + "\"retry_available\":false}"));
        assertEquals("none", resume.getString("action"));
    }

    @Test
    public void preparedVoiceCandidateSchedulesItsFirstCommit() throws Exception {
        JSONObject stale = decision(AudioService.nativeVoiceDecision(
            "{\"event\":\"candidate\",\"phase\":\"playing\",\"token_matches\":false,"
                + "\"parsed\":true,\"has_cues\":true}"));
        assertEquals("drop", stale.getString("action"));
        JSONObject paused = decision(AudioService.nativeVoiceDecision(
            "{\"event\":\"candidate\",\"phase\":\"paused\",\"token_matches\":true,"
                + "\"parsed\":true,\"has_cues\":true,"
                + "\"live_spine\":1,\"live_block\":2,\"live_offset\":3}"));
        assertEquals("accept", paused.getString("action"));
        assertEquals("now-live", paused.getString("commit"));
        assertEquals(1, paused.getInt("anchor_spine"));
        assertEquals(2, paused.getInt("anchor_block"));
        assertEquals(3, paused.getInt("anchor_offset"));
        JSONObject system = decision(AudioService.nativeVoiceDecision(
            "{\"event\":\"candidate\",\"phase\":\"playing\",\"token_matches\":true,"
                + "\"parsed\":true,\"has_cues\":true,\"system_voice\":true,"
                + "\"tts_ready\":true,\"active_line\":true,\"chapter_spine\":4,"
                + "\"active_block\":5,\"active_end\":6}"));
        assertEquals("now-line", system.getString("commit"));
        assertEquals(4, system.getInt("anchor_spine"));
        assertEquals(5, system.getInt("anchor_block"));
        assertEquals(6, system.getInt("anchor_offset"));
    }

    @Test
    public void chapterEndSleepRequestsOnlyTheMissingReplacement() throws Exception {
        JSONObject wanted = decision(AudioService.nativeSleepDecision(
            "{\"event\":\"chapter-end\",\"phase\":\"paused\",\"active\":true,"
                + "\"timer\":\"chapter_end\",\"spine\":1,\"count\":4,\"complete\":true,"
                + "\"switch_wanted\":true,\"pending_switch_spine\":-1}"));
        assertTrue(wanted.getBoolean("accepted"));
        assertTrue(wanted.getBoolean("request_switch"));
        JSONObject matching = decision(AudioService.nativeSleepDecision(
            "{\"event\":\"chapter-end\",\"phase\":\"paused\",\"active\":true,"
                + "\"timer\":\"chapter_end\",\"spine\":1,\"count\":4,\"complete\":true,"
                + "\"switch_wanted\":true,\"pending_switch_spine\":2}"));
        assertFalse(matching.getBoolean("request_switch"));
    }

    @Test
    public void rolloverReturnsExplicitActions() throws Exception {
        JSONObject segment = decision(AudioService.nativeRolloverDecision(
            "{\"event\":\"segment-end\",\"complete\":true,\"spine\":1,\"count\":3,"
                + "\"has_lines\":true,\"last_block\":2,\"last_end\":3}"));
        assertEquals("continue", segment.getString("action"));
        assertEquals(2, segment.getInt("spine"));
        JSONObject switchCommit = decision(AudioService.nativeRolloverDecision(
            "{\"event\":\"segment-end\",\"complete\":false,\"spine\":1,\"count\":3,"
                + "\"has_lines\":true,\"last_block\":2,\"last_end\":3,"
                + "\"pending_switch\":true}"));
        assertTrue(switchCommit.getBoolean("commit_switch"));
        assertEquals(1, switchCommit.getInt("switch_spine"));
        assertEquals(2, switchCommit.getInt("switch_block"));
        assertEquals(3, switchCommit.getInt("switch_offset"));
        JSONObject part = decision(AudioService.nativeRolloverDecision(
            "{\"event\":\"part-end\",\"part_index\":1,\"part_count\":2}"));
        assertEquals("finish", part.getString("action"));
        JSONObject empty = decision(AudioService.nativeRolloverDecision(
            "{\"event\":\"segment-end\",\"complete\":false,\"spine\":1,\"count\":3,"
                + "\"has_lines\":false}"));
        assertEquals("empty", empty.getString("action"));
        JSONObject paused = decision(AudioService.nativeRolloverDecision(
            "{\"event\":\"continuation\",\"paused\":true}"));
        assertEquals("paused", paused.getString("action"));
    }

    @Test
    public void bufferingAndMediaButtonsExecuteReturnedCommands() throws Exception {
        JSONObject toggle = decision(AudioService.nativeMediaDecision(
            "{\"phase\":\"loading\"}"));
        assertTrue(toggle.getBoolean("handled"));
        assertTrue(toggle.getBoolean("pause"));
        JSONObject start = decision(AudioService.nativeBufferDecision(
            "{\"phase\":\"loading\",\"play_requested\":true,\"awaiting_seek\":false}"));
        assertTrue(start.getBoolean("start"));
    }
}

package ch.robitzs.rats.reader;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.ServiceInfo;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.media.AudioAttributes;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.MediaPlayer;
import android.media.PlaybackParams;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.net.Uri;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.os.SystemClock;
import android.speech.tts.TextToSpeech;
import android.speech.tts.UtteranceProgressListener;
import android.speech.tts.Voice;
import android.util.Log;
import android.view.KeyEvent;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.File;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Foreground playback for system TTS and prepared Opus audio packs.
 *
 * The reader owns the reading page; this service owns the audible sentence.
 * Chapter preparation is delegated to the Rust side through {@link
 * #nativeChapter}, while focus, MediaSession, notification, sleep timer,
 * checkpoints and the two playback engines stay in Java so playback keeps
 * running with the screen off and no Activity attached.
 */
public final class AudioService extends Service
        implements AudioManager.OnAudioFocusChangeListener {
    private static final String TAG = "folio-audio";
    private static final String CHANNEL_ID = "folio-listen";
    private static final int NOTIFICATION_ID = 7301;

    private static final String ACTION_COMMAND = "ch.robitzs.rats.reader.audio.COMMAND";
    private static final String ACTION_PLAY = "ch.robitzs.rats.reader.audio.PLAY";
    private static final String ACTION_PAUSE = "ch.robitzs.rats.reader.audio.PAUSE";
    private static final String ACTION_STOP = "ch.robitzs.rats.reader.audio.STOP";
    private static final String ACTION_PREVIOUS_CHAPTER = "ch.robitzs.rats.reader.audio.PREVIOUS_CHAPTER";
    private static final String ACTION_NEXT_CHAPTER = "ch.robitzs.rats.reader.audio.NEXT_CHAPTER";
    private static final String EXTRA_COMMAND = "command";

    private static final String SYSTEM_VOICE = "system";
    private static final long CHECKPOINT_INTERVAL_MS = 30_000L;
    private static final long WAKE_TIMEOUT_MS = 10 * 60_000L;
    private static final long WAKE_RENEW_MS = 5 * 60_000L;
    private static final long TICK_MS = 100L;
    private static final long RETRY_DELAY_MS = 3_000L;
    private static final int ARTWORK_EDGE = 384;
    private static final long MAX_COVER_BYTES = 16L * 1024 * 1024;
    // Negative seek times resolve by locator; only SEEK_BY_TEXT refines to a word.
    private static final long SEEK_BY_TEXT = -1L;
    private static final long SEEK_BY_SENTENCE = -2L;
    private static final long NO_FAILED_SEEK = Long.MIN_VALUE;

    private enum Phase {
        STOPPED("stopped"), LOADING("loading"), PLAYING("playing"), PAUSED("paused"), ERROR("error");

        final String wire;

        Phase(String wire) {
            this.wire = wire;
        }

        static Phase parse(String value) {
            for (Phase candidate : values()) {
                if (candidate.wire.equals(value)) {
                    return candidate;
                }
            }
            return LOADING;
        }
    }

    private enum SleepTimer {
        OFF("off", 0), MIN15("min15", 15), MIN30("min30", 30), CHAPTER_END("chapter_end", 0);

        final String wire;
        final int minutes;

        SleepTimer(String wire, int minutes) {
            this.wire = wire;
            this.minutes = minutes;
        }

        static SleepTimer parse(String value) {
            switch (value) {
                case "min15": return MIN15;
                case "min30": return MIN30;
                case "chapter_end": return CHAPTER_END;
                default: return OFF;
            }
        }
    }

    private static final class Anchor {
        final int spine;
        final int block;
        final int offset;

        Anchor(int spine, int block, int offset) {
            this.spine = spine;
            this.block = block;
            this.offset = offset;
        }
    }

    private static final class Chapter {
        final String title;
        final String mediaLabel;
        final String lang;
        final String revision;
        final String error;
        final boolean transportInterrupted;
        final int spine;
        final int chapterCount;
        final long bookWeight;
        final long durationMs;
        final boolean complete;
        final long afterMs;
        final List<AudioCues.Line> lines;
        final Anchor previousSentence;
        final Anchor seekTarget;
        final List<AudioCues.Word> words;
        final List<AudioCues.Part> parts;

        Chapter(String title, String chapterTitle, String lang, String revision, String error,
                boolean transportInterrupted, int spine,
                int chapterCount, long bookWeight, long durationMs, boolean complete, long afterMs,
                List<AudioCues.Line> lines, Anchor previousSentence, Anchor seekTarget, List<AudioCues.Word> words,
                List<AudioCues.Part> parts) {
            this.title = title;
            this.mediaLabel = chapterTitle.isEmpty()
                ? "Chapter " + (spine + 1) + " of " + chapterCount : chapterTitle;
            this.lang = lang;
            this.revision = revision;
            this.error = error;
            this.transportInterrupted = transportInterrupted;
            this.spine = spine;
            this.chapterCount = chapterCount;
            this.bookWeight = bookWeight;
            this.durationMs = durationMs;
            this.complete = complete;
            this.afterMs = afterMs;
            this.lines = lines;
            this.previousSentence = previousSentence;
            this.seekTarget = seekTarget;
            this.words = words;
            this.parts = parts;
        }

        AudioCues.Line lastLine() {
            return lines.isEmpty() ? null : lines.get(lines.size() - 1);
        }
    }

    private static final class SwitchCandidate {
        final Chapter chapter;
        final String voice;
        final String server;
        final long token;

        SwitchCandidate(Chapter chapter, String voice, String server, long token) {
            this.chapter = chapter;
            this.voice = voice;
            this.server = server;
            this.token = token;
        }
    }

    private static volatile AudioService instance;
    private static final Object PENDING_LOCK = new Object();
    private static boolean starting;
    private static final ArrayDeque<String> queuedCommands = new ArrayDeque<>();

    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable expireSleep = this::expireSleepTimer;
    private final BroadcastReceiver noisyOutput = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            if (AudioManager.ACTION_AUDIO_BECOMING_NOISY.equals(intent.getAction())) {
                handleRouteChange();
            }
        }
    };
    private ExecutorService worker;
    private ExecutorService seekWorker;
    private ExecutorService switchWorker;
    private final AtomicInteger chapterJobs = new AtomicInteger();
    private AudioManager audioManager;
    private PowerManager.WakeLock wakeLock;
    private Object focusRequest;
    private MediaSession session;
    private MediaMetadata publishedMetadata;
    private PendingIntent openNarration;
    private TextToSpeech tts;
    private MediaPlayer player;

    private String root = "";
    private String file = "";
    private String coverName = "";
    private Bitmap coverArt;
    private volatile int coverSerial;
    private String voice = SYSTEM_VOICE;
    private String server = "";
    private float speed = 1.0f;
    private float appliedSpeed = Float.NaN;
    private Phase phase = Phase.STOPPED;
    private Chapter chapter;

    private int sessionSerial;
    // Allocated on the main thread, including across service recreation.
    private static long nextChapterGeneration;
    private volatile long loadSerial;
    private volatile long switchSerial;
    private int utteranceSerial;
    private int delaySerial;
    private int tickerSerial;
    private int playerSerial;
    private int emptyRetries;
    private SleepTimer sleepTimer = SleepTimer.OFF;
    private int nextChapterAfterSleep = -1;

    private int requestSpine;
    private int requestBlock;
    private int requestOffset;
    private boolean requestSentenceStart;
    private long positionRequest;
    private boolean saveSeek;
    // Keep the last confirmed passage separate from the requested destination.
    private Anchor seekOrigin;
    private long failedSeekMs = NO_FAILED_SEEK;
    // The requested anchor is for the next part; activeLine still describes
    // the last spoken cue until that part is ready.
    private int continuationFromSpine = -1;
    private boolean continuationInterrupted;
    // Retained while a continuation or seek has no chapter of its own.
    private int chapterCount;
    private String checkpointRevision = "";

    private AudioCues.Line activeLine;
    private int activeCueStart;
    private int activeCueEnd;
    private int activeWordStart = -1;
    private int activeWordEnd = -1;
    private boolean audible;
    private long lastCheckpointAt;

    private boolean foregrounded;
    private boolean focusHeld;
    private boolean resumeAfterFocus;
    private boolean pausedByFocus;
    private long wakeTakenAt;

    private boolean ttsReady;
    private boolean ttsInitializing;
    private int ttsInitSerial;
    private List<SpeechText.Chunk> ttsChunks = Collections.emptyList();
    private int ttsLineIndex = -1;
    private int ttsChunkIndex = -1;
    private String currentUtterance;
    private boolean ttsSpeaking;

    private int playerPartIndex = -1;
    private long partSeekMs;
    private boolean playerPrepared;
    private boolean partStarted;
    private boolean awaitingSeek;
    private boolean playRequested;
    private int activeWordIndex = -1;

    private SwitchCandidate pendingSwitch;
    private boolean switchWanted;
    private boolean switchPreparing;
    private String switchTargetVoice = "";
    private String switchTargetServer = "";
    private float switchTargetSpeed;
    private int switchRetry;
    private String switchError = "";
    private String lastError = "";

    private int lastEventBlock = Integer.MIN_VALUE;
    private int lastEventStart = Integer.MIN_VALUE;
    private int lastEventEnd = Integer.MIN_VALUE;
    private int lastEventWordStart = Integer.MIN_VALUE;
    private int lastEventWordEnd = Integer.MIN_VALUE;
    private boolean haveEvent;
    private AudioCues.Line notifiedLine;
    // Main thread only. Tokens remain distinct across service recreation.
    private static long nextTimelineToken;
    private static boolean timelineVisible;
    private long timelineToken;
    private int timelineSpine = -1;
    private long timelineDurationMs;
    private long timelinePositionMs;

    static void setTimelineVisible(boolean visible) {
        timelineVisible = visible;
    }

    static {
        System.loadLibrary("folio_reader");
    }

    static Intent commandIntent(Context context, String json) {
        return new Intent(context, AudioService.class)
            .setAction(ACTION_COMMAND)
            .putExtra(EXTRA_COMMAND, json);
    }

    static String commandName(String json) {
        if (json == null || json.isEmpty()) {
            return "";
        }
        try {
            return new JSONObject(json).optString("cmd", "");
        } catch (JSONException error) {
            return "";
        }
    }

    /**
     * Dispatches to the live service, or queues behind a service start that is
     * already in flight. It never starts a service; MainActivity owns that
     * decision for the user's Play action.
     */
    static boolean dispatchIfRunning(String json) {
        AudioService service = instance;
        if (service != null) {
            service.postCommand(json);
            return true;
        }
        synchronized (PENDING_LOCK) {
            if (!starting) {
                return false;
            }
            if (queuedCommands.size() < 16) {
                queuedCommands.add(json);
            }
            return true;
        }
    }

    static void noteStarting() {
        synchronized (PENDING_LOCK) {
            starting = true;
            queuedCommands.clear();
        }
    }

    static void startFailed(String message) {
        synchronized (PENDING_LOCK) {
            starting = false;
            queuedCommands.clear();
        }
        reportError(message == null ? "cannot start playback service" : message);
    }

    static void reportError(String message) {
        reportError(message, 0);
    }

    static boolean hasActiveNarration() {
        AudioService service = instance;
        return service != null && (service.phase == Phase.LOADING
            || service.phase == Phase.PLAYING || service.phase == Phase.PAUSED);
    }

    private static void reportError(String message, long positionRequest) {
        try {
            JSONObject event = new JSONObject();
            event.put("state", "error");
            event.put("position_request", positionRequest);
            event.put("error", message == null ? "audio error" : message);
            nativeListeningEvent(event.toString());
        } catch (JSONException error) {
            Log.e(TAG, "cannot build audio error event", error);
        } catch (RuntimeException error) {
            Log.e(TAG, "cannot deliver audio error event", error);
        } catch (LinkageError error) {
            Log.e(TAG, "audio native library is not loaded", error);
        }
    }

    @Override
    public void onCreate() {
        super.onCreate();
        instance = this;
        synchronized (PENDING_LOCK) {
            starting = false;
        }
        root = getFilesDir().getAbsolutePath();
        worker = Executors.newSingleThreadExecutor(runnable -> {
            Thread thread = new Thread(runnable, "folio-audio-chapter");
            thread.setDaemon(true);
            return thread;
        });
        // Cached seeks and replacement downloads must not block chapter playback.
        seekWorker = latestChapterWorker("folio-audio-seek");
        switchWorker = latestChapterWorker("folio-audio-switch");
        audioManager = (AudioManager) getSystemService(AUDIO_SERVICE);
        PowerManager power = (PowerManager) getSystemService(POWER_SERVICE);
        if (power != null) {
            wakeLock = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "folio:listen");
            wakeLock.setReferenceCounted(false);
        }
        createChannel();
        session = new MediaSession(this, "FolioListen");
        Intent open = new Intent(this, MainActivity.class)
            .setAction(MainActivity.ACTION_OPEN_NARRATION)
            .setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        openNarration = PendingIntent.getActivity(this, 1, open, PendingIntent.FLAG_IMMUTABLE);
        session.setSessionActivity(openNarration);
        session.setFlags(MediaSession.FLAG_HANDLES_MEDIA_BUTTONS
            | MediaSession.FLAG_HANDLES_TRANSPORT_CONTROLS);
        session.setCallback(new SessionCallback(), main);
        session.setActive(false);
        updateMetadata();
        updateSessionState();
        // Playback continues even with no reader Activity attached.
        IntentFilter routeChanges = new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            registerReceiver(noisyOutput, routeChanges, Context.RECEIVER_NOT_EXPORTED);
        } else {
            registerReceiver(noisyOutput, routeChanges);
        }
    }

    private static ExecutorService latestChapterWorker(String name) {
        // Keep only the newest queued request; the native ticket retires the running one.
        return new ThreadPoolExecutor(1, 1, 0L, TimeUnit.MILLISECONDS,
            new ArrayBlockingQueue<>(1), runnable -> {
                Thread thread = new Thread(runnable, name);
                thread.setDaemon(true);
                return thread;
            }, new ThreadPoolExecutor.DiscardOldestPolicy());
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent == null) {
            stopSelf(startId);
            return START_NOT_STICKY;
        }
        synchronized (PENDING_LOCK) {
            starting = false;
        }
        // A service launched with startForegroundService must call
        // startForeground before anything that could take time, including
        // parsing the command or requesting audio focus.
        if (!foregrounded) {
            enterForeground("Preparing");
        }
        if (phase == Phase.ERROR) {
            return START_NOT_STICKY;
        }
        String action = intent.getAction();
        if (ACTION_PLAY.equals(action)) {
            resumeInternal(true);
            if (phase == Phase.STOPPED && chapter == null && file.isEmpty()) {
                cleanupAndStop();
            }
        } else if (ACTION_PAUSE.equals(action)) {
            pauseInternal(false, true);
            if (phase == Phase.STOPPED) {
                cleanupAndStop();
            }
        } else if (ACTION_STOP.equals(action)) {
            stopInternal();
        } else if (ACTION_PREVIOUS_CHAPTER.equals(action) || ACTION_NEXT_CHAPTER.equals(action)) {
            if (phase == Phase.STOPPED) {
                cleanupAndStop();
            } else {
                skipChapter(ACTION_NEXT_CHAPTER.equals(action) ? 1 : -1);
            }
        } else {
            String json = intent.getStringExtra(EXTRA_COMMAND);
            if (json != null && !json.isEmpty()) {
                dispatchCommand(json);
                drainQueued();
            }
        }
        return START_NOT_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    @Override
    public void onTaskRemoved(Intent rootIntent) {
        // Swiping the reader away does not stop narration, but it is a good
        // moment to persist the audible cue before Android may reclaim memory.
        checkpoint(true);
    }

    @Override
    public void onDestroy() {
        unregisterReceiver(noisyOutput);
        main.removeCallbacksAndMessages(null);
        phase = Phase.STOPPED;
        retireLoad();
        retireSwitch();
        utteranceSerial++;
        sessionSerial++;
        pendingSwitch = null;
        stopAudio(true);
        releaseWakeLock();
        abandonFocus();
        if (session != null) {
            session.setActive(false);
            session.release();
            session = null;
        }
        if (worker != null) {
            worker.shutdownNow();
        }
        if (seekWorker != null) {
            seekWorker.shutdownNow();
        }
        if (switchWorker != null) {
            switchWorker.shutdownNow();
        }
        synchronized (PENDING_LOCK) {
            starting = false;
            queuedCommands.clear();
        }
        instance = null;
        super.onDestroy();
    }

    private void postCommand(String json) {
        main.post(() -> dispatchCommand(json));
    }

    private void drainQueued() {
        ArrayList<String> pending = new ArrayList<>();
        synchronized (PENDING_LOCK) {
            while (!queuedCommands.isEmpty()) {
                pending.add(queuedCommands.removeFirst());
            }
        }
        for (String command : pending) {
            dispatchCommand(command);
        }
    }

    private void dispatchCommand(String json) {
        JSONObject command;
        try {
            command = new JSONObject(json);
        } catch (JSONException error) {
            emitError("invalid audio command");
            return;
        }
        String name = command.optString("cmd", "");
        if ("play".equals(name)) {
            commandPlay(command);
        } else if ("switch".equals(name)) {
            commandSwitch(command);
        } else if ("seek".equals(name)) {
            commandSeek(command);
        } else if ("seek_chapter_time".equals(name)) {
            // The chapter or voice may have changed since the reader drew the track.
            commandSeekChapterTime(command.optLong("position_ms", 0),
                command.optLong("token", -1) == timelineToken);
        } else if ("retry_seek".equals(name)) {
            commandRetrySeek(command);
        } else if ("skip_chapter".equals(name)) {
            skipChapter(command.optBoolean("forward") ? 1 : -1);
        } else if ("restart_sentence".equals(name)) {
            restartSentence();
        } else if ("next_sentence".equals(name)) {
            nextSentence();
        } else if ("previous_sentence".equals(name)) {
            previousSentence();
        } else if ("pause".equals(name)) {
            pauseInternal(false, true);
        } else if ("read_here".equals(name)) {
            if (file.equals(command.optString("file"))) {
                readHere();
            }
        } else if ("resume".equals(name)) {
            resumeInternal(true);
        } else if ("stop".equals(name)) {
            stopInternal();
        } else if ("sleep".equals(name)) {
            setSleepTimer(SleepTimer.parse(command.optString("timer")));
        } else if ("speed".equals(name)) {
            commandSpeed(command);
        } else {
            emitError("unknown audio command: " + name);
        }
    }

    private void commandPlay(JSONObject command) {
        String nextFile = text(command, "file", file);
        if (nextFile.isEmpty()) {
            fail("playback needs an EPUB file");
            return;
        }
        String nextVoice = normalizeVoice(text(command, "voice", voice));
        String nextServer = text(command, "server", server);
        int spine = Math.max(0, command.optInt("spine", requestSpine));
        int block = Math.max(0, command.optInt("block", requestBlock));
        int offset = Math.max(0, command.optInt("offset", requestOffset));
        speed = requestedSpeed(command, speed);
        beginPlayback(nextFile, text(command, "cover", ""), nextVoice, nextServer, spine, block, offset,
            command.optLong("position_request", 0));
    }

    private void commandSwitch(JSONObject command) {
        String nextFile = text(command, "file", file);
        if (nextFile.isEmpty()) {
            fail("playback needs an EPUB file");
            return;
        }
        String nextVoice = normalizeVoice(text(command, "voice", voice));
        String nextServer = text(command, "server", server);
        JSONObject decision = requestSwitchDecision(nextFile, nextVoice, nextServer, command);
        if (decision == null) {
            return;
        }
        String action = decision.optString("action", "");
        float nextSpeed = decision.optInt("speed", Math.round(speed * 100)) / 100f;
        if ("begin".equals(action)) {
            int spine = Math.max(0, command.optInt("spine", requestSpine));
            int block = Math.max(0, command.optInt("block", requestBlock));
            int offset = Math.max(0, command.optInt("offset", requestOffset));
            speed = nextSpeed;
            beginPlayback(nextFile, text(command, "cover", ""), nextVoice, nextServer, spine, block, offset, 0);
            return;
        }
        if ("reselect".equals(action)) {
            if (switchWanted) {
                endSwitch();
            }
            switchError = "";
            setSpeed(nextSpeed);
            if (decision.optBoolean("changed", false)) {
                emitState(phase.wire, null);
            }
            return;
        }
        if ("switch".equals(action)) {
            startSwitch(nextVoice, nextServer, nextSpeed);
        }
    }

    private void beginPlayback(String nextFile, String nextCover, String nextVoice, String nextServer,
                               int spine, int block, int offset, long nextRequest) {
        if (!foregrounded) {
            enterForeground("Preparing");
            if (phase == Phase.ERROR) {
                return;
            }
        }
        checkpoint(true);
        sessionSerial++;
        long serial = retireLoad();
        endSwitch();
        utteranceSerial++;
        delaySerial++;
        stopTicker();
        switchError = "";
        emptyRetries = 0;
        stopAudio(!SYSTEM_VOICE.equals(nextVoice));
        resetChapter();
        clearTimeline();
        if (!nextFile.equals(file)) {
            clearSleepTimer();
        }
        file = nextFile;
        coverName = nextCover;
        coverArt = null;
        int artworkSerial = ++coverSerial;
        voice = nextVoice;
        server = nextServer;
        requestSpine = spine;
        requestBlock = block;
        requestOffset = offset;
        requestSentenceStart = false;
        positionRequest = nextRequest;
        saveSeek = false;
        checkpointRevision = "";
        lastError = "";
        phase = Phase.LOADING;
        playRequested = true;
        haveEvent = false;
        notifiedLine = null;
        if (session != null) {
            session.setActive(true);
        }
        if (!requestFocus()) {
            fail("audio focus is unavailable");
            return;
        }
        acquireWakeLock();
        if (SYSTEM_VOICE.equals(voice)) {
            ensureTts();
        }
        updateMetadata();
        emitState("loading", null);
        updateSessionState();
        updateNotification();
        loadChapter(serial, spine, block, offset);
        loadCover(artworkSerial, nextCover);
    }

    private void commandSeek(JSONObject command) {
        long request = command.optLong("position_request", 0);
        int spine = Math.max(0, command.optInt("spine"));
        int block = Math.max(0, command.optInt("block"));
        int offset = Math.max(0, command.optInt("offset"));
        seekTo(spine, block, offset, request, SEEK_BY_TEXT,
            !file.isEmpty() && file.equals(command.optString("file")));
    }

    private void commandRetrySeek(JSONObject command) {
        JSONObject decision = requestRetrySeekDecision(command.optLong("token", -1));
        if (decision != null && decision.optBoolean("accepted", false)) {
            retryFailedSeek();
        }
    }

    private int adjacentChapter(int direction) {
        JSONObject decision = requestSkipDecision(direction);
        return decision != null && decision.optBoolean("accepted", false)
            ? decision.optInt("spine", -1) : -1;
    }

    private void skipChapter(int direction) {
        int spine = adjacentChapter(direction);
        if (spine >= 0) {
            seekToSentence(spine, 0, 0);
        }
    }

    private boolean canRestartSentence() {
        JSONObject decision = requestRestartSeekDecision();
        return decision != null && decision.optBoolean("accepted", false);
    }

    private void restartSentence() {
        JSONObject decision = requestRestartSeekDecision();
        if (decision != null && decision.optBoolean("accepted", false)) {
            // Use the whole sentence, not the highlighted word or resumed TTS chunk.
            seekToSentence(decision.optInt("spine"), decision.optInt("block"),
                decision.optInt("offset"));
        }
    }

    private boolean canAdvanceSentence() {
        JSONObject decision = requestAdvanceDecision();
        return decision != null && decision.optBoolean("accepted", false);
    }

    private void nextSentence() {
        JSONObject decision = requestAdvanceDecision();
        if (decision == null || !decision.optBoolean("accepted", false)) {
            return;
        }
        // The end is exclusive. The seek can reuse a loaded sentence or
        // prepare the next Opus part if this is the last cue in the part.
        seekToSentence(decision.optInt("spine"), decision.optInt("block"),
            decision.optInt("offset"));
    }

    private boolean canGoBackSentence() {
        JSONObject decision = requestPreviousSeekDecision();
        return decision != null && decision.optBoolean("accepted", false);
    }

    private void previousSentence() {
        JSONObject decision = requestPreviousSeekDecision();
        if (decision != null && decision.optBoolean("accepted", false)) {
            seekToSentence(decision.optInt("spine"), decision.optInt("block"),
                decision.optInt("offset"));
        }
    }

    private void seekToSentence(int spine, int block, int offset) {
        seekTo(spine, block, offset, positionRequest, SEEK_BY_SENTENCE);
    }

    private void seekTo(int spine, int block, int offset, long request) {
        seekTo(spine, block, offset, request, SEEK_BY_TEXT, true);
    }

    private void seekTo(int spine, int block, int offset, long request, long seekMs) {
        seekTo(spine, block, offset, request, seekMs, true);
    }

    private void seekTo(int spine, int block, int offset, long request, long seekMs,
                        boolean fileMatches) {
        JSONObject decision = requestSeekDecision(
            spine, block, offset, seekMs, fileMatches);
        if (decision == null || !decision.optBoolean("accepted", false)) {
            reportError(decision == null
                ? "cannot ask the narration model about the seek"
                : decision.optString("error", "Narration is no longer active for this book"),
                request);
            return;
        }
        Chapter ready = decision.optBoolean("reuse", false) ? chapter : null;
        Anchor origin = ready == null ? confirmedAnchor() : null;
        // Retire all callbacks for the old position before reporting the new
        // one. Keep the voice, speed, focus and sleep timer of this session.
        long serial = retireLoad();
        retireSwitch();
        pendingSwitch = null;
        switchRetry = 0;
        emptyRetries = 0;
        if (decision.optBoolean("keep_timeline", false)) {
            // Keep the confirmed clock until the new cue is ready. An unknown
            // position makes Android animate the thumb back toward zero.
            timelinePositionMs = Math.min(chapterPositionMs(), timelineDurationMs);
            // A seek supersedes any drag started before it.
            timelineToken = ++nextTimelineToken;
        } else {
            clearTimeline();
        }
        stopAudio(false);
        resetChapter();
        seekOrigin = origin;
        requestSpine = spine;
        requestBlock = block;
        requestOffset = offset;
        requestSentenceStart = decision.optBoolean("request_sentence_start", false);
        positionRequest = request;
        saveSeek = true;
        haveEvent = false;
        lastError = "";
        playRequested = decision.optBoolean("play_requested", true);
        phase = Phase.parse(decision.optString("phase", "loading"));
        emitState(phase.wire, null);
        updateSessionState();
        updateNotification();
        if (ready != null) {
            useChapter(ready, serial, block, offset);
        } else {
            boolean cacheFirst = !isSystem() && !server.isEmpty() && chapterJobs.get() > 0;
            loadChapter(serial, spine, block, offset, seekMs, cacheFirst);
        }
    }

    private void startSwitch(String nextVoice, String nextServer, float nextSpeed) {
        switchTargetVoice = nextVoice;
        switchTargetServer = nextServer;
        switchTargetSpeed = nextSpeed;
        switchWanted = true;
        switchRetry = 0;
        switchError = "";
        requestSwitch();
        emitState(phase.wire, null);
    }

    private void requestSwitch() {
        requestSwitch(nextChapterAfterSleep >= 0
            ? new Anchor(nextChapterAfterSleep, 0, 0) : liveAnchor());
    }

    private void requestSwitch(Anchor anchor) {
        pendingSwitch = null;
        final long token = retireSwitch();
        // A seek or rollover that hasn't settled owns the destination.
        // useChapter will start the switch at the new cue, not the old one.
        JSONObject decision = requestSwitchPrepare();
        if (decision == null || !decision.optBoolean("start", false)) {
            return;
        }
        final String targetVoice = switchTargetVoice;
        final String targetServer = switchTargetServer;
        final String targetFile = file;
        switchPreparing = true;
        switchWorker.execute(() -> {
            if (token != switchSerial) {
                return;
            }
            String raw = null;
            String error = null;
            try {
                raw = nativeChapter(root, requestJson(
                    targetFile, targetVoice, targetServer,
                    anchor.spine, anchor.block, anchor.offset, SEEK_BY_TEXT), false, true, token);
            } catch (JSONException failure) {
                error = "cannot build chapter request";
            } catch (RuntimeException failure) {
                error = message(failure);
            } catch (LinkageError failure) {
                error = "native chapter bridge is unavailable";
            }
            final String result = raw;
            final String failure = error;
            main.post(() -> onSwitchChapter(token, anchor, targetVoice, targetServer,
                result, failure));
        });
        if (SYSTEM_VOICE.equals(targetVoice)) {
            ensureTts();
        }
    }

    private void onSwitchChapter(long token, Anchor anchor, String targetVoice,
                                 String targetServer, String raw, String failure) {
        switchPreparing = false;
        Chapter candidate = null;
        boolean parsed = false;
        if (failure == null && raw != null) {
            try {
                candidate = parseChapter(raw, anchor.spine);
                parsed = true;
            } catch (JSONException error) {
                parsed = false;
            }
        }
        JSONObject decision = requestCandidateDecision(token, targetVoice, failure, parsed, candidate);
        String action = decision == null ? "" : decision.optString("action", "");
        if ("drop".equals(action)) {
            return;
        }
        if ("fail".equals(action)) {
            emitSwitchFailure(decision.optString("message", "the new voice is unavailable"));
            return;
        }
        if (!"accept".equals(action) || candidate == null) {
            emitSwitchFailure("the narration model did not accept the new voice");
            return;
        }
        SwitchCandidate ready = new SwitchCandidate(candidate, targetVoice, targetServer, token);
        pendingSwitch = ready;
        String commit = decision.optString("commit", "");
        if ("now-live".equals(commit)) {
            attemptCommitSwitch(ready, liveAnchor());
        } else if ("now-line".equals(commit)) {
            attemptCommitSwitch(ready, new Anchor(decision.optInt("anchor_spine"),
                decision.optInt("anchor_block"), decision.optInt("anchor_offset")));
        } else if ("defer-tts".equals(commit)) {
            // Keep the old generation audible; onDone commits when TTS is ready.
            maybeCommitTtsSwitch();
        } else if (!"wait".equals(commit)) {
            emitSwitchFailure("the narration model did not schedule the new voice");
        }
    }

    private boolean attemptCommitSwitch(SwitchCandidate candidate, Anchor at) {
        JSONObject decision = requestSwitchCommit(candidate, at);
        String action = decision == null ? "hold" : decision.optString("action", "hold");
        if ("drop".equals(action)) {
            pendingSwitch = null;
            return false;
        }
        if ("hold".equals(action)) {
            return false;
        }
        if ("retry".equals(action)) {
            pendingSwitch = null;
            switchRetry++;
            requestSwitch(switchRetryAnchor());
            return false;
        }
        if ("fail".equals(action)) {
            pendingSwitch = null;
            emitSwitchFailure("the new voice has no audio at the current passage");
            return false;
        }
        if ("defer".equals(action)) {
            pendingSwitch = candidate;
            return false;
        }
        boolean wasPaused = phase == Phase.PAUSED;
        checkpoint(true);
        endSwitch();
        stopAudio(!SYSTEM_VOICE.equals(candidate.voice));
        sessionSerial++;
        retireLoad();
        utteranceSerial++;
        voice = candidate.voice;
        server = candidate.server;
        speed = switchTargetSpeed;
        chapter = candidate.chapter;
        chapterCount = chapter.chapterCount;
        clearTimeline();
        prepareTimeline(chapter);
        requestSpine = at.spine;
        requestBlock = at.block;
        requestOffset = at.offset;
        requestSentenceStart = false;
        checkpointRevision = chapter.revision;
        activeLine = null;
        activeWordIndex = -1;
        activeWordStart = -1;
        activeWordEnd = -1;
        activeCueStart = 0;
        activeCueEnd = 0;
        audible = false;
        ttsChunks = Collections.emptyList();
        ttsLineIndex = -1;
        ttsChunkIndex = -1;
        updateMetadata();
        if (wasPaused) {
            phase = Phase.PAUSED;
            pauseAtTarget(at.block, at.offset);
            return true;
        }
        phase = Phase.LOADING;
        if (SYSTEM_VOICE.equals(voice)) {
            ensureTts();
            if (ttsReady) {
                startSystemAt(at.block, at.offset);
            }
        } else {
            startPackAt(at.block, at.offset);
        }
        updateSessionState();
        updateNotification();
        return true;
    }

    private boolean covers(Chapter candidate, Anchor anchor) {
        if (candidate == null) {
            return false;
        }
        return AudioCues.covers(candidate.lines, candidate.spine, anchor.spine,
            anchor.block, anchor.offset, phase == Phase.PAUSED && activeLine != null);
    }

    private void maybeCommitTtsSwitch() {
        if (pendingSwitch == null || !ttsReady) {
            return;
        }
        if (phase == Phase.PAUSED || phase == Phase.LOADING) {
            attemptCommitSwitch(pendingSwitch, liveAnchor());
        }
    }

    private Anchor switchRetryAnchor() {
        Anchor next = nextSpeechAnchor();
        Anchor live = liveAnchor();
        JSONObject decision = requestSwitchRetryAnchor(next, live);
        if (decision == null) {
            return live;
        }
        return new Anchor(decision.optInt("spine", live.spine),
            decision.optInt("block", live.block), decision.optInt("offset", live.offset));
    }

    private long retireLoad() {
        seekOrigin = null;
        failedSeekMs = NO_FAILED_SEEK;
        continuationFromSpine = -1;
        continuationInterrupted = false;
        loadSerial = ++nextChapterGeneration;
        nativeRetireChapter(false, loadSerial);
        return loadSerial;
    }

    private long retireSwitch() {
        switchPreparing = false;
        switchSerial = ++nextChapterGeneration;
        nativeRetireChapter(true, switchSerial);
        return switchSerial;
    }

    private void endSwitch() {
        retireSwitch();
        pendingSwitch = null;
        switchWanted = false;
        switchRetry = 0;
    }

    private void loadChapter(long serial, int spine, int block, int offset) {
        loadChapter(serial, spine, block, offset, SEEK_BY_TEXT, false);
    }

    private void loadChapter(long serial, int spine, int block, int offset, long seekMs, boolean cacheFirst) {
        final String requestFile = file;
        final String requestVoice = voice;
        final String requestServer = server;
        Runnable load = () -> {
            if (serial != loadSerial) {
                return;
            }
            try {
                String request = requestJson(requestFile, requestVoice, requestServer, spine, block, offset, seekMs);
                prepareChapter(serial, spine, block, offset, seekMs, request, cacheFirst);
            } catch (JSONException error) {
                main.post(() -> onChapter(serial, spine, block, offset, seekMs, null, "cannot build chapter request"));
            }
        };
        if (cacheFirst) {
            seekWorker.execute(load);
        } else {
            submit(load);
        }
    }

    private void prepareChapter(long serial, int spine, int block, int offset, long seekMs,
                                String request, boolean cacheOnly) {
        if (serial != loadSerial) {
            return;
        }
        String raw = null;
        String failure = null;
        try {
            raw = nativeChapter(root, request, cacheOnly, false, serial);
        } catch (RuntimeException error) {
            failure = message(error);
        } catch (LinkageError error) {
            failure = "native chapter bridge is unavailable";
        }
        if (serial != loadSerial) {
            return;
        }
        if (cacheOnly && raw == null && failure == null) {
            // Check again on the chapter worker: warming or the retired load
            // may have filled the cache by the time this request runs.
            submit(() -> prepareChapter(serial, spine, block, offset, seekMs, request, false));
        } else {
            final String result = raw;
            final String error = failure;
            main.post(() -> onChapter(serial, spine, block, offset, seekMs, result, error));
        }
    }

    private void submit(Runnable task) {
        if (worker == null) {
            return;
        }
        chapterJobs.incrementAndGet();
        try {
            worker.execute(() -> {
                try {
                    task.run();
                } finally {
                    chapterJobs.decrementAndGet();
                }
            });
        } catch (RejectedExecutionException error) {
            chapterJobs.decrementAndGet();
            Log.w(TAG, "chapter worker is shutting down", error);
        }
    }

    private void onChapter(long serial, int spine, int block, int offset, long seekMs,
                           String raw, String failure) {
        if (serial != loadSerial || phase == Phase.STOPPED || phase == Phase.ERROR) {
            return;
        }
        if (failure != null) {
            fail(failure);
            return;
        }
        Chapter loaded;
        try {
            loaded = parseChapter(raw, spine);
        } catch (JSONException error) {
            fail("cannot read the prepared chapter");
            return;
        }
        if (loaded.transportInterrupted) {
            JSONObject decision = requestTransportSeekDecision(seekMs);
            String action = decision == null ? "" : decision.optString("action", "");
            if ("preserve".equals(action)) {
                // Preserve the confirmed clock, not the unconfirmed target. Do not
                // checkpoint or hold audio focus while waiting for a user action.
                failedSeekMs = decision.optLong("failed_seek_ms");
                continuationInterrupted = decision.optBoolean("continuation_interrupted");
                if (!executeTransportCommands(decision.optJSONArray("commands"))) {
                    fail("the narration model returned an unknown transport command");
                }
                return;
            }
            if (!"continue".equals(action)) {
                fail("the narration model did not resolve the interrupted transport");
                return;
            }
        }
        Anchor seek = loaded.seekTarget;
        useChapter(loaded, serial, seek == null ? block : seek.block, seek == null ? offset : seek.offset);
    }

    private boolean executeTransportCommands(JSONArray commands) {
        if (commands == null) {
            return false;
        }
        for (int index = 0; index < commands.length(); index++) {
            String command = commands.optString(index);
            if ("pause-transport".equals(command)) {
                phase = Phase.PAUSED;
                playRequested = false;
            } else if ("clear-focus-resume".equals(command)) {
                resumeAfterFocus = false;
                pausedByFocus = false;
            } else if ("release-wake-lock".equals(command)) {
                releaseWakeLock();
            } else if ("abandon-focus".equals(command)) {
                abandonFocus();
            } else if ("emit-paused".equals(command)) {
                emitState("paused", null);
            } else if ("update-session".equals(command)) {
                updateSessionState();
            } else if ("update-notification".equals(command)) {
                updateNotification();
            } else {
                return false;
            }
        }
        return true;
    }

    private void retryFailedSeek() {
        seekTo(requestSpine, requestBlock, requestOffset, positionRequest, failedSeekMs);
    }

    private void useChapter(Chapter loaded, long serial, int block, int offset) {
        seekOrigin = null;
        continuationFromSpine = -1;
        chapter = loaded;
        chapterCount = loaded.chapterCount;
        prepareTimeline(loaded);
        requestSpine = loaded.spine;
        requestBlock = block;
        requestOffset = offset;
        checkpointRevision = loaded.revision;
        activeLine = null;
        activeWordIndex = -1;
        activeWordStart = -1;
        activeWordEnd = -1;
        activeCueStart = 0;
        activeCueEnd = 0;
        audible = false;
        updateMetadata();
        if (!loaded.error.isEmpty() && !hasCues(loaded)) {
            fail(loaded.error);
            return;
        }
        if (!hasCues(loaded)) {
            handleEmpty(loaded, serial, block, offset);
            return;
        }
        if (isSystem() && !hasSystemText(loaded)) {
            handleEmpty(loaded, serial, block, offset);
            return;
        }
        emptyRetries = 0;
        if (switchWanted && !switchPreparing && (!switchTargetVoice.equals(voice)
                || !switchTargetServer.equals(server))) {
            requestSwitch();
        }
        // A load can complete after Pause, even if Play requested it earlier.
        if (phase == Phase.PAUSED) {
            pauseAtTarget(block, offset);
            return;
        }
        if (isSystem()) {
            if (!ttsReady) {
                ensureTts();
                return;
            }
            startSystemAt(block, offset);
        } else {
            startPackAt(block, offset);
        }
    }

    private void handleEmpty(Chapter loaded, long serial, int block, int offset) {
        JSONObject decision = requestEmptyDecision(loaded);
        String action = decision == null ? "" : decision.optString("action", "");
        if ("error".equals(action)) {
            fail(loaded.error);
            return;
        }
        if ("pause".equals(action)) {
            pauseAtTarget(block, offset);
            return;
        }
        if ("continue".equals(action)) {
            int next = decision.optInt("spine");
            int nextBlock = decision.optInt("block");
            int nextOffset = decision.optInt("offset");
            long delay = loaded.afterMs;
            postAfter(delay, () -> requestContinuation(
                next, nextBlock, nextOffset, loaded, serial));
            return;
        }
        if ("finish".equals(action)) {
            finishBook(loaded);
            return;
        }
        if ("fail".equals(action)) {
            fail("the prepared audio is not available yet");
            return;
        }
        if (!"retry".equals(action)) {
            fail("the narration model did not resolve the empty chapter");
            return;
        }
        emptyRetries++;
        phase = Phase.LOADING;
        acquireWakeLock();
        emitState("loading", null);
        updateSessionState();
        updateNotification();
        postAfter(RETRY_DELAY_MS, () -> {
            if (chapter != loaded || loadSerial != serial || phase != Phase.LOADING) {
                return;
            }
            long next = retireLoad();
            loadChapter(next, loaded.spine, block, offset);
        });
    }

    private void startSystemAt(int block, int offset) {
        Chapter loaded = chapter;
        if (loaded == null) {
            return;
        }
        if (prepareSystemAt(block, offset)) {
            speakCurrent();
        } else {
            finishSegment(loaded);
        }
    }

    private boolean prepareSystemAt(int block, int offset) {
        Chapter loaded = chapter;
        int first = AudioCues.findLine(loaded.lines, block, offset);
        if (first < 0) {
            return false;
        }
        for (int lineIndex = first; lineIndex < loaded.lines.size(); lineIndex++) {
            AudioCues.Line line = loaded.lines.get(lineIndex);
            int fromByte = line.block == block ? Math.max(0, offset - line.start) : 0;
            List<SpeechText.Chunk> chunks = speechLimit(line, fromByte);
            if (chunks.isEmpty()) {
                continue;
            }
            ttsLineIndex = lineIndex;
            ttsChunks = chunks;
            ttsChunkIndex = 0;
            return true;
        }
        return false;
    }

    private static List<SpeechText.Chunk> speechLimit(AudioCues.Line line, int fromByte) {
        return SpeechText.limit(line.text, fromByte, TextToSpeech.getMaxSpeechInputLength());
    }

    private void setSystemCue(AudioCues.Line line, SpeechText.Chunk chunk) {
        activeLine = line;
        activeCueStart = line.start + chunk.startByte;
        activeCueEnd = line.start + chunk.endByte;
        activeWordStart = -1;
        activeWordEnd = -1;
        activeWordIndex = -1;
    }

    private void speakCurrent() {
        Chapter loaded = chapter;
        if (loaded == null || tts == null || !ttsReady) {
            return;
        }
        if (ttsLineIndex < 0 || ttsLineIndex >= loaded.lines.size()) {
            phase = Phase.PLAYING;
            finishSegment(loaded);
            return;
        }
        AudioCues.Line line = loaded.lines.get(ttsLineIndex);
        if (ttsChunks == null || ttsChunks.isEmpty()
                || ttsChunkIndex < 0 || ttsChunkIndex >= ttsChunks.size()) {
            advanceTts();
            return;
        }
        SpeechText.Chunk chunk = ttsChunks.get(ttsChunkIndex);
        setSystemCue(line, chunk);
        ttsSpeaking = true;
        phase = Phase.PLAYING;
        playRequested = true;
        final String utterance = "tts:" + sessionSerial + ":" + ttsLineIndex + ":"
            + ttsChunkIndex + ":" + (++utteranceSerial);
        currentUtterance = utterance;
        int result;
        try {
            tts.setSpeechRate(speed);
            result = tts.speak(chunk.text, TextToSpeech.QUEUE_FLUSH, null, utterance);
        } catch (RuntimeException error) {
            currentUtterance = null;
            ttsSpeaking = false;
            fail("the text-to-speech engine failed: " + message(error));
            return;
        }
        if (result != TextToSpeech.SUCCESS) {
            currentUtterance = null;
            ttsSpeaking = false;
            fail("the text-to-speech engine did not accept the sentence");
            return;
        }
        audible = true;
        acquireWakeLock();
        updateSessionState();
        updateNotification();
        emitProgress(true);
    }

    private void onTtsStart(String utterance) {
        if (!utterance.equals(currentUtterance)) {
            return;
        }
        checkpoint(false);
    }

    private void onTtsRange(String utterance, int start, int end) {
        if (!utterance.equals(currentUtterance)) {
            return;
        }
        Chapter loaded = chapter;
        if (loaded == null || ttsLineIndex < 0 || ttsLineIndex >= loaded.lines.size()) {
            return;
        }
        if (ttsChunks == null || ttsChunkIndex < 0 || ttsChunkIndex >= ttsChunks.size()) {
            return;
        }
        String spoken = ttsChunks.get(ttsChunkIndex).text;
        int wordStart = activeCueStart + SpeechText.utf8Length(spoken, Math.max(0, start));
        int wordEnd = activeCueStart + SpeechText.utf8Length(spoken, Math.max(start, end));
        if (wordStart >= wordEnd) return;
        activeWordStart = wordStart;
        activeWordEnd = wordEnd;
        emitProgress(false);
        checkpoint(false);
    }

    private void onTtsDone(String utterance) {
        if (!utterance.equals(currentUtterance)) {
            return;
        }
        currentUtterance = null;
        ttsSpeaking = false;
        boolean endOfLine = ttsChunks == null || ttsChunkIndex + 1 >= ttsChunks.size();
        if (endOfLine && pendingSwitch != null && ttsReady && phase == Phase.PLAYING) {
            Anchor next = nextSpeechAnchor();
            if (next == null) {
                next = continuationAnchor(chapter);
            }
            if (next != null && attemptCommitSwitch(pendingSwitch, next)) {
                return;
            }
        }
        advanceTts();
    }

    private void advanceTts() {
        Chapter loaded = chapter;
        if (loaded == null) {
            return;
        }
        if (ttsLineIndex < 0 || ttsLineIndex >= loaded.lines.size()) {
            phase = Phase.PLAYING;
            finishSegment(loaded);
            return;
        }
        AudioCues.Line finished = loaded.lines.get(ttsLineIndex);
        if (ttsChunks != null && ttsChunkIndex + 1 < ttsChunks.size()) {
            ttsChunkIndex++;
            speakCurrent();
            return;
        }
        int nextLine = ttsLineIndex + 1;
        while (nextLine < loaded.lines.size()) {
            List<SpeechText.Chunk> chunks = speechLimit(loaded.lines.get(nextLine), 0);
            if (!chunks.isEmpty()) {
                ttsLineIndex = nextLine;
                ttsChunks = chunks;
                ttsChunkIndex = 0;
                postAfter(finished.afterMs, this::speakCurrent);
                return;
            }
            nextLine++;
        }
        ttsLineIndex = loaded.lines.size();
        ttsChunks = Collections.emptyList();
        ttsChunkIndex = -1;
        postAfter(finished.afterMs, () -> {
            if (chapter == loaded) {
                finishSegment(loaded);
            }
        });
    }

    private Anchor nextSpeechAnchor() {
        Chapter loaded = chapter;
        if (loaded == null) {
            return null;
        }
        int nextLine = Math.max(0, ttsLineIndex + 1);
        while (nextLine < loaded.lines.size()) {
            AudioCues.Line line = loaded.lines.get(nextLine);
            if (hasSpeech(line)) {
                return new Anchor(loaded.spine, line.block, line.start);
            }
            nextLine++;
        }
        return continuationAnchor(loaded);
    }

    private Anchor continuationAnchor(Chapter loaded) {
        JSONObject decision = requestContinuationAnchor(loaded);
        if (decision == null || !decision.optBoolean("present", false)) {
            return null;
        }
        return new Anchor(decision.optInt("spine"), decision.optInt("block"),
            decision.optInt("offset"));
    }

    private void startPackAt(int block, int offset) {
        Chapter loaded = chapter;
        if (loaded == null || loaded.parts.isEmpty()) {
            finishSegment(loaded);
            return;
        }
        setPackTarget(block, offset, false);
        if (activeLine == null && !loaded.lines.isEmpty()) {
            // The requested locator is past this prepared part. Do not fall
            // back to the previous sentence; ask for the continuation instead.
            finishSegment(loaded);
            return;
        }
        long chapterMs = targetPackTime();
        audible = false;
        int partIndex = AudioCues.partAt(loaded.parts, chapterMs);
        if (partIndex < 0) {
            finishSegment(loaded);
            return;
        }
        AudioCues.Part part = loaded.parts.get(partIndex);
        long within = chapterMs - part.t0;
        if (within < 0) {
            within = 0;
        }
        phase = Phase.LOADING;
        playRequested = true;
        if (timelineDurationMs > 0) {
            timelinePositionMs = Math.min(chapterMs, timelineDurationMs);
        }
        updateSessionState();
        playPart(partIndex, within);
    }

    private void setPackTarget(int block, int offset, boolean keepLastCue) {
        int line = AudioCues.findLine(chapter.lines, block, offset);
        if (line < 0) {
            setLineCue(keepLastCue ? chapter.lastLine() : null, offset);
            return;
        }
        activeLine = chapter.lines.get(line);
        int index = requestSentenceStart ? -1 : AudioCues.findWord(chapter.words, block, offset);
        AudioCues.Word word = index < 0 ? null : chapter.words.get(index);
        // A word can only refine its own sentence's cue.
        if (word != null && !AudioCues.containsWord(activeLine, word)) {
            index = -1;
            word = null;
        }
        activeCueStart = activeLine.start;
        activeCueEnd = activeLine.end;
        activeWordIndex = index;
        activeWordStart = word == null ? -1 : word.start;
        activeWordEnd = word == null ? -1 : word.end;
    }

    private long targetPackTime() {
        if (activeWordIndex >= 0) {
            return chapter.words.get(activeWordIndex).t0;
        }
        return activeLine == null ? 0 : Math.max(0, activeLine.t0);
    }

    private void playPart(int index, long offsetMs) {
        Chapter loaded = chapter;
        if (loaded == null || index < 0 || index >= loaded.parts.size()) {
            finishSegment(loaded);
            return;
        }
        releasePlayer();
        AudioCues.Part part = loaded.parts.get(index);
        playerPartIndex = index;
        partSeekMs = Math.max(0, offsetMs);
        appliedSpeed = Float.NaN;
        final int serial = ++playerSerial;
        MediaPlayer next = new MediaPlayer();
        player = next;
        try {
            next.setAudioAttributes(audioAttributes());
            next.setWakeMode(getApplicationContext(), PowerManager.PARTIAL_WAKE_LOCK);
            next.setDataSource(resolvePartPath(part.path));
            next.setOnPreparedListener(prepared -> main.post(
                () -> onPartPrepared(serial, prepared)));
            next.setOnSeekCompleteListener(prepared -> main.post(
                () -> onPartSeekComplete(serial, prepared)));
            next.setOnCompletionListener(completed -> main.post(
                () -> onPartComplete(serial, completed)));
            next.setOnErrorListener((failed, what, extra) -> {
                main.post(() -> onPartError(serial, failed, what, extra));
                return true;
            });
            next.prepareAsync();
        } catch (Exception error) {
            releasePlayer();
            fail("cannot open " + part.path + ": " + message(error));
        }
    }

    private void onPartPrepared(int serial, MediaPlayer prepared) {
        if (serial != playerSerial || player != prepared) {
            return;
        }
        playerPrepared = true;
        if (partSeekMs > 0) {
            awaitingSeek = true;
            seekPlayer(prepared, partSeekMs);
        } else if (bufferStartDecision()) {
            startPlayer();
        }
    }

    private void onPartSeekComplete(int serial, MediaPlayer prepared) {
        if (serial != playerSerial || player != prepared) {
            return;
        }
        awaitingSeek = false;
        if (bufferStartDecision()) {
            startPlayer();
        }
    }

    private void startPlayer() {
        MediaPlayer current = player;
        if (current == null || !playerPrepared || awaitingSeek) {
            return;
        }
        try {
            current.start();
        } catch (IllegalStateException error) {
            fail("cannot start the audio part: " + message(error));
            return;
        }
        phase = Phase.PLAYING;
        playRequested = true;
        partStarted = true;
        audible = true;
        applyPlaybackSpeed();
        acquireWakeLock();
        startTicker();
        updateSessionState();
        updateNotification();
        if (activeLine != null) {
            emitProgress(true);
            checkpoint(false);
        } else {
            emitState("playing", null);
        }
    }

    private void onPartComplete(int serial, MediaPlayer completed) {
        if (serial != playerSerial || player != completed || chapter == null) {
            return;
        }
        Chapter loaded = chapter;
        int finished = playerPartIndex;
        if (finished >= 0) {
            AudioCues.Part part = loaded.parts.get(finished);
            long end = part.t0 + part.durationMs;
            if (timelineDurationMs > 0) {
                timelinePositionMs = Math.min(timelineDurationMs, end);
            }
            if (audible) {
                // Completion can fall between ticks. Resolve inside this part's
                // last sentence, not at the exclusive end or in its silence.
                AudioCues.Line last = AudioCues.lastLineInPart(loaded.lines, part.t0, end);
                if (last != null) {
                    updatePackCue(loaded, last, last.t1 - 1);
                }
            }
        }
        releasePlayer();
        JSONObject decision = requestPartEndDecision(finished, loaded.parts.size());
        String action = decision == null ? "" : decision.optString("action", "");
        if ("play_next".equals(action)) {
            playPart(decision.optInt("next"), 0);
            return;
        }
        if (!"finish".equals(action)) {
            fail("the narration model did not resolve the audio part");
            return;
        }
        finishSegment(loaded);
    }

    private void onPartError(int serial, MediaPlayer failed, int what, int extra) {
        if (serial != playerSerial || player != failed) {
            return;
        }
        releasePlayer();
        fail("cannot play the audio part (" + what + "/" + extra + ")");
    }

    private void seekPlayer(MediaPlayer current, long milliseconds) {
        int position = (int) Math.min(Integer.MAX_VALUE, Math.max(0, milliseconds));
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            try {
                current.seekTo(position, MediaPlayer.SEEK_CLOSEST);
                return;
            } catch (IllegalArgumentException | IllegalStateException ignored) {
                // Fall back to the approximate seek on an engine that rejects
                // the closest mode for this container.
            }
        }
        try {
            current.seekTo(position);
        } catch (IllegalStateException error) {
            fail("cannot seek within the audio part");
        }
    }

    private void startTicker() {
        stopTicker();
        if (phase != Phase.PLAYING) {
            return;
        }
        final int token = tickerSerial;
        main.postDelayed(() -> {
            if (token == tickerSerial) {
                tick();
            }
        }, TICK_MS);
    }

    private void stopTicker() {
        tickerSerial++;
    }

    private void tick() {
        if (phase != Phase.PLAYING || player == null || !partStarted || chapter == null) {
            return;
        }
        Chapter loaded = chapter;
        if (playerPartIndex < 0 || playerPartIndex >= loaded.parts.size()) {
            return;
        }
        long chapterMs;
        try {
            chapterMs = currentPartTimeMs(loaded);
        } catch (IllegalStateException error) {
            return;
        }
        AudioCues.Line previousLine = activeLine;
        if (updatePackCue(loaded, chapterMs)) {
            audible = true;
            emitProgress(false);
            checkpoint(false);
            if (activeLine != previousLine && pendingSwitch != null) {
                attemptCommitSwitch(pendingSwitch, liveAnchor());
            }
        }
        renewWakeLock();
        if (phase == Phase.PLAYING) {
            // Cues do not always change once a second. Only publish extra clock
            // updates when the reader is displaying the chapter timeline.
            if (timelineVisible && chapter == loaded && timelineDurationMs > 0
                    && Math.min(chapterMs, timelineDurationMs) / 1000 != timelinePositionMs / 1000) {
                emitState("playing", null, chapterMs);
            }
            startTicker();
        }
    }

    private boolean updatePackCue(Chapter loaded, long chapterMs) {
        int lineIndex = AudioCues.lineAtTime(loaded.lines, chapterMs);
        return lineIndex >= 0 && updatePackCue(loaded, loaded.lines.get(lineIndex), chapterMs);
    }

    private boolean updatePackCue(Chapter loaded, AudioCues.Line line, long chapterMs) {
        // Sentence timing drives the checkpoint even when only some sentences
        // have words. Refine the highlight only with a word from that sentence.
        int wordIndex = AudioCues.wordAt(loaded.words, line, chapterMs);
        if (line == activeLine && wordIndex == activeWordIndex) {
            return false;
        }
        setLineCue(line, line.start);
        if (wordIndex >= 0) {
            AudioCues.Word word = loaded.words.get(wordIndex);
            activeWordIndex = wordIndex;
            activeWordStart = word.start;
            activeWordEnd = word.end;
        }
        return true;
    }

    private void finishSegment(Chapter loaded) {
        if (loaded == null || (chapter != null && chapter != loaded)) {
            return;
        }
        stopTicker();
        if (loaded.complete) {
            JSONObject hold = requestSleepDecision(
                "chapter-end", loaded.spine, loaded.chapterCount, true, null);
            if (hold != null && hold.optBoolean("accepted", false)) {
                boolean finishBook = hold.optBoolean("finish_book", false);
                applySleepDecision(hold);
                if (finishBook) {
                    finishBook(loaded);
                } else if (hold.optBoolean("request_switch", false)) {
                    // The just-finished chapter no longer needs a replacement.
                    switchRetry = 0;
                    requestSwitch();
                }
                return;
            }
        }
        checkpoint(true);
        audible = false;
        JSONObject decision = requestSegmentEndDecision(loaded);
        if (decision == null) {
            fail("the narration model did not resolve the segment end");
            return;
        }
        if (decision.optBoolean("commit_switch", false)) {
            Anchor at = new Anchor(decision.optInt("switch_spine"),
                decision.optInt("switch_block"), decision.optInt("switch_offset"));
            if (attemptCommitSwitch(pendingSwitch, at)) {
                return;
            }
        }
        String action = decision.optString("action", "");
        if ("continue".equals(action)) {
            long serial = loadSerial;
            int next = decision.optInt("spine");
            int nextBlock = decision.optInt("block");
            int nextOffset = decision.optInt("offset");
            postAfter(loaded.afterMs,
                () -> requestContinuation(next, nextBlock, nextOffset, loaded, serial));
            return;
        }
        if ("finish".equals(action)) {
            finishBook(loaded);
            return;
        }
        if ("empty".equals(action)) {
            retryEmpty(loaded);
            return;
        }
        fail("the narration model did not resolve the segment end");
    }

    private void retryEmpty(Chapter loaded) {
        JSONObject decision = requestRetryEmptyDecision(loaded);
        String action = decision == null ? "" : decision.optString("action", "");
        if ("error".equals(action)) {
            fail(loaded.error);
            return;
        }
        if ("fail".equals(action)) {
            fail("the prepared audio is not available yet");
            return;
        }
        if (!"retry".equals(action)) {
            fail("the narration model did not resolve the empty retry");
            return;
        }
        emptyRetries++;
        phase = Phase.LOADING;
        acquireWakeLock();
        emitState("loading", null);
        updateSessionState();
        updateNotification();
        long serial = loadSerial;
        postAfter(RETRY_DELAY_MS, () -> {
            if (chapter != loaded || loadSerial != serial || phase != Phase.LOADING) {
                return;
            }
            long next = retireLoad();
            loadChapter(next, requestSpine, requestBlock, requestOffset);
        });
    }

    private void requestContinuation(int spine, int block, int offset,
                                     Chapter expected, long expectedSerial) {
        if (chapter != expected || expectedSerial != loadSerial
                || phase == Phase.STOPPED || phase == Phase.ERROR) {
            return;
        }
        checkpoint(true);
        stopTicker();
        audible = false;
        ttsChunks = Collections.emptyList();
        ttsLineIndex = -1;
        ttsChunkIndex = -1;
        // Keep the confirmed chapter seekable until the continuation is ready.
        chapter = null;
        requestSpine = spine;
        requestBlock = block;
        requestOffset = offset;
        requestSentenceStart = false;
        JSONObject decision = requestContinuationDecision();
        String action = decision == null ? "" : decision.optString("action", "");
        if ("loading".equals(action)) {
            phase = Phase.LOADING;
            acquireWakeLock();
        } else if (!"paused".equals(action)) {
            fail("the narration model did not resolve the continuation");
            return;
        }
        loadContinuation(expected.spine);
    }

    private void loadContinuation(int fromSpine) {
        long serial = retireLoad();
        continuationFromSpine = fromSpine;
        emitState(phase == Phase.PAUSED ? "paused" : "loading", null);
        updateSessionState();
        updateNotification();
        loadChapter(serial, requestSpine, requestBlock, requestOffset);
    }

    private void finishBook(Chapter loaded) {
        checkpoint(true);
        phase = Phase.STOPPED;
        emitState("stopped", null);
        cleanupAndStop();
    }

    private boolean preparingSeek() {
        // A seek can be waiting for its chapter before any cue was confirmed.
        return saveSeek && chapter == null;
    }

    private void readHere() {
        JSONObject decision = requestReadHereSeekDecision();
        if (decision == null) {
            return;
        }
        if (decision.optBoolean("stop", false)) {
            // Retire the unconfirmed load instead of pausing at its destination.
            stopInternal();
            return;
        }
        pauseInternal(false, true);
        if (decision.optBoolean("emit_paused", false)) {
            // Acknowledge the handoff even if the service was already paused.
            emitState("paused", null);
        }
    }

    private void pauseInternal(boolean fromFocus, boolean user) {
        if (user) {
            // A media Pause during an interruption overrides automatic resume.
            resumeAfterFocus = false;
            if (phase == Phase.PAUSED && (pausedByFocus || focusHeld)) {
                abandonFocus();
            }
        }
        if (phase == Phase.STOPPED || phase == Phase.ERROR || phase == Phase.PAUSED) {
            return;
        }
        boolean wasPlaying = phase == Phase.PLAYING;
        if (isSystem()) {
            if (tts != null && ttsSpeaking) {
                try {
                    tts.stop();
                } catch (RuntimeException error) {
                    Log.w(TAG, "text-to-speech stop failed", error);
                }
            }
            currentUtterance = null;
            utteranceSerial++;
            ttsSpeaking = false;
        } else if (player != null && partStarted) {
            try {
                player.pause();
                if (wasPlaying && chapter != null) {
                    // The player can cross a cue after the last tick. Save the
                    // frozen cue before publishing Pause or switching voices.
                    updatePackCue(chapter, currentPartTimeMs(chapter));
                }
            } catch (IllegalStateException error) {
                Log.w(TAG, "cannot pause at the current media time", error);
            }
        }
        playRequested = false;
        delaySerial++;
        stopTicker();
        phase = Phase.PAUSED;
        pausedByFocus = fromFocus;
        checkpoint(true);
        audible = false;
        releaseWakeLock();
        if (!fromFocus) {
            abandonFocus();
        }
        // No next cue will arrive while paused. Commit the prepared voice at
        // this cue, except when chapter-end sleep is holding a resume target.
        if (wasPlaying && nextChapterAfterSleep < 0 && pendingSwitch != null
                && attemptCommitSwitch(pendingSwitch, liveAnchor())) {
            return; // The new voice already published its paused state.
        }
        updateSessionState();
        updateNotification();
        emitState("paused", null);
    }

    private void resumeInternal(boolean user) {
        if (phase == Phase.ERROR || phase == Phase.PLAYING) {
            return;
        }
        if (!foregrounded) {
            enterForeground("Preparing");
            if (phase == Phase.ERROR) {
                return;
            }
        }
        if (phase == Phase.LOADING && chapter != null) {
            if (isSystem() && ttsSpeaking) {
                return;
            }
            if (!isSystem() && player != null) {
                playRequested = true;
                return;
            }
        }
        if (switchWanted && !switchPreparing && pendingSwitch == null && chapter != null
                && (!switchTargetVoice.equals(voice)
                    || !switchTargetServer.equals(server))) {
            requestSwitch();
        }
        if (phase == Phase.STOPPED && chapter == null) {
            if (!file.isEmpty()) {
                beginPlayback(file, coverName, voice, server, requestSpine, requestBlock, requestOffset, 0);
            }
            return;
        }
        if (!requestFocus()) {
            emitError("audio focus is unavailable");
            return;
        }
        if (nextChapterAfterSleep >= 0) {
            int next = nextChapterAfterSleep;
            nextChapterAfterSleep = -1;
            phase = Phase.LOADING;
            playRequested = true;
            if (pendingSwitch != null && pendingSwitch.chapter.spine == next
                    && attemptCommitSwitch(pendingSwitch, new Anchor(next, 0, 0))) {
                return;
            }
            // If the replacement isn't ready, don't block the active narrator.
            requestContinuation(next, 0, 0, chapter, loadSerial);
            return;
        }
        acquireWakeLock();
        if (chapter == null) {
            phase = Phase.LOADING;
            JSONObject decision = requestResumeSeekDecision();
            String action = decision == null ? "" : decision.optString("action", "");
            if ("continuation".equals(action)) {
                loadContinuation(continuationFromSpine);
                return;
            }
            if ("retry".equals(action)) {
                // Play explicitly retries and resumes; Retry seek stays paused.
                retryFailedSeek();
                return;
            }
            if (!"none".equals(action)) {
                fail("the narration model did not resolve the resume");
                return;
            }
            emitState("loading", null);
            updateSessionState();
            updateNotification();
            return;
        }
        if (isSystem()) {
            if (!ttsReady) {
                ensureTts();
                phase = Phase.LOADING;
                emitState("loading", null);
                updateSessionState();
                updateNotification();
                return;
            }
            if (ttsLineIndex < 0) {
                phase = Phase.PLAYING;
                startSystemAt(requestBlock, requestOffset);
                return;
            }
            if (ttsLineIndex >= chapter.lines.size()) {
                phase = Phase.PLAYING;
                finishSegment(chapter);
                return;
            }
            phase = Phase.PLAYING;
            playRequested = true;
            // A paused utterance was stopped, not suspended. Use its latest
            // word, but don't rewind a new sentence queued during a pause gap.
            if (activeLine == chapter.lines.get(ttsLineIndex) && activeWordStart > activeCueStart) {
                startSystemAt(activeLine.block, activeWordStart);
            } else {
                speakCurrent();
            }
            return;
        }
        if (player != null && playerPrepared) {
            playRequested = true;
            phase = Phase.PLAYING;
            if (awaitingSeek) {
                updateSessionState();
            } else {
                startPlayer();
            }
        } else {
            phase = Phase.LOADING;
            startPackAt(requestBlock, requestOffset);
        }
    }

    private void stopInternal() {
        if (phase == Phase.STOPPED && chapter == null) {
            cleanupAndStop();
            return;
        }
        checkpoint(true);
        phase = Phase.STOPPED;
        emitState("stopped", null);
        cleanupAndStop();
    }

    private void fail(String message) {
        if (phase == Phase.ERROR) {
            return;
        }
        lastError = message == null || message.isEmpty() ? "audio playback failed" : message;
        checkpoint(true);
        phase = Phase.ERROR;
        emitState("error", lastError);
        cleanupAndStop();
    }

    private void cleanupAndStop() {
        sessionSerial++;
        retireLoad();
        endSwitch();
        utteranceSerial++;
        clearSleepTimer();
        stopAudio(true);
        releaseWakeLock();
        abandonFocus();
        updateSessionState();
        if (foregrounded) {
            try {
                stopForeground(true);
            } catch (RuntimeException error) {
                Log.w(TAG, "cannot remove listening notification", error);
            }
            foregrounded = false;
        }
        stopSelf();
    }

    private void stopAudio(boolean shutdownTts) {
        delaySerial++;
        stopTicker();
        if (tts != null) {
            try {
                tts.stop();
            } catch (RuntimeException error) {
                Log.w(TAG, "text-to-speech stop failed", error);
            }
        }
        currentUtterance = null;
        ttsSpeaking = false;
        utteranceSerial++;
        if (shutdownTts) {
            ttsInitSerial++;
            if (tts != null) {
                try {
                    tts.shutdown();
                } catch (RuntimeException error) {
                    Log.w(TAG, "text-to-speech shutdown failed", error);
                }
            }
            tts = null;
            ttsReady = false;
            ttsInitializing = false;
        }
        releasePlayer();
    }

    private void releasePlayer() {
        MediaPlayer current = player;
        player = null;
        playerPartIndex = -1;
        playerPrepared = false;
        partStarted = false;
        awaitingSeek = false;
        appliedSpeed = Float.NaN;
        playerSerial++;
        if (current != null) {
            try {
                current.reset();
            } catch (RuntimeException error) {
                Log.w(TAG, "media reset failed", error);
            }
            try {
                current.release();
            } catch (RuntimeException error) {
                Log.w(TAG, "media release failed", error);
            }
        }
    }

    private void resetChapter() {
        chapter = null;
        nextChapterAfterSleep = -1;
        activeLine = null;
        activeWordIndex = -1;
        activeWordStart = -1;
        activeWordEnd = -1;
        activeCueStart = 0;
        activeCueEnd = 0;
        audible = false;
        ttsChunks = Collections.emptyList();
        ttsLineIndex = -1;
        ttsChunkIndex = -1;
        currentUtterance = null;
        notifyLineChange();
    }

    private void setLineCue(AudioCues.Line line, int offset) {
        activeLine = line;
        activeWordStart = -1;
        activeWordEnd = -1;
        activeWordIndex = -1;
        if (line != null) {
            activeCueStart = line.start;
            activeCueEnd = line.end;
        } else {
            activeCueStart = offset;
            activeCueEnd = offset;
        }
    }

    private void pauseAtTarget(int block, int offset) {
        if (isSystem()) {
            if (prepareSystemAt(block, offset)) {
                setSystemCue(chapter.lines.get(ttsLineIndex), ttsChunks.get(0));
            }
        } else {
            // Resolve the same sentence or word cue that Resume will use.
            setPackTarget(block, offset, !saveSeek);
        }
        if (saveSeek && activeLine != null) {
            saveCheckpoint();
        }
        emitState("paused", null);
        updateSessionState();
        updateNotification();
    }

    private Anchor confirmedAnchor() {
        if (seekOrigin != null) {
            return seekOrigin;
        }
        int spine = chapter != null ? chapter.spine : continuationFromSpine;
        if (spine >= 0 && activeLine != null) {
            int offset = activeWordStart >= 0 ? activeWordStart : activeCueStart;
            return new Anchor(spine, activeLine.block, offset);
        }
        return chapter == null ? null : new Anchor(spine, requestBlock, requestOffset);
    }

    private Anchor liveAnchor() {
        Anchor confirmed = confirmedAnchor();
        return confirmed != null ? confirmed : new Anchor(requestSpine, requestBlock, requestOffset);
    }

    private boolean isSystem() {
        return SYSTEM_VOICE.equals(voice);
    }

    private boolean hasCues(Chapter loaded) {
        return hasCues(loaded, voice);
    }

    private boolean hasCues(Chapter loaded, String forVoice) {
        if (SYSTEM_VOICE.equals(forVoice)) {
            return hasSystemText(loaded);
        }
        return !loaded.parts.isEmpty();
    }

    private boolean hasSystemText(Chapter loaded) {
        for (AudioCues.Line line : loaded.lines) {
            if (hasSpeech(line)) {
                return true;
            }
        }
        return false;
    }

    private static boolean hasSpeech(AudioCues.Line line) {
        // The native bridge sends trimmed, nonempty canonical sentences.
        return line.text != null && !line.text.isEmpty();
    }

    private void checkpoint(boolean force) {
        Chapter loaded = chapter;
        if (loaded == null || file.isEmpty() || !audible || activeLine == null) {
            return;
        }
        if (!force && !saveSeek && SystemClock.elapsedRealtime() - lastCheckpointAt < CHECKPOINT_INTERVAL_MS) {
            return;
        }
        saveCheckpoint();
    }

    private void saveCheckpoint() {
        saveSeek = false;
        int offset = activeWordStart >= 0 ? activeWordStart : activeCueStart;
        float progress = activeLine.progress;
        if (chapter.bookWeight > 0) {
            progress += (offset - activeLine.start) / (float) chapter.bookWeight;
        }
        if (Float.isNaN(progress) || Float.isInfinite(progress)) {
            progress = 0.0f;
        }
        progress = Math.max(0.0f, Math.min(1.0f, progress));
        try {
            nativeCheckpoint(root, file, checkpointRevision, chapter.spine,
                activeLine.block, Math.max(0, offset), progress, System.currentTimeMillis());
            lastCheckpointAt = SystemClock.elapsedRealtime();
        } catch (RuntimeException error) {
            Log.e(TAG, "cannot save listening position", error);
        } catch (LinkageError error) {
            Log.e(TAG, "native checkpoint bridge is unavailable", error);
        }
    }

    private void emitState(String state, String error) {
        long position = hasChapterTimeline() ? chapterPositionMs() : -1;
        emitState(state, error, position);
    }

    private void emitState(String state, String error, long chapterMs) {
        JSONObject event = new JSONObject();
        try {
            event.put("state", state);
            event.put("position_request", positionRequest);
            if (!file.isEmpty()) {
                event.put("file", file);
            }
            if (!voice.isEmpty()) {
                event.put("voice", voice);
            }
            // Native snapshots can be coalesced. Keep the switch outcome in each
            // active snapshot rather than publishing a one-shot UI notice.
            if (phase != Phase.STOPPED && phase != Phase.ERROR) {
                if (switchWanted) {
                    event.put("preparing_voice", switchTargetVoice);
                } else if (!switchError.isEmpty()) {
                    event.put("switch_error", switchError);
                }
            }
            event.put("spine", seekOrigin != null ? seekOrigin.spine : chapter != null ? chapter.spine
                : continuationFromSpine >= 0 ? continuationFromSpine : requestSpine);
            if (activeLine != null) {
                event.put("block", activeLine.block);
                event.put("start", activeCueStart);
                event.put("end", activeCueEnd);
            } else {
                int offset = seekOrigin != null ? seekOrigin.offset : requestOffset;
                event.put("block", seekOrigin != null ? seekOrigin.block : requestBlock);
                event.put("start", offset);
                event.put("end", offset);
            }
            if (activeWordStart >= 0) {
                event.put("word_start", activeWordStart);
                event.put("word_end", activeWordEnd);
            }
            if (hasChapterTimeline() && !"error".equals(state)) {
                if (chapterMs >= 0) {
                    timelinePositionMs = Math.min(chapterMs, timelineDurationMs);
                }
                JSONObject timeline = new JSONObject();
                timeline.put("token", timelineToken);
                timeline.put("position_ms", timelinePositionMs);
                timeline.put("duration_ms", timelineDurationMs);
                event.put("timeline", timeline);
            }
            if (sleepTimer != SleepTimer.OFF && phase != Phase.STOPPED && phase != Phase.ERROR) {
                event.put("sleep_timer", sleepTimer.wire);
            }
            if (phase == Phase.PAUSED && nextChapterAfterSleep >= 0) {
                event.put("paused_at_chapter_end", true);
            }
            if (phase == Phase.PAUSED && failedSeekMs != NO_FAILED_SEEK) {
                event.put("retry_seek_token", loadSerial);
            } else if (preparingSeek() && (phase == Phase.LOADING || phase == Phase.PAUSED)) {
                event.put("seeking", true);
            }
            if (phase == Phase.PAUSED && continuationInterrupted) {
                event.put("continuation_interrupted", true);
            }
            if (adjacentChapter(-1) >= 0) {
                event.put("can_skip_previous", true);
            }
            if (adjacentChapter(1) >= 0) {
                event.put("can_skip_next", true);
            }
            if (canRestartSentence()) {
                event.put("can_restart_sentence", true);
            }
            if (canAdvanceSentence()) {
                event.put("can_advance_sentence", true);
            }
            if (canGoBackSentence()) {
                event.put("can_go_back_sentence", true);
            }
            if (error != null && !error.isEmpty()) {
                event.put("error", error);
            }
            nativeListeningEvent(event.toString());
        } catch (JSONException errorInEvent) {
            Log.e(TAG, "cannot build listening event", errorInEvent);
        } catch (RuntimeException errorInEvent) {
            Log.e(TAG, "cannot deliver listening event", errorInEvent);
        } catch (LinkageError errorInEvent) {
            Log.e(TAG, "native listening bridge is unavailable", errorInEvent);
        }
    }

    private void emitProgress(boolean force) {
        if (phase != Phase.PLAYING || activeLine == null) {
            return;
        }
        boolean same = haveEvent
            && lastEventBlock == activeLine.block
            && lastEventStart == activeCueStart
            && lastEventEnd == activeCueEnd
            && lastEventWordStart == activeWordStart
            && lastEventWordEnd == activeWordEnd;
        if (!force && same) {
            return;
        }
        haveEvent = true;
        lastEventBlock = activeLine.block;
        lastEventStart = activeCueStart;
        lastEventEnd = activeCueEnd;
        lastEventWordStart = activeWordStart;
        lastEventWordEnd = activeWordEnd;
        emitState("playing", null);
        notifyLineChange();
    }

    private void emitError(String message) {
        String detail = message == null || message.isEmpty() ? "audio playback failed" : message;
        lastError = detail;
        emitState("error", detail);
    }

    private void emitSwitchFailure(String message) {
        endSwitch();
        switchError = message == null || message.isEmpty()
            ? "the new voice is unavailable" : message;
        emitState(phase.wire, null);
    }

    private void notifyLineChange() {
        if (activeLine != notifiedLine) {
            notifiedLine = activeLine;
            updateNotification();
        }
    }

    private void postAfter(long milliseconds, Runnable action) {
        if (milliseconds <= 0) {
            action.run();
            return;
        }
        final int token = ++delaySerial;
        main.postDelayed(() -> {
            if (token == delaySerial && (phase == Phase.PLAYING || phase == Phase.LOADING)) {
                action.run();
            }
        }, milliseconds);
    }

    private boolean handleMediaToggle() {
        JSONObject request = new JSONObject();
        try {
            request.put("phase", phase.wire);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the media toggle request", error);
            return false;
        }
        String raw;
        try {
            raw = nativeMediaDecision(request.toString());
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot ask the narration model about the media toggle", error);
            return false;
        } catch (LinkageError error) {
            Log.w(TAG, "media toggle bridge is unavailable", error);
            return false;
        }
        if (raw == null || raw.isEmpty()) {
            return false;
        }
        JSONObject decision;
        try {
            decision = new JSONObject(raw);
        } catch (JSONException error) {
            Log.w(TAG, "cannot read the media toggle decision", error);
            return false;
        }
        if (decision.has("error")) {
            Log.w(TAG, "media toggle decision failed: " + decision.optString("error"));
            return false;
        }
        if (!decision.optBoolean("handled", false)) {
            return false;
        }
        if (decision.optBoolean("pause", false)) {
            pauseInternal(false, true);
        }
        return true;
    }

    private JSONObject requestSeekDecision(int spine, int block, int offset,
                                           long seekMs, boolean fileMatches) {
        JSONObject request = new JSONObject();
        try {
            boolean hasLines = chapter != null && !chapter.lines.isEmpty();
            request.put("event", "seek");
            request.put("phase", phase.wire);
            request.put("available", fileMatches && !file.isEmpty()
                && phase != Phase.STOPPED && phase != Phase.ERROR);
            request.put("spine", Math.max(0, spine));
            request.put("block", Math.max(0, block));
            request.put("offset", Math.max(0, offset));
            request.put("seek_ms", seekMs);
            request.put("chapter_spine", chapter == null ? -1 : chapter.spine);
            request.put("chapter_has_lines", hasLines);
            request.put("first_block", hasLines ? chapter.lines.get(0).block : 0);
            request.put("first_start", hasLines ? chapter.lines.get(0).start : 0);
            request.put("line_found", hasLines
                && AudioCues.findLine(chapter.lines, block, offset) >= 0);
            request.put("system_voice", isSystem());
            request.put("confirmed", confirmedAnchor() != null);
            request.put("timeline", hasChapterTimeline());
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the seek request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject requestRetrySeekDecision(long token) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "retry");
            request.put("phase", phase.wire);
            request.put("retry_available", failedSeekMs != NO_FAILED_SEEK);
            request.put("token_matches", token == loadSerial);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the seek retry request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject requestResumeSeekDecision() {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "resume");
            request.put("continuation_interrupted", continuationInterrupted);
            request.put("retry_available", failedSeekMs != NO_FAILED_SEEK);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the resume seek request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject requestTransportSeekDecision(long seekMs) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "transport-failed");
            request.put("seek_origin", seekOrigin != null);
            request.put("continuation", continuationFromSpine >= 0);
            request.put("seek_ms", seekMs);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the interrupted transport request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject requestReadHereSeekDecision() {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "read-here");
            request.put("preparing_seek", preparingSeek());
            request.put("paused", phase == Phase.PAUSED);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the Read here request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject requestRestartSeekDecision() {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "restart");
            request.put("phase", phase.wire);
            request.put("chapter", chapter != null);
            request.put("active_line", activeLine != null);
            request.put("spine", chapter == null ? 0 : chapter.spine);
            request.put("block", activeLine == null ? 0 : activeLine.block);
            request.put("start", activeLine == null ? 0 : activeLine.start);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the sentence restart request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject requestPreviousSeekDecision() {
        JSONObject request = new JSONObject();
        try {
            int index = chapter != null && activeLine != null
                ? chapter.lines.indexOf(activeLine) : -1;
            boolean prior = chapter != null && chapter.previousSentence != null;
            request.put("event", "previous");
            request.put("phase", phase.wire);
            request.put("chapter", chapter != null);
            request.put("active_line", activeLine != null);
            request.put("spine", chapter == null ? 0 : chapter.spine);
            request.put("line_count", chapter == null ? 0 : chapter.lines.size());
            request.put("active_index", index);
            request.put("previous_block", index > 0 ? chapter.lines.get(index - 1).block : 0);
            request.put("previous_start", index > 0 ? chapter.lines.get(index - 1).start : 0);
            request.put("prior_sentence", prior);
            request.put("prior_spine", prior ? chapter.previousSentence.spine : 0);
            request.put("prior_block", prior ? chapter.previousSentence.block : 0);
            request.put("prior_offset", prior ? chapter.previousSentence.offset : 0);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the previous sentence request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject requestScrubSeekDecision(long positionMs, boolean tokenMatches) {
        JSONObject request = new JSONObject();
        try {
            long target = Math.max(0, Math.min(positionMs, timelineDurationMs));
            boolean hasChapter = chapter != null;
            boolean partCovers = false;
            boolean lineFound = false;
            int lineBlock = 0;
            int lineStart = 0;
            if (hasChapter) {
                int partIndex = AudioCues.partAt(chapter.parts, target);
                if (partIndex >= 0) {
                    AudioCues.Part part = chapter.parts.get(partIndex);
                    partCovers = part.t0 <= target && target < part.t0 + part.durationMs;
                    if (partCovers) {
                        int lineIndex = AudioCues.seekLine(chapter.lines, target);
                        if (lineIndex >= 0) {
                            AudioCues.Line line = chapter.lines.get(lineIndex);
                            lineBlock = line.block;
                            lineStart = line.start;
                            lineFound = true;
                        }
                    }
                }
            }
            Anchor live = liveAnchor();
            request.put("event", "scrub");
            request.put("token_matches", tokenMatches);
            request.put("timeline", hasChapterTimeline());
            request.put("duration_ms", timelineDurationMs);
            request.put("position_ms", positionMs);
            request.put("timeline_spine", timelineSpine);
            request.put("chapter_spine", chapter == null ? 0 : chapter.spine);
            request.put("chapter", hasChapter);
            request.put("part_covers", partCovers);
            request.put("line_found", lineFound);
            request.put("line_block", lineBlock);
            request.put("line_start", lineStart);
            request.put("live_spine", live.spine);
            request.put("live_block", live.block);
            request.put("live_offset", live.offset);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the timeline scrub request", error);
            return null;
        }
        return seekDecision(request);
    }

    private JSONObject seekDecision(JSONObject request) {
        try {
            String raw = nativeSeekDecision(request.toString());
            if (raw == null || raw.isEmpty()) {
                return null;
            }
            return new JSONObject(raw);
        } catch (JSONException | RuntimeException | LinkageError error) {
            Log.w(TAG, "cannot read the seek decision", error);
            return null;
        }
    }

    private JSONObject requestSwitchDecision(String nextFile, String nextVoice,
                                             String nextServer, JSONObject command) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "switch");
            request.put("phase", phase.wire);
            request.put("same_file", !file.isEmpty() && nextFile.equals(file));
            request.put("same_voice", nextVoice.equals(voice));
            request.put("same_server", nextServer.equals(server));
            request.put("switch_wanted", switchWanted);
            request.put("switch_error", !switchError.isEmpty());
            request.put("speed", command.optDouble("speed", Double.NaN));
            request.put("fallback", Math.round(speed * 100));
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the voice selection request", error);
            return null;
        }
        return voiceDecision(request);
    }

    private JSONObject requestSpeedDecision(JSONObject command) {
        JSONObject request = new JSONObject();
        try {
            String targetVoice = command.optString("voice");
            request.put("event", "speed");
            request.put("file_matches", file.equals(command.optString("file")));
            request.put("voice_matches", voice.equals(targetVoice));
            request.put("switch_wanted", switchWanted);
            request.put("switch_target_matches", switchTargetVoice.equals(targetVoice));
            request.put("speed", command.optDouble("speed", Double.NaN));
            request.put("fallback", Math.round(speed * 100));
            request.put("switch_speed", Math.round(switchTargetSpeed * 100));
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the speed request", error);
            return null;
        }
        return voiceDecision(request);
    }

    private JSONObject requestClampSpeed(JSONObject command, float fallback) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "clamp");
            request.put("speed", command.optDouble("speed", Double.NaN));
            request.put("fallback", Math.round(fallback * 100));
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the speed clamp request", error);
            return null;
        }
        return voiceDecision(request);
    }

    private JSONObject requestSwitchPrepare() {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "prepare");
            request.put("preparing_seek", preparingSeek());
            request.put("continuation", continuationFromSpine >= 0);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the voice preparation request", error);
            return null;
        }
        return voiceDecision(request);
    }

    private JSONObject requestSwitchCommit(SwitchCandidate candidate, Anchor at) {
        JSONObject request = new JSONObject();
        try {
            boolean hasCandidate = candidate != null;
            boolean hasAnchor = at != null;
            boolean covered = hasCandidate && candidate.chapter != null && hasAnchor
                && covers(candidate.chapter, at);
            request.put("event", "commit");
            request.put("candidate", hasCandidate);
            request.put("token_matches", hasCandidate && candidate.token == switchSerial);
            request.put("anchor", hasAnchor);
            request.put("continuation", continuationFromSpine >= 0);
            request.put("next_chapter_after_sleep", nextChapterAfterSleep >= 0);
            request.put("sleep_chapter_end_elsewhere", sleepTimer == SleepTimer.CHAPTER_END
                && chapter != null && hasAnchor && at.spine != chapter.spine);
            request.put("covers", covered);
            request.put("chapter", chapter != null);
            request.put("switch_retry", switchRetry);
            request.put("defer_tts", hasCandidate
                && SYSTEM_VOICE.equals(candidate.voice) && !ttsReady);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the voice commit request", error);
            return null;
        }
        return voiceDecision(request);
    }

    private JSONObject requestCandidateDecision(long token, String targetVoice,
                                                String failure, boolean parsed,
                                                Chapter candidate) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "candidate");
            request.put("phase", phase.wire);
            request.put("token_matches", token == switchSerial);
            request.put("continuation", continuationFromSpine >= 0);
            if (failure != null) {
                request.put("failure", failure);
            }
            request.put("parsed", parsed);
            request.put("system_voice", SYSTEM_VOICE.equals(targetVoice));
            request.put("tts_ready", ttsReady);
            request.put("tts_initializing", ttsInitializing);
            request.put("has_cues", parsed && hasCues(candidate, targetVoice));
            request.put("empty_error", candidate == null ? "" : candidate.error);
            request.put("tts_speaking", ttsSpeaking);
            request.put("active_line", activeLine != null);
            request.put("chapter_spine", chapter == null ? 0 : chapter.spine);
            request.put("active_block", activeLine == null ? 0 : activeLine.block);
            request.put("active_end", activeLine == null ? 0 : activeLine.end);
            Anchor live = liveAnchor();
            request.put("live_spine", live.spine);
            request.put("live_block", live.block);
            request.put("live_offset", live.offset);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the voice candidate request", error);
            return null;
        }
        return voiceDecision(request);
    }

    private JSONObject requestSwitchRetryAnchor(Anchor next, Anchor live) {
        JSONObject request = new JSONObject();
        try {
            boolean nextSpeech = next != null;
            if (next == null) {
                next = live;
            }
            request.put("event", "retry-anchor");
            request.put("phase", phase.wire);
            request.put("system_voice", isSystem());
            request.put("next_speech", nextSpeech);
            request.put("next_spine", next.spine);
            request.put("next_block", next.block);
            request.put("next_offset", next.offset);
            request.put("live_spine", live.spine);
            request.put("live_block", live.block);
            request.put("live_offset", live.offset);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the switch retry anchor request", error);
            return null;
        }
        return voiceDecision(request);
    }

    private JSONObject voiceDecision(JSONObject request) {
        try {
            String raw = nativeVoiceDecision(request.toString());
            if (raw == null || raw.isEmpty()) {
                return null;
            }
            return new JSONObject(raw);
        } catch (JSONException | RuntimeException | LinkageError error) {
            Log.w(TAG, "cannot read the voice decision", error);
            return null;
        }
    }

    private JSONObject requestSegmentEndDecision(Chapter loaded) {
        JSONObject request = new JSONObject();
        try {
            boolean hasLines = !loaded.lines.isEmpty();
            AudioCues.Line last = hasLines ? loaded.lines.get(loaded.lines.size() - 1) : null;
            request.put("event", "segment-end");
            request.put("complete", loaded.complete);
            request.put("spine", loaded.spine);
            request.put("count", loaded.chapterCount);
            request.put("has_lines", hasLines);
            request.put("last_block", last == null ? 0 : last.block);
            request.put("last_end", last == null ? 0 : last.end);
            request.put("pending_switch", pendingSwitch != null);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the segment end request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject requestEmptyDecision(Chapter loaded) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "empty");
            request.put("phase", phase.wire);
            request.put("complete", loaded.complete);
            request.put("spine", loaded.spine);
            request.put("count", loaded.chapterCount);
            request.put("paused", phase == Phase.PAUSED);
            request.put("error", !loaded.error.isEmpty());
            request.put("retries", emptyRetries);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the empty chapter request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject requestRetryEmptyDecision(Chapter loaded) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "retry-empty");
            request.put("error", !loaded.error.isEmpty());
            request.put("retries", emptyRetries);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the empty retry request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject requestContinuationDecision() {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "continuation");
            request.put("paused", phase == Phase.PAUSED);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the continuation request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject requestAdvanceDecision() {
        JSONObject request = new JSONObject();
        try {
            boolean hasChapter = chapter != null && activeLine != null;
            request.put("event", "advance");
            request.put("phase", phase.wire);
            request.put("chapter", chapter != null);
            request.put("active_line", activeLine != null);
            request.put("at_last_line", hasChapter && activeLine == chapter.lastLine());
            request.put("complete", chapter != null && chapter.complete);
            request.put("spine", chapter == null ? 0 : chapter.spine);
            request.put("count", chapter == null ? chapterCount : chapter.chapterCount);
            request.put("block", activeLine == null ? 0 : activeLine.block);
            request.put("end", activeLine == null ? 0 : activeLine.end);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the sentence advance request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject requestSkipDecision(int direction) {
        JSONObject request = new JSONObject();
        try {
            Anchor confirmed = confirmedAnchor();
            request.put("event", "skip");
            request.put("phase", phase.wire);
            request.put("count", chapterCount);
            request.put("confirmed_spine", confirmed == null ? -1 : confirmed.spine);
            request.put("continuation_spine", continuationFromSpine);
            request.put("forward", direction > 0);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the chapter skip request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject requestContinuationAnchor(Chapter loaded) {
        if (loaded == null) {
            return null;
        }
        JSONObject request = new JSONObject();
        try {
            boolean hasLines = !loaded.lines.isEmpty();
            AudioCues.Line last = hasLines ? loaded.lines.get(loaded.lines.size() - 1) : null;
            request.put("event", "anchor");
            request.put("complete", loaded.complete);
            request.put("spine", loaded.spine);
            request.put("count", loaded.chapterCount);
            request.put("has_lines", hasLines);
            request.put("last_block", last == null ? 0 : last.block);
            request.put("last_end", last == null ? 0 : last.end);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the continuation anchor request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject requestPartEndDecision(int partIndex, int partCount) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", "part-end");
            request.put("part_index", partIndex);
            request.put("part_count", partCount);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the part end request", error);
            return null;
        }
        return rolloverDecision(request);
    }

    private JSONObject rolloverDecision(JSONObject request) {
        try {
            String raw = nativeRolloverDecision(request.toString());
            if (raw == null || raw.isEmpty()) {
                return null;
            }
            return new JSONObject(raw);
        } catch (JSONException | RuntimeException | LinkageError error) {
            Log.w(TAG, "cannot read the rollover decision", error);
            return null;
        }
    }

    private boolean bufferStartDecision() {
        JSONObject request = new JSONObject();
        try {
            request.put("phase", phase.wire);
            request.put("play_requested", playRequested);
            request.put("awaiting_seek", awaitingSeek);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the buffer delivery request", error);
            return false;
        }
        String raw;
        try {
            raw = nativeBufferDecision(request.toString());
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot ask the narration model about buffer delivery", error);
            return false;
        } catch (LinkageError error) {
            Log.w(TAG, "buffer delivery bridge is unavailable", error);
            return false;
        }
        if (raw == null || raw.isEmpty()) {
            return false;
        }
        JSONObject decision;
        try {
            decision = new JSONObject(raw);
        } catch (JSONException error) {
            Log.w(TAG, "cannot read the buffer delivery decision", error);
            return false;
        }
        if (decision.has("error")) {
            Log.w(TAG, "buffer delivery decision failed: " + decision.optString("error"));
            return false;
        }
        return decision.optBoolean("start", false);
    }

    private JSONObject requestSleepDecision(String event, int spine, int count,
                                            boolean complete, String timer) {
        JSONObject request = new JSONObject();
        try {
            request.put("event", event);
            request.put("phase", phase.wire);
            request.put("active", hasActiveNarration());
            request.put("timer", timer == null ? sleepTimer.wire : timer);
            request.put("spine", Math.max(0, spine));
            request.put("count", Math.max(0, count));
            request.put("complete", complete);
            request.put("switch_wanted", switchWanted);
            request.put("pending_switch_spine",
                pendingSwitch == null ? -1 : pendingSwitch.chapter.spine);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the sleep timer request", error);
            return null;
        }
        String raw;
        try {
            raw = nativeSleepDecision(request.toString());
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot ask the narration model about the sleep timer", error);
            return null;
        } catch (LinkageError error) {
            Log.w(TAG, "sleep timer bridge is unavailable", error);
            return null;
        }
        if (raw == null || raw.isEmpty()) {
            return null;
        }
        try {
            return new JSONObject(raw);
        } catch (JSONException error) {
            Log.w(TAG, "cannot read the sleep timer decision", error);
            return null;
        }
    }

    private boolean applySleepDecision(JSONObject decision) {
        if (decision == null || decision.has("error")
                || !decision.optBoolean("accepted", false)) {
            return false;
        }
        if (decision.optBoolean("cancel_pending", false) && sleepTimer.minutes > 0) {
            main.removeCallbacks(expireSleep);
        }
        sleepTimer = SleepTimer.parse(decision.optString("timer", "off"));
        int minutes = decision.optInt("schedule_minutes", 0);
        if (minutes > 0) {
            main.postDelayed(expireSleep, minutes * 60_000L);
        }
        if (decision.has("next_chapter_after_sleep")) {
            nextChapterAfterSleep = decision.optInt("next_chapter_after_sleep", -1);
        }
        if (decision.optBoolean("clear_resume_after_focus", false)) {
            resumeAfterFocus = false;
        }
        if (decision.optBoolean("pause", false)) {
            pauseInternal(false, true);
        } else if (decision.optBoolean("emit_paused", false)) {
            updateSessionState();
            updateNotification();
            emitState("paused", null);
        } else if (decision.optBoolean("emit_state", false)) {
            emitState(phase.wire, null);
        }
        return true;
    }

    private void setSleepTimer(SleepTimer timer) {
        applySleepDecision(requestSleepDecision("set", -1, 0, false, timer.wire));
    }

    private void clearSleepTimer() {
        applySleepDecision(requestSleepDecision("clear", -1, 0, false, null));
    }

    private void expireSleepTimer() {
        applySleepDecision(requestSleepDecision("expire", -1, 0, false, null));
    }

    private void commandSpeed(JSONObject command) {
        JSONObject decision = requestSpeedDecision(command);
        if (decision == null || !decision.optBoolean("accepted", false)) {
            return;
        }
        if (decision.optBoolean("update_switch", false)) {
            // Keep speed edits with the switch intent across preparation and retries.
            switchTargetSpeed = decision.optInt("switch_speed",
                Math.round(switchTargetSpeed * 100)) / 100f;
        }
        if (decision.optBoolean("apply", false)) {
            setSpeed(decision.optInt("speed", Math.round(speed * 100)) / 100f);
        }
    }

    private float requestedSpeed(JSONObject command, float fallback) {
        JSONObject decision = requestClampSpeed(command, fallback);
        return decision == null
            ? fallback : decision.optInt("speed", Math.round(fallback * 100)) / 100f;
    }

    private void setSpeed(float value) {
        if (speed == value) {
            return;
        }
        speed = value;
        if (isSystem()) {
            if (tts != null && ttsReady) {
                try {
                    tts.setSpeechRate(speed);
                } catch (RuntimeException error) {
                    Log.w(TAG, "cannot change speech rate", error);
                }
            }
        } else if (phase == Phase.PLAYING) {
            applyPlaybackSpeed();
        }
        if (phase == Phase.PLAYING) {
            updateSessionState();
        }
    }

    private void applyPlaybackSpeed() {
        MediaPlayer current = player;
        if (current == null || !playerPrepared) {
            return;
        }
        if (!Float.isNaN(appliedSpeed) && Math.abs(appliedSpeed - speed) < 0.001f) {
            return;
        }
        try {
            PlaybackParams params = new PlaybackParams()
                .setSpeed(speed)
                .setPitch(1.0f);
            current.setPlaybackParams(params);
            appliedSpeed = speed;
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot change media speed", error);
        }
    }

    private boolean requestFocus() {
        if (audioManager == null) {
            focusHeld = true;
            return true;
        }
        int result;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            if (focusRequest == null) {
                android.media.AudioFocusRequest request =
                    new android.media.AudioFocusRequest.Builder(
                        AudioManager.AUDIOFOCUS_GAIN)
                        .setAudioAttributes(audioAttributes())
                        .setWillPauseWhenDucked(true)
                        .setOnAudioFocusChangeListener(this)
                        .build();
                focusRequest = request;
            }
            result = audioManager.requestAudioFocus(
                (android.media.AudioFocusRequest) focusRequest);
        } else {
            result = audioManager.requestAudioFocus(
                this, AudioManager.STREAM_MUSIC, AudioManager.AUDIOFOCUS_GAIN);
        }
        focusHeld = result == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
        return focusHeld;
    }

    private void abandonFocus() {
        if (audioManager != null) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && focusRequest != null) {
                audioManager.abandonAudioFocusRequest(
                    (android.media.AudioFocusRequest) focusRequest);
            } else {
                audioManager.abandonAudioFocus(this);
            }
        }
        focusHeld = false;
        pausedByFocus = false;
    }

    @Override
    public void onAudioFocusChange(int change) {
        main.post(() -> handleFocusChange(change));
    }

    private void handleFocusChange(int change) {
        String name;
        switch (change) {
            case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT:
            case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK:
                name = "transient-loss";
                break;
            case AudioManager.AUDIOFOCUS_LOSS:
                name = "permanent-loss";
                break;
            case AudioManager.AUDIOFOCUS_GAIN:
                name = "gain";
                break;
            default:
                return;
        }
        JSONObject request = new JSONObject();
        try {
            request.put("change", name);
            request.put("phase", phase.wire);
            request.put("user_paused", phase == Phase.PAUSED && !pausedByFocus);
            request.put("paused_during_loading", false);
            request.put("media_pause_during_loading", false);
            request.put("focus_lost", !focusHeld);
            request.put("resume_after_focus", resumeAfterFocus);
            request.put("paused_by_focus", pausedByFocus);
            request.put("focus_held", focusHeld);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the audio focus request", error);
            return;
        }
        String raw;
        try {
            raw = nativeFocusDecision(request.toString());
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot ask the narration model about audio focus", error);
            return;
        } catch (LinkageError error) {
            Log.w(TAG, "audio focus bridge is unavailable", error);
            return;
        }
        if (raw == null || raw.isEmpty()) {
            return;
        }
        JSONObject decision;
        try {
            decision = new JSONObject(raw);
        } catch (JSONException error) {
            Log.w(TAG, "cannot read the audio focus decision", error);
            return;
        }
        if (decision.has("error")) {
            Log.w(TAG, "audio focus decision failed: " + decision.optString("error"));
            return;
        }
        focusHeld = decision.optBoolean("focus_held", focusHeld);
        resumeAfterFocus = decision.optBoolean("resume_after_focus", resumeAfterFocus);
        if (decision.optBoolean("pause", false)) {
            pauseInternal(true, false);
        } else if (decision.optBoolean("resume", false)) {
            pausedByFocus = decision.optBoolean("paused_by_focus", false);
            resumeInternal(false);
        } else {
            pausedByFocus = decision.optBoolean("paused_by_focus", pausedByFocus);
        }
    }

    private void handleRouteChange() {
        JSONObject request = new JSONObject();
        try {
            request.put("active", hasActiveNarration());
            request.put("phase", phase.wire);
        } catch (JSONException error) {
            Log.w(TAG, "cannot build the route request", error);
            return;
        }
        String raw;
        try {
            raw = nativeRouteDecision(request.toString());
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot ask the narration model about the route", error);
            return;
        } catch (LinkageError error) {
            Log.w(TAG, "route decision bridge is unavailable", error);
            return;
        }
        if (raw == null || raw.isEmpty()) {
            return;
        }
        JSONObject decision;
        try {
            decision = new JSONObject(raw);
        } catch (JSONException error) {
            Log.w(TAG, "cannot read the route decision", error);
            return;
        }
        if (decision.has("error")) {
            Log.w(TAG, "route decision failed: " + decision.optString("error"));
            return;
        }
        if (decision.optBoolean("clear_resume_after_focus", false)) {
            resumeAfterFocus = false;
        }
        if (decision.optBoolean("pause", false)) {
            pauseInternal(false, true);
        }
    }

    private void acquireWakeLock() {
        if (wakeLock == null) {
            return;
        }
        try {
            if (!wakeLock.isHeld()) {
                wakeLock.acquire(WAKE_TIMEOUT_MS);
                wakeTakenAt = SystemClock.elapsedRealtime();
            } else if (SystemClock.elapsedRealtime() - wakeTakenAt >= WAKE_RENEW_MS) {
                wakeLock.release();
                wakeLock.acquire(WAKE_TIMEOUT_MS);
                wakeTakenAt = SystemClock.elapsedRealtime();
            }
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot hold the playback wake lock", error);
        }
    }

    private void renewWakeLock() {
        acquireWakeLock();
    }

    private void releaseWakeLock() {
        if (wakeLock != null && wakeLock.isHeld()) {
            try {
                wakeLock.release();
            } catch (RuntimeException error) {
                Log.w(TAG, "cannot release the playback wake lock", error);
            }
        }
    }

    private static AudioAttributes audioAttributes() {
        return new AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
            .build();
    }

    private void ensureTts() {
        if (ttsReady || ttsInitializing) {
            return;
        }
        ttsInitializing = true;
        final int token = ++ttsInitSerial;
        try {
            tts = new TextToSpeech(getApplicationContext(),
                status -> main.post(() -> handleTtsInit(token, status)));
        } catch (RuntimeException error) {
            ttsInitializing = false;
            ttsUnavailable("text-to-speech is unavailable");
        }
    }

    private void handleTtsInit(int token, int status) {
        if (token != ttsInitSerial) {
            return;
        }
        ttsInitializing = false;
        if (ttsReady) {
            return;
        }
        if (status != TextToSpeech.SUCCESS || tts == null) {
            ttsUnavailable("text-to-speech did not start");
            return;
        }
        Voice selected = selectVoice();
        if (selected == null) {
            ttsUnavailable("no downloaded English voice is installed");
            return;
        }
        int result;
        try {
            result = tts.setVoice(selected);
        } catch (RuntimeException error) {
            ttsUnavailable("the downloaded English voice is not usable");
            return;
        }
        if (result != TextToSpeech.SUCCESS) {
            ttsUnavailable("the downloaded English voice is not usable");
            return;
        }
        try {
            tts.setSpeechRate(speed);
            tts.setOnUtteranceProgressListener(new ProgressListener());
        } catch (RuntimeException error) {
            ttsUnavailable("the text-to-speech engine is not usable");
            return;
        }
        ttsReady = true;
        ttsInitializing = false;
        if (pendingSwitch != null) {
            maybeCommitTtsSwitch();
            return;
        }
        if (chapter != null && phase != Phase.PAUSED && isSystem()) {
            startSystemAt(requestBlock, requestOffset);
        }
    }

    private Voice selectVoice() {
        if (tts == null) {
            return null;
        }
        Set<Voice> voices;
        try {
            voices = tts.getVoices();
        } catch (RuntimeException error) {
            return null;
        }
        if (voices == null || voices.isEmpty()) {
            return null;
        }
        Locale wanted = null;
        if (chapter != null && chapter.lang != null && !chapter.lang.isEmpty()) {
            try {
                wanted = Locale.forLanguageTag(chapter.lang.replace('_', '-'));
            } catch (RuntimeException ignored) {
                wanted = null;
            }
        }
        Voice best = null;
        int bestScore = Integer.MIN_VALUE;
        for (Voice candidate : voices) {
            if (candidate == null) {
                continue;
            }
            Locale locale = candidate.getLocale();
            if (locale == null || !"en".equalsIgnoreCase(locale.getLanguage())) {
                continue;
            }
            if (candidate.isNetworkConnectionRequired()) {
                continue;
            }
            Set<String> features = candidate.getFeatures();
            if (features != null
                    && features.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)) {
                continue;
            }
            int score = candidate.getQuality() * 4;
            if (wanted != null) {
                if (locale.getLanguage().equalsIgnoreCase(wanted.getLanguage())) {
                    score += 40;
                }
                if (locale.getCountry().equalsIgnoreCase(wanted.getCountry())) {
                    score += 20;
                }
            }
            if ("US".equalsIgnoreCase(locale.getCountry())) {
                score += 5;
            }
            if (score > bestScore
                    || score == bestScore && best != null
                    && candidate.getName().compareTo(best.getName()) < 0) {
                best = candidate;
                bestScore = score;
            }
        }
        return best;
    }

    private void ttsUnavailable(String message) {
        ttsReady = false;
        ttsInitializing = false;
        ttsInitSerial++;
        if (tts != null) {
            try {
                tts.shutdown();
            } catch (RuntimeException error) {
                Log.w(TAG, "text-to-speech shutdown failed", error);
            }
            tts = null;
        }
        if (!isSystem() && switchWanted && SYSTEM_VOICE.equals(switchTargetVoice)) {
            emitSwitchFailure(message);
            return;
        }
        if (isSystem() && (phase == Phase.LOADING || phase == Phase.PLAYING
                || phase == Phase.PAUSED)) {
            fail(message);
        }
    }

    private final class ProgressListener extends UtteranceProgressListener {
        @Override
        public void onStart(String utterance) {
            main.post(() -> onTtsStart(utterance));
        }

        @Override
        public void onDone(String utterance) {
            main.post(() -> onTtsDone(utterance));
        }

        @Override
        public void onError(String utterance) {
            main.post(() -> {
                if (utterance.equals(currentUtterance)) {
                    fail("the text-to-speech engine failed");
                }
            });
        }

        @Override
        public void onStop(String utterance, boolean interrupted) {
            main.post(() -> {
                if (utterance.equals(currentUtterance)) {
                    currentUtterance = null;
                    ttsSpeaking = false;
                }
            });
        }

        @Override
        public void onRangeStart(String utterance, int start, int end, int frame) {
            main.post(() -> onTtsRange(utterance, start, end));
        }
    }

    private final class SessionCallback extends MediaSession.Callback {
        @Override
        public boolean onMediaButtonEvent(Intent intent) {
            if (Intent.ACTION_MEDIA_BUTTON.equals(intent.getAction())) {
                Object extra = intent.getParcelableExtra(Intent.EXTRA_KEY_EVENT);
                if (extra instanceof KeyEvent) {
                    KeyEvent key = (KeyEvent) extra;
                    int code = key.getKeyCode();
                    if (code == KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE || code == KeyEvent.KEYCODE_HEADSETHOOK) {
                        if (key.getAction() == KeyEvent.ACTION_DOWN && key.getRepeatCount() == 0
                                && handleMediaToggle()) {
                            return true;
                        }
                    }
                }
            }
            return super.onMediaButtonEvent(intent);
        }

        @Override
        public void onPlay() {
            resumeInternal(true);
        }

        @Override
        public void onPause() {
            pauseInternal(false, true);
        }

        @Override
        public void onStop() {
            stopInternal();
        }

        @Override
        public void onSkipToPrevious() {
            skipChapter(-1);
        }

        @Override
        public void onSkipToNext() {
            skipChapter(1);
        }

        @Override
        public void onSeekTo(long positionMs) {
            commandSeekChapterTime(positionMs, true);
        }
    }

    private void enterForeground(String text) {
        if (foregrounded) {
            updateNotification();
            return;
        }
        Notification notification = buildNotification(text);
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                startForeground(NOTIFICATION_ID, notification,
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
            } else {
                startForeground(NOTIFICATION_ID, notification);
            }
            foregrounded = true;
        } catch (RuntimeException error) {
            Log.e(TAG, "cannot enter foreground", error);
            fail("the playback service could not start");
        }
    }

    private void updateNotification() {
        if (!foregrounded) {
            return;
        }
        try {
            NotificationManager manager =
                (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
            if (manager != null) {
                manager.notify(NOTIFICATION_ID, buildNotification(null));
            }
        } catch (RuntimeException error) {
            Log.w(TAG, "cannot update listening notification", error);
        }
    }

    private Notification buildNotification(String overrideText) {
        String title = chapter != null && chapter.title != null && !chapter.title.isEmpty()
            ? chapter.title : "Folio Reader";
        String text = overrideText != null ? overrideText : notificationText();
        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
            ? new Notification.Builder(this, CHANNEL_ID)
            : new Notification.Builder(this);
        builder.setSmallIcon(android.R.drawable.ic_media_play)
            .setContentTitle(title)
            .setContentText(text)
            .setContentIntent(openNarration)
            .setOngoing(true)
            .setAutoCancel(false)
            .setOnlyAlertOnce(true)
            .setShowWhen(false)
            .setCategory(Notification.CATEGORY_TRANSPORT)
            .setVisibility(Notification.VISIBILITY_PUBLIC);
        if (chapter != null) {
            builder.setSubText(chapter.mediaLabel);
        }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            builder.setPriority(Notification.PRIORITY_LOW);
        }
        boolean previous = adjacentChapter(-1) >= 0;
        boolean next = adjacentChapter(1) >= 0;
        if (previous) {
            builder.addAction(new Notification.Action.Builder(
                android.R.drawable.ic_media_previous, "Previous chapter",
                servicePending(ACTION_PREVIOUS_CHAPTER, 5, false)).build());
        }
        if (phase == Phase.PLAYING || phase == Phase.LOADING) {
            builder.addAction(new Notification.Action.Builder(
                android.R.drawable.ic_media_pause, "Pause",
                servicePending(ACTION_PAUSE, 2, false)).build());
        } else {
            builder.addAction(new Notification.Action.Builder(
                android.R.drawable.ic_media_play, "Play",
                servicePending(ACTION_PLAY, 3, true)).build());
        }
        if (next) {
            builder.addAction(new Notification.Action.Builder(
                android.R.drawable.ic_media_next, "Next chapter",
                servicePending(ACTION_NEXT_CHAPTER, 6, false)).build());
        }
        builder.addAction(new Notification.Action.Builder(
            android.R.drawable.ic_menu_close_clear_cancel, "Stop",
            servicePending(ACTION_STOP, 4, false)).build());
        if (session != null) {
            builder.setStyle(new Notification.MediaStyle()
                .setMediaSession(session.getSessionToken())
                .setShowActionsInCompactView(previous || next ? new int[] {0, 1, 2} : new int[] {0, 1}));
        }
        return builder.build();
    }

    private PendingIntent servicePending(String action, int request, boolean foreground) {
        Intent intent = new Intent(this, AudioService.class).setAction(action);
        int flags = PendingIntent.FLAG_UPDATE_CURRENT;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            flags |= PendingIntent.FLAG_IMMUTABLE;
        }
        if (foreground && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            return PendingIntent.getForegroundService(this, request, intent, flags);
        }
        return PendingIntent.getService(this, request, intent, flags);
    }

    private String notificationText() {
        if (phase == Phase.ERROR) {
            return lastError;
        }
        if (phase == Phase.LOADING) {
            return "Preparing";
        }
        if (phase == Phase.PAUSED) {
            if (continuationInterrupted || failedSeekMs != NO_FAILED_SEEK) {
                return "Audio interrupted · Play to retry";
            }
            if (nextChapterAfterSleep >= 0) {
                return "Paused at chapter end";
            }
            return activeLine != null ? "Paused · " + snippet(activeLine.text) : "Paused";
        }
        if (phase == Phase.PLAYING && activeLine != null) {
            return snippet(activeLine.text);
        }
        return "Stopped";
    }

    private static String snippet(String text) {
        if (text == null) {
            return "Playing";
        }
        String clean = text.replace('\n', ' ').replace('\r', ' ').trim();
        if (clean.length() > 120) {
            clean = clean.substring(0, 117) + "…";
        }
        return clean.isEmpty() ? "Playing" : clean;
    }

    private void createChannel() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            return;
        }
        NotificationManager manager =
            (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
        if (manager == null) {
            return;
        }
        NotificationChannel channel = new NotificationChannel(
            CHANNEL_ID, "Listening", NotificationManager.IMPORTANCE_LOW);
        channel.setDescription("Playback controls while Folio is in the background");
        channel.setSound(null, null);
        channel.setShowBadge(false);
        channel.setLockscreenVisibility(Notification.VISIBILITY_PUBLIC);
        manager.createNotificationChannel(channel);
    }

    private void clearTimeline() {
        timelineToken = 0;
        timelineSpine = -1;
        timelineDurationMs = 0;
        timelinePositionMs = 0;
    }

    private void prepareTimeline(Chapter loaded) {
        if (loaded.durationMs == 0) {
            clearTimeline();
        } else if (timelineSpine != loaded.spine || timelineDurationMs != loaded.durationMs
                || !loaded.revision.equals(checkpointRevision)) {
            timelineToken = ++nextTimelineToken;
            timelineSpine = loaded.spine;
            timelineDurationMs = loaded.durationMs;
            timelinePositionMs = 0;
        }
    }

    private boolean hasChapterTimeline() {
        return timelineDurationMs > 0 && (phase == Phase.LOADING || phase == Phase.PLAYING || phase == Phase.PAUSED);
    }

    private void commandSeekChapterTime(long positionMs, boolean tokenMatches) {
        JSONObject decision = requestScrubSeekDecision(positionMs, tokenMatches);
        if (decision == null) {
            return;
        }
        String action = decision.optString("action", "none");
        if ("sentence".equals(action)) {
            seekToSentence(decision.optInt("spine"), decision.optInt("block"),
                decision.optInt("offset"));
            return;
        }
        if ("text".equals(action)) {
            seekTo(decision.optInt("spine"), decision.optInt("block"),
                decision.optInt("offset"), positionRequest, decision.optLong("seek_ms"));
        }
    }

    private void updateSessionState() {
        if (session == null) {
            return;
        }
        int state;
        switch (phase) {
            case LOADING:
                state = PlaybackState.STATE_BUFFERING;
                break;
            case PLAYING:
                state = PlaybackState.STATE_PLAYING;
                break;
            case PAUSED:
                state = PlaybackState.STATE_PAUSED;
                break;
            case ERROR:
                state = PlaybackState.STATE_ERROR;
                break;
            case STOPPED:
            default:
                state = PlaybackState.STATE_STOPPED;
                break;
        }
        long actions = PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE
            | PlaybackState.ACTION_STOP | PlaybackState.ACTION_PLAY_PAUSE;
        if (adjacentChapter(-1) >= 0) {
            actions |= PlaybackState.ACTION_SKIP_TO_PREVIOUS;
        }
        if (adjacentChapter(1) >= 0) {
            actions |= PlaybackState.ACTION_SKIP_TO_NEXT;
        }
        if (hasChapterTimeline()) {
            actions |= PlaybackState.ACTION_SEEK_TO;
        }
        // Do not extrapolate the clock while waiting for bytes or paused.
        session.setPlaybackState(new PlaybackState.Builder()
            .setActions(actions).setState(state, chapterPositionMs(), phase == Phase.PLAYING ? speed : 0f).build());
        session.setActive(phase != Phase.STOPPED && phase != Phase.ERROR);
    }

    private long chapterPositionMs() {
        long retained = hasChapterTimeline() ? timelinePositionMs : PlaybackState.PLAYBACK_POSITION_UNKNOWN;
        if ((phase != Phase.PLAYING && phase != Phase.PAUSED) || isSystem() || chapter == null) {
            return retained;
        }
        if (nextChapterAfterSleep >= 0 && chapter.complete && !chapter.parts.isEmpty()) {
            AudioCues.Part last = chapter.parts.get(chapter.parts.size() - 1);
            return last.t0 + last.durationMs;
        }
        if (player == null || playerPartIndex < 0 || playerPartIndex >= chapter.parts.size()) {
            return phase == Phase.PAUSED && activeLine != null ? targetPackTime() : retained;
        }
        if (!playerPrepared || awaitingSeek) {
            return retained;
        }
        try {
            return currentPartTimeMs(chapter);
        } catch (IllegalStateException error) {
            return retained;
        }
    }

    private long currentPartTimeMs(Chapter loaded) {
        return loaded.parts.get(playerPartIndex).t0 + player.getCurrentPosition();
    }

    private void loadCover(int serial, String name) {
        // Read only an extracted cover in our private cache, never a URI or EPUB resource path.
        if (!name.endsWith(".cover") || name.indexOf('/') >= 0 || name.indexOf('\\') >= 0
                || name.indexOf('\0') >= 0) {
            return;
        }
        submit(() -> {
            if (serial != coverSerial) {
                return;
            }
            Bitmap decoded = decodeCover(new File(new File(root, "covers"), name));
            if (decoded == null) {
                return;
            }
            main.post(() -> {
                if (serial != coverSerial || phase == Phase.STOPPED || phase == Phase.ERROR) {
                    return;
                }
                coverArt = decoded;
                if (chapter != null) {
                    updateMetadata();
                }
            });
        });
    }

    private static Bitmap decodeCover(File cover) {
        if (!cover.isFile() || cover.length() > MAX_COVER_BYTES) {
            return null;
        }
        String path = cover.getPath();
        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inJustDecodeBounds = true;
        BitmapFactory.decodeFile(path, options);
        if (options.outWidth <= 0 || options.outHeight <= 0) {
            return null;
        }
        int edge = Math.max(options.outWidth, options.outHeight);
        options.inSampleSize = 1;
        while ((edge - 1) / options.inSampleSize >= ARTWORK_EDGE) {
            options.inSampleSize *= 2;
        }
        options.inJustDecodeBounds = false;
        return BitmapFactory.decodeFile(path, options);
    }

    private void updateMetadata() {
        if (session == null) {
            return;
        }
        String title = "Folio Reader";
        String subtitle = "Folio";
        long duration = hasChapterTimeline() ? timelineDurationMs : 0;
        if (chapter != null) {
            if (chapter.title != null && !chapter.title.isEmpty()) {
                title = chapter.title;
            }
            subtitle = chapter.mediaLabel;
        } else if (duration > 0 && publishedMetadata != null) {
            // Artwork may arrive while the previous chapter is still seekable.
            title = publishedMetadata.getString(MediaMetadata.METADATA_KEY_TITLE);
            subtitle = publishedMetadata.getString(MediaMetadata.METADATA_KEY_ARTIST);
        }
        if (publishedMetadata != null
                && title.equals(publishedMetadata.getString(MediaMetadata.METADATA_KEY_TITLE))
                && subtitle.equals(publishedMetadata.getString(MediaMetadata.METADATA_KEY_ARTIST))
                && duration == publishedMetadata.getLong(MediaMetadata.METADATA_KEY_DURATION)
                && coverArt == publishedMetadata.getBitmap(MediaMetadata.METADATA_KEY_ART)) {
            return;
        }
        MediaMetadata.Builder builder = new MediaMetadata.Builder()
            .putString(MediaMetadata.METADATA_KEY_TITLE, title)
            .putString(MediaMetadata.METADATA_KEY_ARTIST, subtitle)
            .putString(MediaMetadata.METADATA_KEY_ALBUM, "Folio Reader");
        if (duration > 0) {
            builder.putLong(MediaMetadata.METADATA_KEY_DURATION, duration);
        }
        if (coverArt != null) {
            builder.putBitmap(MediaMetadata.METADATA_KEY_ART, coverArt);
        }
        publishedMetadata = builder.build();
        session.setMetadata(publishedMetadata);
    }

    private String resolvePartPath(String path) {
        if (path.startsWith("file://")) {
            String decoded = Uri.parse(path).getPath();
            if (decoded != null && !decoded.isEmpty()) {
                path = decoded;
            }
        }
        File part = new File(path);
        if (!part.isAbsolute()) {
            part = new File(root, path);
        }
        return part.getAbsolutePath();
    }

    private static String text(JSONObject object, String key, String fallback) {
        if (!object.has(key) || object.isNull(key)) {
            return fallback == null ? "" : fallback;
        }
        String value = object.optString(key, fallback == null ? "" : fallback);
        return value == null ? "" : value;
    }

    private static String normalizeVoice(String value) {
        return value == null || value.isEmpty() ? SYSTEM_VOICE : value;
    }

    private static String message(Throwable error) {
        if (error == null) {
            return "audio error";
        }
        String detail = error.getMessage();
        return detail == null || detail.isEmpty() ? error.getClass().getSimpleName() : detail;
    }

    private static String requestJson(String file, String voice, String server,
                                      int spine, int block, int offset, long seekMs) throws JSONException {
        JSONObject request = new JSONObject();
        request.put("file", file);
        request.put("spine", spine);
        request.put("block", block);
        request.put("offset", offset);
        request.put("voice", voice);
        request.put("server", server);
        if (seekMs >= 0) {
            request.put("seek_ms", seekMs);
        }
        return request.toString();
    }

    private Chapter parseChapter(String raw, int requestedSpine) throws JSONException {
        if (raw == null || raw.trim().isEmpty()) {
            throw new JSONException("empty chapter response");
        }
        JSONObject object = new JSONObject(raw);
        String error = text(object, "error", "");
        String title = text(object, "title", "");
        String chapterTitle = text(object, "chapter_title", "");
        String lang = text(object, "lang", "en");
        String revision = text(object, "revision", "");
        int spine = object.optInt("spine", requestedSpine);
        int chapterCount = object.optInt("chapter_count", spine + 1);
        long bookWeight = optLong(object, "book_weight", 0);
        long durationMs = optLong(object, "duration_ms", 0);
        // Android's SeekBar range is int-sized; don't advertise a truncated timeline.
        if (durationMs < 0 || durationMs > Integer.MAX_VALUE) {
            durationMs = 0;
        }
        boolean complete = object.optBoolean("complete", false);
        long afterMs = optLong(object, "after_ms", 0);
        List<AudioCues.Line> lines = new ArrayList<>();
        JSONArray lineArray = object.optJSONArray("lines");
        if (lineArray != null) {
            for (int index = 0; index < lineArray.length(); index++) {
                JSONObject item = lineArray.optJSONObject(index);
                if (item == null) {
                    continue;
                }
                int block = Math.max(0, item.optInt("block", 0));
                int start = Math.max(0, item.optInt("start", 0));
                int end = Math.max(start, item.optInt("end", start));
                float progress = (float) item.optDouble("progress", 0.0);
                String lineText = item.has("text") && !item.isNull("text")
                    ? item.optString("text", "") : null;
                long t0 = optLong(item, "t0", -1);
                long t1 = optLong(item, "t1", -1);
                long lineAfter = optLong(item, "after_ms", 0);
                lines.add(new AudioCues.Line(block, start, end, progress, lineText,
                    t0, t1, lineAfter));
            }
        }
        List<AudioCues.Word> words = new ArrayList<>();
        JSONArray wordArray = object.optJSONArray("words");
        if (wordArray != null) {
            for (int index = 0; index < wordArray.length(); index++) {
                JSONArray item = wordArray.optJSONArray(index);
                if (item == null || item.length() < 5) {
                    continue;
                }
                int block = Math.max(0, item.optInt(0, 0));
                int start = Math.max(0, item.optInt(1, 0));
                int end = Math.max(start, item.optInt(2, start));
                long t0 = item.optLong(3, 0);
                long t1 = Math.max(t0, item.optLong(4, t0));
                words.add(new AudioCues.Word(block, start, end, t0, t1));
            }
        }
        List<AudioCues.Part> parts = new ArrayList<>();
        JSONArray partArray = object.optJSONArray("parts");
        if (partArray != null) {
            for (int index = 0; index < partArray.length(); index++) {
                JSONObject item = partArray.optJSONObject(index);
                if (item == null) {
                    continue;
                }
                String path = text(item, "path", "");
                if (path.isEmpty()) {
                    continue;
                }
                long t0 = optLong(item, "t0", 0);
                long duration = Math.max(0, optLong(item, "duration_ms", 0));
                parts.add(new AudioCues.Part(path, t0, duration));
            }
        }
        JSONObject earlier = object.optJSONObject("previous_sentence");
        Anchor previous = earlier == null ? null
            : new Anchor(spine, earlier.getInt("block"), earlier.getInt("offset"));
        JSONObject sought = object.optJSONObject("seek_target");
        Anchor seek = sought == null ? null : new Anchor(spine, sought.getInt("block"), sought.getInt("offset"));
        return new Chapter(title, chapterTitle, lang, revision, error, object.optBoolean("transport_interrupted"),
            spine, chapterCount, bookWeight, durationMs, complete, afterMs, lines, previous, seek, words, parts);
    }

    private static long optLong(JSONObject object, String key, long fallback) {
        if (!object.has(key) || object.isNull(key)) {
            return fallback;
        }
        return object.optLong(key, fallback);
    }

    // A retired request or a cache-only miss returns null.
    static native String nativeChapter(String root, String requestJson, boolean cacheOnly,
                                       boolean voiceSwitch, long generation);

    static native void nativeRetireChapter(boolean voiceSwitch, long generation);

    static native void nativeCheckpoint(String root, String file, String revision,
                                        int spine, int block, int offset,
                                        float progress, long updated);

    static native void nativeListeningEvent(String json);
    static native String nativeFocusDecision(String request);
    static native String nativeRouteDecision(String request);
    static native String nativeSleepDecision(String request);
    static native String nativeSeekDecision(String request);
    static native String nativeVoiceDecision(String request);
    static native String nativeRolloverDecision(String request);
    static native String nativeMediaDecision(String request);
    static native String nativeBufferDecision(String request);
}

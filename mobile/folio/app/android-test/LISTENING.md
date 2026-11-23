# Android read/listen handoff

Use an isolated emulator or a test phone with no personal library. This check
uses original fixture text and a local Opus voice, not a production catalog.
Build `folio-audio` and make an EPUB and its matching pack (requires Python,
eSpeak NG and ffmpeg):

```sh
scratch=$(mktemp -d)
CARGO_TARGET_DIR="$scratch/target" \
  cargo build --locked --manifest-path mobile/folio/engine/Cargo.toml --bin folio-audio
python3 mobile/folio/app/android-test/lantern_fixture.py \
  "$scratch/FolioAcceptance" "$scratch/target/debug/folio-audio"
```

Copy the generated `FolioAcceptance/` directory into the test device's
Documents folder. The EPUB has two chapters: *First lantern* (about seven
seconds in the fixture voice) and *Harbor lights* (many pages). The generator
validates its timed Opus pack against that exact EPUB.

Tap the center of the page or **Controls** beside the page count before
choosing **Listen**, **Contents**, or **Display** in these steps.

1. Add `FolioAcceptance` as a sync folder in Folio's Settings. Open **Lantern
   Passage**, then **Listen → Import audio from sync folder**, and select the
   fixture voice. The voice chooser should report an imported pack. For a direct SAF check, choose
   **Import local audio pack** and pick the `lantern` directory instead.
2. Put the device in airplane mode and turn Wi-Fi off. Pick the imported
   voice. Jump to *First lantern*, choose **Listen → Tap a sentence to listen**,
   and tap the second sentence (starts “We are walking”). Start there, not at
   “The first lantern is green.” Lock the screen as soon as playback starts.
3. Let audio advance into *Harbor lights*. Pause without reopening Folio:
   use the Android media notification/lock-screen controls or, on an emulator,
   `timeout 8 adb -s "$serial" shell cmd media_session dispatch pause`. Record
   that the device is still asleep and Folio's media session reports `PAUSED`.
   On a disposable rooted AVD, read Folio's `files/library.json` after pausing:
   `Lantern.epub` must have `locator.spine == 1`. Periodic writes while playing
   are throttled; a pause saves immediately. Don't use an old periodic
   checkpoint alone to decide whether a chapter turn occurred.
4. Wake the device. From the shelf, tap the book title on Folio's Android
   media card. This should open the paused passage without seeking or
   restarting playback. Open the listening panel and choose **Read here**. Open
   **Display** and increase **Text size** with **+** until the page count
   changes. The reading page must contain the paused sentence, and the saved
   `(spine, block, offset)` must not change.
   Reopen the book and check the same sentence. **Listen here** should resume
   audio at that anchor.
5. Repeat from *First lantern* with **Android voice · on device**. Install an
   offline English voice in Android settings before disconnecting. For an
   emulator with no downloaded Google voice, eSpeak NG for Android is a
   separate test-only speech engine. Select it in system settings and run its
   **Install voice data** activity before the test. It is not bundled by Folio.

With **Sync text and audio** on, use a long sentence split across two pages
and turn forward once without audio to record the continuation's byte locator.
Return to the first page, start the Android voice, pause, and turn forward
again. The continuation must stay in view at the same byte and progress while
the media session remains paused. Resume and pause again before the sentence
ends; the checkpoint must not move back to the first page. A voice that does
not report word ranges highlights the spoken text chunk instead of each word.

For an imported recording with sparse word timing, put the three *First
lantern* sentences in one Opus part. Add word cues in the first and third
sentences only. Pause inside a timed word, then resume and pause during the
second sentence. The highlight should cover the whole second sentence and the
saved byte should be its start, not the previous word. Resume to a timed word
in the third sentence; both the highlight and the saved byte should follow
that word again. Check the pause times against the manifest and keep the
device offline throughout.

To check checkpoint freshness, add word timings throughout the first few
sentences of *Harbor lights* and play the cached multipart pack at 2×. Send
Play and Pause to `cmd media_session monitor FolioListen` with varying short
delays. For pauses that land in a later word of the same part, compare the
`PAUSED` position in `dumpsys media_session` to the manifest's chapter-relative
word times. The highlight and `locator.position.offset` in `files/library.json`
must use the word at the paused time, not the last word seen while playing.
Include a part with nonzero `t0`; Resume should continue from the paused
clock without seeking back to the checkpoint byte.

In **Listen**, pause in *First lantern* and use **Next chapter**. Folio should
highlight the first cue of *Harbor lights* without resuming. Confirm the saved
locator is in the second chapter and **Next chapter** is now disabled. Resume,
then use **Previous chapter**; narration and the highlight should return to
*First lantern* without pausing. **Previous chapter** is disabled there.
Android's media card shows the narrated chapter under the book title. Use
its next/previous controls while paused: the subtitle and saved locator
should change together without resuming. An unnamed spine item shows
**Chapter N of M** instead of borrowing a nearby heading.

With the multipart Opus fixture (`--part-ms 1000`), pause near the start of
*First lantern* and drag the Android media card's timeline into a later
part. It should show the full chapter duration, land at that sentence's cue
and save its locator while staying paused. Scrub back, resume, and confirm it
plays from the selected sentence. The timeline must not be seekable with
**Android voice** or a generation prefix.

With a complete streamed chapter, hold the next Opus part on the fixture
server. In Android Quick Settings the seek bar should stay enabled at the
part boundary and show the full chapter duration. Pause, then drag the
slider to a cue in a cached part before delivering the held reply. Check
that the rendered thumb, media position, and saved locator settle at the
selected cue while the reply is still held, and stay put when it arrives.
Repeat with the target part absent from the cache: it should be fetched by
the chapter worker before the superseded response is released. Require the
old foreground connection to close, the new cue to settle while paused,
and the background prefetch to finish without changing that cue. Repeat
with the old response held after only a prefix of its Opus body. While a
seek to an uncached target is itself held, a newer scrub to cached audio
should settle without waiting for it.

With the second part of *Harbor lights* missing, pause in the first cue and
tap **Next sentence**. Hold the response: **Listen** should show
**Preparing audio…** and still offer **Resume**, with the clock and saved
position unchanged. Tap **Resume**, then **Pause** before releasing the part.
Delivery should save the selected cue and keep playback paused. Disconnect
the fixture and verify that **Resume** plays from the cached cue.

With only the scrub's destination missing, send the full Content-Length for
that part but close the first response after a short prefix. Keep the second
response held: the session should stay paused at the last confirmed time,
with no saved-position change. Deliver the complete part and check that
the slider and locator settle at the selected cue. Disconnect the fixture
and resume from that cue. With two truncated responses, verify that the
paused chapter clock and saved locator stay at the last confirmed cue. In
**Listen**, tap **Retry seek** after restoring the server: the original
target should settle while still paused. A new scrub supersedes the failed
seek. A full part with the wrong checksum is still rejected, not offered as
an interrupted seek. No failed request should publish a damaged cache file.

Let playback reach an uncached part on its own. Truncate the prefetch, the
foreground download and its automatic retry. **Listen** and the shelf should
keep the session paused at the last spoken passage and offer **Resume**. For
same-chapter rollover, the time slider stays at the part boundary; at a
chapter turn, the old chapter stays visible until the new audio is ready.
Tap **Resume**, hold the response, and pause through Android media controls.
On delivery the new part should be ready, still paused, with the saved
locator and timestamp unchanged. Remove the fixture connection and resume:
only playing the received part should advance the saved cue. Run both a
same-chapter rollover and the turn from *First lantern* to *Harbor lights*.

With a complete timed pack, hold the opening part of *Harbor lights* and
pause at the chapter turn. **Chapter time** should still show the end of
*First lantern*, and the Android media session should still advertise seeking.
Scrub back to a cached cue in *First lantern*. It should settle and save
while paused, before the held reply is released. The obsolete foreground
request should close, and a late warming response must not change the cue.

Repeat with both chapters the same duration. Start dragging the old slider,
then deliver the opening part of *Harbor lights* before lifting your finger.
The preview should clear and the new chapter should stay paused at its first
cue. Lifting your finger must not move its clock or change the saved position.
Disconnect the fixture and resume: only playback should save the new chapter.

Also remove the only loopback link before the timed seek or part rollover.
Verify the device gets connection refused, not a truncated HTTP reply.
The session should stay paused, and reconnecting alone must not move the
saved position. **Retry seek** should settle at the intended cue without
playing; **Resume** should play the missing continuation. An HTTP refusal,
invalid pack, or local storage error must still surface as an error.

With audio paused in *First lantern*, leave the opening part of *Harbor
lights* uncached and disconnect the fixture. Jump to it using the Android
media card's **Next track**, then repeat with Folio's **Contents** and
**Sync text and audio** enabled. The media clock, chapter, and saved locator
must still refer to *First lantern*. A Contents jump should leave the
selected text visible, without marking it as heard. Restore the connection
and use **Listen → Retry seek**; only successful delivery should save the
first cue in *Harbor lights*, still paused. A newer seek replaces the failed
request, even when neither chapter has a complete timeline.

Repeat an uncached chapter jump with an alternate voice already imported.
Choose it in **Listen** while the original part is held, then in a separate
run after a disconnected jump offers **Retry seek**. The active narrator and
paused chapter clock must still describe the last confirmed cue. Listen should
say the switch follows the seek and keep **Retry seek** available after failure.
Reconnect and retry if needed, then deliver the original part. The selected
chapter and saved cue should settle before the alternate voice takes over, still
paused. Disconnect again and verify **Resume** plays the new voice at that cue.

Repeat the linked Contents jump with the requested Opus part held on the
server. Tap **Listen → Read here** before delivery. Unlike **Pause**, this
abandons an unfinished seek: the fetch closes, the reader returns to the
last confirmed passage, and the saved locator and timestamp stay unchanged.
Remove the fixture connection and tap **Listen here**; the cached original
cue should play. **Read here** during settled playback still pauses it.

With narration paused partway into a sentence, choose a second voice whose
first requested part is held on the fixture server. The Listen deck should
still name the active narrator, with **Preparing** naming the selected voice
separately. Release the part while paused: the deck should name the new
narrator and drop **Preparing**, without resuming or saving a new text cue.
Remove the fixture link and verify explicit Play resumes the prepared voice.
Repeat and reselect the original voice before delivery. The obsolete fetch
should close and **Preparing** should disappear without replacing the paused
narrator, media time, or saved checkpoint. If preparation fails instead, the
deck should show the failure and stay paused with the original narrator.

Repeat with word cues in both voices. In the first *Harbor lights* sentence,
the UTF-8 range for “lantern” is `[0, 10, 17]` (block, start, end). Give that
word different times in the two maps and pause with it highlighted. After
the switch, the paused clock should show the new voice's word time and the
reader should still highlight just “lantern,” with the same saved checkpoint.
Explicit Play should start at the displayed cue. Repeat with no word map in
the new voice, then with a cue only for a later word in the same sentence.
Both the highlight and clock should fall back to the sentence without
changing the saved checkpoint or jumping to that later word.

For a partial narration pack, omit the first recorded sentence of *Harbor
lights*. Pause the original voice in that sentence and select the partial
pack. **Could not switch voice** should replace **Preparing** without moving
the paused clock or saved cue. **Resume** should play the original sentence.
Pause again, choose **Next sentence**, and reselect the partial voice there:
it should take over while paused because it covers that sentence.

Give the original and alternate voices different speeds (for example 0.65×
and 1.50×). Hold the alternate part again and resume while it is held. The
original voice should still play at 0.65×. Pause, adjust the selected
alternate to 1.60× before releasing the part, then let the switch finish.
The new voice should stay paused and start at 1.60× on the next Play.

Leave the alternate's first part held while the original voice reaches the
next part of *Harbor lights*. With that next part already on the device,
playback should advance past its boundary at the original speed before the
server releases any replacement audio. Pause in the second part and release
the gate. The alternate should prepare the new cue, not rewind to the first
part; it should stay paused and leave the saved position unchanged.

Repeat with the opposite delivery order. In the first cue of *Harbor lights*,
resume the original voice, release the held part, and verify its cached digest
while the original is still playing. Press **Pause** before that cue ends.
The already prepared voice should take over immediately while paused, clearing
**Preparing** at the same text cue. Its chapter clock can snap back to the
cue's start. Remove the fixture link and verify that the new narrator does not
play until explicit **Resume**, then plays at its own speed.

Repeat using **Listen → Chapter time**. With the audio paused, hold a drag
over the same cue in a different part. **Jump to** should preview the time
without moving the media clock or changing the saved locator and timestamp.
Cancel once, then drag and release: only release should seek and save the
cue, with no playback restart. Resume and check elapsed time advances in
Listen. The track is separate from the reader's book progress bar.

Hold a drag while *First lantern* plays past an Opus part boundary. **Jump to**
should stay visible, and releasing should seek while playback continues. Now
hold another drag and skip to *Harbor lights* from Android's media controls.
The old drag must cancel; releasing it must not seek in the new chapter.

With an EPUB that has a cover, check for its artwork on the Android media
card. Skip a chapter and confirm the cover stays the same. Start a different
book without a cover without stopping the service first; the card must show
the new title without the old artwork.

With **Sync text and audio** off, pause narration in *First lantern* and
turn to *Harbor lights* in the reader. **Listen** should still show
**Chapter 1 of 2 · First lantern**. Use **Next chapter** and check that it
now shows **Chapter 2 of 2 · Harbor lights**, with playback still paused.

To check **Restart sentence**, pause partway through a timed sentence and
tap it in **Listen**. The media position should return to that cue's start,
not the chapter start, and stay paused. While playing, the same action
should restart the current sentence without pausing. Repeat with a first
word that shares the sentence's opening byte but starts 500 ms later in
the recording. **Restart sentence** must land at the sentence timestamp,
not the word timestamp, and **Resume** must start there. Check the same
distinction for **Previous sentence**, chapter skips, and **Chapter time**
scrubs within and across parts. **Listen here** from a saved mid-sentence
word should still start at that word's timestamp.

Repeat **Restart sentence** with **Android voice** starting
inside a sentence: the saved byte should move to the beginning of that
sentence, not just to the beginning of the spoken chunk.

For **Next sentence**, pause in *First lantern* with the multipart pack and
tap **Next sentence**. The paused media position and saved locator should
match the next cue, even when it is in another Opus part. Resume in the final
sentence of *First lantern* and tap **Next sentence** while playing: playback
should continue from the first cue of *Harbor lights*. At the last sentence
of the book, **Next sentence** is disabled and a tap must not move the
checkpoint or stop narration. Repeat a same-chapter skip with Android voice.

For **Previous sentence**, use `--part-ms 1000`, pause on the third sentence
of *First lantern*, and go back to the second. The media position and saved
locator should match that cue in the earlier part, and playback should stay
paused. The first cue disables **Previous sentence** in every chapter.
Repeat with **Android voice**, checking the preceding sentence's saved byte.

To check the shelf player, start narration in *Harbor lights*, then return
to the library. The strip at the bottom should name **Lantern Passage** even
if **Unread** hides its cover. Use the strip to pause and resume, then pause
again and choose **Open book**. It should show the spoken passage without
changing the paused media position or saved locator. Check the strip on both
the cover and the inner display. Stop from **Listen** and return to the shelf;
the strip should be gone.

To check Pause during buffering, serve the Lantern fixture from a local
test server and hold the response for the second part of *Harbor lights*
(including any prefetch). Keep the first part available. Start listening and
return to the shelf. Once it shows **Preparing audio…**, tap **Pause**, then
**Resume**, then **Pause** while the part is still held. Repeat with the final
Pause in **Listen**. While still paused with the download held, select
**15 min**. The timer selection should change without replacing **Resume**
with **Pause** or changing the paused media clock, saved locator, or timestamp.
Tap **Resume** and then **Pause** before delivery.

Release the part: the media session must stay paused at
the second part's start, and the saved position must not advance until you
resume. Disconnect the fixture server, then resume from the shelf and verify
playback advances using the cached bytes.

Repeat the held-part test with Android media toggle events. On the guarded
emulator, confirm `FolioListen` is the media button session and use
`cmd media_session dispatch play-pause` (then repeat with `headsethook`),
not the monitor's separate `play` and `pause` commands. Check that a key
press pauses audible playback and the next resumes. While the next part is
held, three presses should give **Paused → Buffering → Paused** at the same
part boundary. On delivery, the session must stay paused and the saved cue
and timestamp must remain unchanged. Disconnect the fixture, then confirm
one more press plays the delivered part offline.

While a continuation is held, chapter navigation must still work. Check the
media card's **Previous** and **Next** while the audio is buffering: both
should be enabled. Repeat **Previous** from *Harbor lights*, paused at its
part boundary, with `cmd media_session dispatch previous`. *First lantern*
should settle paused at its first cue, and the obsolete part request should
close. Repeat **Next** from *First lantern* while its second part is held:
*Harbor lights* should start at its first cue. Release the held part
afterwards; it may fill the cache, but the media state, saved cue and
timestamp must not change. Remove the fixture link and resume: the new
chapter should play offline. The same skip should work from **Listen**
without waiting for the part.

To check an explicit Pause during an interruption, play the local Opus pack
and have a foreground test activity request `AUDIOFOCUS_GAIN_TRANSIENT`
through `AudioManager`. Require `LOSS_TRANSIENT` for Folio in `dumpsys audio`
and `PAUSED` in `FolioListen`. Abandon the test request; Folio should resume
without a command. Repeat the interruption, but send `pause`, then `q`, to
`cmd media_session monitor FolioListen` before releasing focus. Folio should
drop its focus request and stay paused at the same media time and saved
locator (including its timestamp). Explicit Play should still resume.

Repeat with `AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK` and
`USAGE_ASSISTANCE_NAVIGATION_GUIDANCE`. Require `LOSS_TRANSIENT_CAN_DUCK`
in the focus stack. Timed narration should pause, not keep advancing at a
lower volume. Hold the request for longer than a sentence, verify the media
time and checkpoint are unchanged, then check both focus-return cases above.

To check speaker fallback, play the local pack through a Bluetooth A2DP
headset and put the display to sleep. Disconnect the headset. Verify the
active output changed from A2DP to the speaker in `dumpsys media.audio_policy`
and Android emitted `ACTION_AUDIO_BECOMING_NOISY` in `dumpsys audio`. Require
`FolioListen` to pause at the current passage without waking the display.
The media time and saved locator should stay put until explicit Play.

For **Listen → Sleep timer → End of chapter**, generate the fixture with
`--part-ms 1000` to split *First lantern* into several audio parts. Select the
timer while paused in *First lantern*, resume, and turn the screen off.
Playback should continue across parts of the same chapter. At the chapter
boundary the media session must pause and save the last spoken passage, not
chapter two. Wake and confirm the timer shows **Off**. Resume from the media
controls and require *Harbor lights* to start without replaying chapter one.

Repeat with word timings in the final sentence and a short last word cue
that ends at the sentence's end. At 2×, the last playback tick can miss that
word. At the automatic pause, the saved byte and highlight must name the last
word, including when the last part has trailing silence. The media clock must
still show the full chapter duration; Resume must still start chapter two.

Repeat with a second voice that covers only the first sentence of *First
lantern*, but all of *Harbor lights*. Hold its first part while the timer
pauses the original voice. The old request should close and the replacement
should request the opening of *Harbor lights*. Release only that part. The
Listen deck should still show the original narrator and **Paused at chapter
end**, with **Switching to … on resume**. The media clock and saved checkpoint
must stay unchanged. Disconnect the fixture and explicitly resume: the next
chapter should start in the replacement voice at its own speed. Repeat by
choosing the replacement only after the timer pauses; it should never request
audio for *First lantern* in that case.

Capture the installed APK hash, media-session and power state at pause, saved
locator before/after reflow, and screenshots of the resumed reading page.
The emulator proves the state and playback path, not speaker output quality,
headphone media buttons, hinge behavior, or physical-device battery use.

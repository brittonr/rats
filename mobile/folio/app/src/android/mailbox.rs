//! Consolidated JNI <-> Reader event-loop mailbox and audio reply ring buffer.

use std::collections::VecDeque;
use std::sync::Mutex;
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::Message;
#[cfg(target_os = "android")]
use iced_winit::graphics::Viewport;
#[cfg(target_os = "android")]
use winit::event_loop::EventLoopProxy;

/// Maximum queued audio worker replies retained by [`AndroidBridgeMailbox`]
/// before oldest entries are evicted to bound memory.
const MAX_AUDIO_REPLIES: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WindowFold {
    width: i32,
    height: i32,
    vertical: bool,
    start: i32,
    end: i32,
}

impl WindowFold {
    /// Validates and constructs a hinge/fold geometry from Android metrics.
    pub(crate) fn from_metrics(
        width: i32,
        height: i32,
        vertical: bool,
        start: i32,
        end: i32,
    ) -> Option<Self> {
        let limit = if vertical { width } else { height };
        (width > 0 && height > 0 && start > 0 && end >= start && end < limit).then_some(Self {
            width,
            height,
            vertical,
            start,
            end,
        })
    }
}

struct AudioUpdates {
    serial: u64,
    current: Option<crate::listening::Event>,
    replies: VecDeque<Message>,
}

impl AudioUpdates {
    const fn new() -> Self {
        Self {
            serial: 0,
            current: None,
            replies: VecDeque::new(),
        }
    }
}

struct BridgeState {
    imported: Option<String>,
    back_requested: bool,
    can_back: bool,
    can_volume: bool,
    keep_awake: bool,
    volume_request: i32,
    night_mode: Option<bool>,
    fold_angle: Option<f32>,
    window_fold: Option<WindowFold>,
    text_result: Option<(String, String)>,
    animations_enabled: bool,
    audio: AudioUpdates,
}

impl BridgeState {
    const fn new() -> Self {
        Self {
            imported: None,
            back_requested: false,
            can_back: false,
            can_volume: false,
            keep_awake: false,
            volume_request: 0,
            night_mode: None,
            fold_angle: None,
            window_fold: None,
            text_result: None,
            animations_enabled: true,
            audio: AudioUpdates::new(),
        }
    }
}

/// Single cohesive mailbox consolidating all JNI <-> Reader event-loop slots.
///
/// Replaces the 13 scattered `static Mutex`/`Atomic*` globals with latest-wins
/// slots, a bounded audio-reply ring buffer, and out-of-lock event-loop wakeups.
pub(crate) struct AndroidBridgeMailbox {
    state: Mutex<BridgeState>,
    #[cfg(target_os = "android")]
    wake_proxy: Mutex<Option<EventLoopProxy<()>>>,
    #[cfg(target_os = "android")]
    playback_lane: crate::pack_client::RequestLane,
    #[cfg(target_os = "android")]
    voice_switch_lane: crate::pack_client::RequestLane,
    #[cfg(test)]
    wake_count: AtomicUsize,
}

impl AndroidBridgeMailbox {
    pub(crate) const fn new() -> Self {
        Self {
            state: Mutex::new(BridgeState::new()),
            #[cfg(target_os = "android")]
            wake_proxy: Mutex::new(None),
            #[cfg(target_os = "android")]
            playback_lane: crate::pack_client::RequestLane::new(),
            #[cfg(target_os = "android")]
            voice_switch_lane: crate::pack_client::RequestLane::new(),
            #[cfg(test)]
            wake_count: AtomicUsize::new(0),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BridgeState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[cfg(target_os = "android")]
    pub(crate) fn set_wake_proxy(&self, proxy: EventLoopProxy<()>) {
        if let Ok(mut slot) = self.wake_proxy.lock() {
            *slot = Some(proxy);
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn audio_request_lane(&self, voice_switch: bool) -> &crate::pack_client::RequestLane {
        if voice_switch {
            &self.voice_switch_lane
        } else {
            &self.playback_lane
        }
    }

    pub(crate) fn wake_reader(&self) {
        #[cfg(target_os = "android")]
        if let Ok(proxy) = self.wake_proxy.lock()
            && let Some(proxy) = proxy.as_ref()
        {
            let _ = proxy.send_event(());
        }
        #[cfg(test)]
        self.wake_count.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn push_audio_result(&self, message: Message) {
        {
            let mut state = self.lock();
            if state.audio.replies.len() >= MAX_AUDIO_REPLIES {
                state.audio.replies.pop_front();
            }
            state.audio.replies.push_back(message);
        }
        self.wake_reader();
    }

    pub(crate) fn publish_listening_event(&self, event: crate::listening::Event) -> bool {
        let changed = {
            let mut state = self.lock();
            if state.audio.current.as_ref() == Some(&event) {
                false
            } else {
                state.audio.serial = state.audio.serial.wrapping_add(1);
                state.audio.current = Some(event);
                true
            }
        };
        if changed {
            self.wake_reader();
        }
        changed
    }

    pub(crate) fn poll_audio(
        &self,
        last_serial: &mut u64,
    ) -> (Option<crate::listening::Event>, Vec<Message>) {
        let mut state = self.lock();
        let event = if *last_serial != state.audio.serial {
            *last_serial = state.audio.serial;
            state.audio.current.clone()
        } else {
            None
        };
        let replies = state.audio.replies.drain(..).collect();
        (event, replies)
    }

    pub(crate) fn set_imported(&self, name: String) {
        self.lock().imported = Some(name);
    }

    pub(crate) fn take_imported(&self) -> Option<String> {
        self.lock().imported.take()
    }

    pub(crate) fn set_text_result(&self, id: String, text: String) {
        self.lock().text_result = Some((id, text));
        self.wake_reader();
    }

    pub(crate) fn take_text_result(&self) -> Option<(String, String)> {
        self.lock().text_result.take()
    }

    pub(crate) fn set_night_mode(&self, dark: bool) {
        self.lock().night_mode = Some(dark);
    }

    pub(crate) fn night_mode(&self) -> Option<bool> {
        self.lock().night_mode
    }

    pub(crate) fn set_animations_enabled(&self, enabled: bool) -> bool {
        let changed = {
            let mut state = self.lock();
            let prev = state.animations_enabled;
            state.animations_enabled = enabled;
            prev != enabled
        };
        if changed {
            self.wake_reader();
        }
        changed
    }

    pub(crate) fn animations_enabled(&self) -> bool {
        self.lock().animations_enabled
    }

    pub(crate) fn set_fold_angle(&self, degrees: f32) {
        self.lock().fold_angle = (degrees >= 0.0).then_some(degrees);
    }

    pub(crate) fn fold_angle(&self) -> Option<f32> {
        self.lock().fold_angle
    }

    pub(crate) fn set_window_fold(&self, fold: Option<WindowFold>) -> bool {
        let changed = {
            let mut state = self.lock();
            std::mem::replace(&mut state.window_fold, fold) != fold
        };
        if changed {
            self.wake_reader();
        }
        changed
    }

    pub(crate) fn window_fold(&self) -> Option<WindowFold> {
        self.lock().window_fold
    }

    pub(crate) fn set_can_volume(&self, enabled: bool) {
        self.lock().can_volume = enabled;
    }

    pub(crate) fn request_volume(&self, up: bool) -> bool {
        let mut state = self.lock();
        if !state.can_volume {
            return false;
        }
        state.volume_request = if up { 1 } else { -1 };
        true
    }

    pub(crate) fn take_volume_request(&self) -> i32 {
        let mut state = self.lock();
        std::mem::replace(&mut state.volume_request, 0)
    }

    pub(crate) fn swap_can_back(&self, owns_back: bool) -> bool {
        let mut state = self.lock();
        std::mem::replace(&mut state.can_back, owns_back)
    }

    pub(crate) fn request_back(&self) -> bool {
        let accepted = {
            let mut state = self.lock();
            if !state.can_back {
                false
            } else {
                state.back_requested = true;
                true
            }
        };
        if accepted {
            self.wake_reader();
        }
        accepted
    }

    pub(crate) fn take_back_requested(&self) -> bool {
        let mut state = self.lock();
        std::mem::replace(&mut state.back_requested, false)
    }

    pub(crate) fn swap_keep_awake(&self, keep: bool) -> bool {
        let mut state = self.lock();
        std::mem::replace(&mut state.keep_awake, keep)
    }

    #[cfg(test)]
    fn wake_count(&self) -> usize {
        self.wake_count.load(Ordering::Relaxed)
    }
}

#[cfg(target_os = "android")]
pub(super) static BRIDGE: AndroidBridgeMailbox = AndroidBridgeMailbox::new();

#[cfg(target_os = "android")]
pub(crate) fn wake_reader() {
    BRIDGE.wake_reader();
}

#[cfg(target_os = "android")]
pub(crate) fn audio_result(message: Message) {
    BRIDGE.push_audio_result(message);
}

#[cfg(target_os = "android")]
pub(super) fn fold_for(viewport: &Viewport) -> Option<ratcore::posture_layout::FoldFacts> {
    let fold = BRIDGE.window_fold()?;
    let size = viewport.physical_size();
    // The window and the OEM fold callback can arrive in either order.
    if size.width as i32 != fold.width || size.height as i32 != fold.height {
        return None;
    }
    let scale = viewport.scale_factor();
    let (start, end) = (fold.start as f32 / scale, fold.end as f32 / scale);
    if fold.vertical {
        ratcore::posture_layout::FoldFacts::vertical(start, end).ok()
    } else {
        ratcore::posture_layout::FoldFacts::tabletop(start, end).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::{AndroidBridgeMailbox, MAX_AUDIO_REPLIES, WindowFold};
    use crate::Message;
    use crate::listening::{Event, Playback};

    #[test]
    fn mailbox_consolidates_latest_wins_slots_and_wakes_only_on_meaningful_changes() {
        let mailbox = AndroidBridgeMailbox::new();

        // Imported & text result are latest-wins one-shot slots.
        mailbox.set_imported("first.epub".into());
        mailbox.set_imported("second.epub".into());
        assert_eq!(mailbox.take_imported(), Some("second.epub".into()));
        assert_eq!(mailbox.take_imported(), None);

        let before = mailbox.wake_count();
        mailbox.set_text_result("search".into(), "old".into());
        mailbox.set_text_result("search".into(), "new".into());
        assert_eq!(mailbox.wake_count(), before + 2);
        assert_eq!(
            mailbox.take_text_result(),
            Some(("search".into(), "new".into()))
        );
        assert_eq!(mailbox.take_text_result(), None);

        // Night mode and fold angle are latest-wins.
        assert_eq!(mailbox.night_mode(), None);
        mailbox.set_night_mode(true);
        assert_eq!(mailbox.night_mode(), Some(true));
        mailbox.set_fold_angle(-1.0);
        assert_eq!(mailbox.fold_angle(), None);
        mailbox.set_fold_angle(135.0);
        assert_eq!(mailbox.fold_angle(), Some(135.0));

        // Animations enabled & window fold wake only when value changes.
        assert!(mailbox.animations_enabled());
        let before = mailbox.wake_count();
        assert!(!mailbox.set_animations_enabled(true));
        assert_eq!(mailbox.wake_count(), before);
        assert!(mailbox.set_animations_enabled(false));
        assert_eq!(mailbox.wake_count(), before + 1);
        assert!(!mailbox.animations_enabled());

        let fold = WindowFold::from_metrics(2000, 1800, true, 990, 1010).expect("valid fold");
        assert!(WindowFold::from_metrics(2000, 1800, true, 0, 100).is_none());
        let before = mailbox.wake_count();
        assert!(mailbox.set_window_fold(Some(fold)));
        assert!(!mailbox.set_window_fold(Some(fold)));
        assert_eq!(mailbox.wake_count(), before + 1);
        assert_eq!(mailbox.window_fold(), Some(fold));

        // Back, volume, and keep-awake flags gate requests cleanly.
        assert!(!mailbox.request_back());
        assert!(!mailbox.take_back_requested());
        assert!(!mailbox.swap_can_back(true));
        assert!(mailbox.request_back());
        assert!(mailbox.take_back_requested());
        assert!(!mailbox.take_back_requested());

        assert!(!mailbox.request_volume(true));
        mailbox.set_can_volume(true);
        assert!(mailbox.request_volume(true));
        assert!(mailbox.request_volume(false));
        assert_eq!(mailbox.take_volume_request(), -1);
        assert_eq!(mailbox.take_volume_request(), 0);

        assert!(!mailbox.swap_keep_awake(true));
        assert!(mailbox.swap_keep_awake(true));
    }

    #[test]
    fn mailbox_dedupes_listening_events_and_bounds_audio_reply_queue() {
        let mailbox = AndroidBridgeMailbox::new();
        let mut serial = 0;

        let event = Event {
            state: Playback::Playing,
            file: "sample.epub".into(),
            ..Event::default()
        };
        let before = mailbox.wake_count();
        assert!(mailbox.publish_listening_event(event.clone()));
        // Duplicate listening event does not bump serial or wake again.
        assert!(!mailbox.publish_listening_event(event.clone()));
        assert_eq!(mailbox.wake_count(), before + 1);

        let (polled, replies) = mailbox.poll_audio(&mut serial);
        assert_eq!(polled, Some(event));
        assert!(replies.is_empty());
        assert_eq!(serial, 1);
        assert_eq!(mailbox.poll_audio(&mut serial).0, None);

        // Overflowing the bounded reply queue evicts oldest entries while keeping latest.
        for idx in 0..(MAX_AUDIO_REPLIES + 10) {
            mailbox.push_audio_result(Message::Open(format!("book-{idx}.epub")));
        }
        let (_, drained) = mailbox.poll_audio(&mut serial);
        assert_eq!(drained.len(), MAX_AUDIO_REPLIES);
        assert!(matches!(&drained[0], Message::Open(name) if name == "book-10.epub"));
        assert!(
            matches!(drained.last(), Some(Message::Open(name)) if name == &format!("book-{}.epub", MAX_AUDIO_REPLIES + 9))
        );
    }
}

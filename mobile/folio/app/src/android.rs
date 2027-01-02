#[cfg(target_os = "android")]
use std::borrow::Cow;
use std::collections::VecDeque;
#[cfg(target_os = "android")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "android")]
use std::sync::Arc;
use std::sync::Mutex;
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::Message;
#[cfg(target_os = "android")]
use crate::reader_motion::{Motion, Slide, TOUCH_SLOP, Velocity};
#[cfg(target_os = "android")]
use crate::reader_progress::TrackKind;
#[cfg(target_os = "android")]
use iced_widgets::scrubber::track_fraction;
#[cfg(target_os = "android")]
use crate::{FolioReader, Spread};
#[cfg(target_os = "android")]
use folio_engine::library::TurnAnimation;
#[cfg(target_os = "android")]
use folio_engine::sync::SourceKind;
#[cfg(target_os = "android")]
use iced::Color;
#[cfg(target_os = "android")]
use iced_winit::core::{Event, Pixels, Point, Rectangle, mouse, renderer, time::Instant, window};
#[cfg(target_os = "android")]
use iced_winit::graphics::Viewport;
#[cfg(target_os = "android")]
use iced_winit::runtime::user_interface::{self, UserInterface};
#[cfg(target_os = "android")]
use iced_winit::{Clipboard, conversion};
#[cfg(target_os = "android")]
use jni::objects::{JClass, JObject, JString, JValue};
#[cfg(target_os = "android")]
use jni::sys::{jboolean, jfloat, jint, jlong, jstring};
#[cfg(target_os = "android")]
use jni::{JNIEnv, JavaVM};
#[cfg(target_os = "android")]
use winit::application::ApplicationHandler;
#[cfg(target_os = "android")]
use winit::event::{StartCause, WindowEvent};
#[cfg(target_os = "android")]
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
#[cfg(target_os = "android")]
use winit::keyboard::ModifiersState;
#[cfg(target_os = "android")]
use winit::platform::android::EventLoopBuilderExtAndroid;
#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;
#[cfg(target_os = "android")]
use winit::window::{Window, WindowId};

#[cfg(target_os = "android")]
mod blit;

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
static BRIDGE: AndroidBridgeMailbox = AndroidBridgeMailbox::new();

#[cfg(target_os = "android")]
pub(crate) fn wake_reader() {
    BRIDGE.wake_reader();
}

#[cfg(target_os = "android")]
pub(crate) fn audio_result(message: Message) {
    BRIDGE.push_audio_result(message);
}

#[cfg(target_os = "android")]
fn fold_for(viewport: &Viewport) -> Option<ratcore::posture_layout::FoldFacts> {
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

#[cfg(target_os = "android")]
mod platform {
    use super::*;

struct AppData {
    window: Arc<Window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    format: wgpu::TextureFormat,
    renderer: iced::Renderer,
    clipboard: Clipboard,
    viewport: Viewport,
    blit: blit::Blit,
    pixmap: tiny_skia::Pixmap,
    mask: tiny_skia::Mask,
}

impl AppData {
    fn paint(
        &mut self, view: iced::Element<'_, Message>, cache: user_interface::Cache,
        cursor: mouse::Cursor, preview: bool,
    ) -> user_interface::Cache {
        let size = self.viewport.logical_size();
        let mut interface = UserInterface::build(view, size, cache, &mut self.renderer);
        if !preview {
            let (state, _) = interface.update(
                &[Event::Window(window::Event::RedrawRequested(Instant::now()))],
                cursor, &mut self.renderer, &mut self.clipboard, &mut Vec::new(),
            );
            if let user_interface::State::Updated { mouse_interaction, .. } = state {
                if let Some(icon) = conversion::mouse_interaction(mouse_interaction) {
                    self.window.set_cursor(icon);
                    self.window.set_cursor_visible(true);
                } else {
                    self.window.set_cursor_visible(false);
                }
            }
        }
        interface.draw(&mut self.renderer, &iced::Theme::Dark, &renderer::Style { text_color: Color::WHITE }, cursor);
        self.renderer.draw(
            &mut self.pixmap.as_mut(), &mut self.mask, &self.viewport, &[Rectangle::with_size(size)], Color::BLACK,
        );
        self.blit.upload(&self.device, &self.queue, self.pixmap.data(), preview);
        interface.into_cache()
    }
}

struct ScreenTouch {
    id: u64,
    start: Point,
    last_y: f32,
    dragged: bool,
    progress: Option<(TrackKind, Rectangle)>,
    page_swipe: bool,
    velocity: Option<Velocity>,
    slide: Option<HeldPage>,
}

struct HeldPage {
    slide: Slide,
    target: Option<Spread>,
    fraction: f32,
    painted: bool,
}

impl HeldPage {
    fn settle(self) -> Option<Motion> {
        let has_neighbor = self.target.is_some();
        if has_neighbor && !self.painted { return None; }
        Motion::new(TurnAnimation::Slide, self.slide.forward, self.fraction, false, has_neighbor)
    }
}

struct ProgressBounds {
    id: iced::advanced::widget::Id,
    bounds: Option<Rectangle>,
}

impl iced::advanced::widget::Operation for ProgressBounds {
    fn container(&mut self, id: Option<&iced::advanced::widget::Id>, bounds: Rectangle) {
        if id == Some(&self.id) {
            self.bounds = Some(bounds);
        }
    }

    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        if self.bounds.is_none() {
            visit(self);
        }
    }
}

struct Runner {
    data: Option<AppData>,
    app: FolioReader,
    events: Vec<Event>,
    cache: user_interface::Cache,
    cursor: mouse::Cursor,
    modifiers: ModifiersState,
    content_rect: android_activity::Rect,
    android_app: android_activity::AndroidApp,
    touch: Option<ScreenTouch>,
    night_mode: Option<bool>,
    light_navigation: Option<bool>,
    fold_angle: Option<f32>,
    last_status: std::time::Instant,
    audio_serial: u64,
    timeline_visible: bool,
    motion: Option<Motion>,
    dirty: bool,
}

impl Runner {
    fn new(root: PathBuf, android_app: android_activity::AndroidApp) -> Self {
        let content_rect = android_app.content_rect();
        let mut app = FolioReader::new(root);
        app.listening
            .set_playback_capability(crate::listening::PlaybackCapability::Available);
        Self {
            data: None,
            app,
            events: Vec::new(),
            cache: user_interface::Cache::new(),
            cursor: mouse::Cursor::Unavailable,
            modifiers: ModifiersState::default(),
            content_rect,
            android_app,
            touch: None,
            night_mode: None,
            light_navigation: None,
            fold_angle: None,
            last_status: std::time::Instant::now() - std::time::Duration::from_secs(31),
            audio_serial: 0,
            timeline_visible: false,
            motion: None,
            dirty: true,
        }
    }

    fn stop_motion(&mut self) {
        self.motion = None;
        if let Some(touch) = &mut self.touch {
            touch.page_swipe = false;
            touch.velocity = None;
            touch.slide = None;
        }
    }

    fn repaint(&mut self) {
        self.dirty = true;
        if let Some(data) = &self.data { data.window.request_redraw(); }
    }

    fn dispatch(&mut self, message: Message) {
        match message {
            Message::Next => self.turn_page(true, 0.0, None),
            Message::Previous => self.turn_page(false, 0.0, None),
            message => {
                self.stop_motion();
                let _ = self.app.update(message);
                self.send_audio_commands();
                self.repaint();
            }
        }
    }

    fn turn_page(&mut self, forward: bool, fraction: f32, target: Option<Spread>) {
        let target = match target.map_or_else(|| self.app.plan_turn(forward), |target| Ok(Some(target))) {
            Ok(Some(target)) => target,
            Ok(None) => return,
            Err(error) => { self.app.status = format!("cannot read chapter: {error}"); return; }
        };
        self.stop_motion();
        let style = self.app.library.settings.turn_animation;
        if BRIDGE.animations_enabled() && !self.dirty && self.app.is_reading()
            && !self.app.listening.pick && let Some(data) = &mut self.data
            && let Some(motion) = Motion::new(style, forward, fraction, true, true)
        {
            // The live texture still holds the previous spread; paint the new one into the spare.
            data.blit.turn(&data.device);
            self.motion = Some(motion);
        }
        self.app.commit_turn(target);
        self.send_audio_commands();
        self.repaint();
    }

    fn pick_book(&self) {
        let vm = match unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) } {
            Ok(vm) => vm,
            Err(error) => {
                log::warn!("cannot attach the JVM: {error}");
                return;
            }
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let mut env = match vm.attach_current_thread() {
            Ok(env) => env,
            Err(error) => {
                log::warn!("cannot attach the event loop thread to the JVM: {error}");
                return;
            }
        };
        let result = (|| -> jni::errors::Result<()> {
            env.call_method(&activity, "pickBook", "()V", &[])?;
            Ok(())
        })();
        if let Err(error) = result {
            log::warn!("cannot open the EPUB picker: {error}");
        }
    }

    fn audio_text_call(&self, method: &str, value: &str) -> jni::errors::Result<()> {
        let vm = unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) }?;
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let mut env = vm.attach_current_thread()?;
        let value = env.new_string(value)?;
        let result = env.call_method(&activity, method, "(Ljava/lang/String;)V", &[JValue::Object(&value)]);
        if result.is_err() && env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        result.map(|_| ())
    }

    fn send_audio_commands(&mut self) {
        for command in std::mem::take(&mut self.app.listening.commands) {
            let sent = serde_json::to_string(&command).is_ok_and(|text| self.audio_text_call("audioCommand", &text).is_ok());
            if !sent {
                let event = crate::listening::Event {
                    state: crate::listening::Playback::Error,
                    error: "Could not reach Android audio playback".into(),
                    ..Default::default()
                };
                let _ = self.app.update(Message::AudioEvent(event));
                self.repaint();
            }
        }
    }

    fn poll_audio(&mut self) {
        let (event, replies) = BRIDGE.poll_audio(&mut self.audio_serial);
        if event.is_some() || !replies.is_empty() {
            if let Some(event) = event {
                // Word updates on the same spread should not interrupt a turn.
                let before = self.app.open.as_ref().map(|open| open.spread.first.cursor());
                let _ = self.app.update(Message::AudioEvent(event));
                let after = self.app.open.as_ref().map(|open| open.spread.first.cursor());
                if before != after { self.stop_motion(); }
                self.repaint();
            }
            for reply in replies { self.dispatch(reply); }
            self.sync_system_flags();
        }
    }

    fn prompt_text(&self, id: &str, title: &str, initial: &str) {
        let vm = match unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) } {
            Ok(vm) => vm,
            Err(error) => {
                log::warn!("cannot attach the JVM for a prompt: {error}");
                return;
            }
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let mut env = match vm.attach_current_thread() {
            Ok(env) => env,
            Err(error) => {
                log::warn!("cannot attach the prompt thread: {error}");
                return;
            }
        };
        let result = (|| -> jni::errors::Result<()> {
            let id = env.new_string(id)?;
            let title = env.new_string(title)?;
            let initial = env.new_string(initial)?;
            env.call_method(
                &activity,
                "promptText",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                &[
                    JValue::Object(&id),
                    JValue::Object(&title),
                    JValue::Object(&initial),
                ],
            )?;
            Ok(())
        })();
        if let Err(error) = result {
            log::warn!("cannot open the text prompt: {error}");
        }
    }

    fn forget_folder(&self, tree: &str) {
        let vm = match unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) } {
            Ok(vm) => vm,
            Err(_) => return,
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let result = (|| -> jni::errors::Result<()> {
            let tree = env.new_string(tree)?;
            env.call_method(
                &activity,
                "forgetFolder",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&tree)],
            )?;
            Ok(())
        })();
        if let Err(error) = result {
            log::warn!("cannot forget folder grant: {error}");
        }
    }

    fn open_url(&self, url: &str) {
        let vm = match unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) } {
            Ok(vm) => vm,
            Err(_) => return,
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let result = (|| -> jni::errors::Result<()> {
            let url = env.new_string(url)?;
            env.call_method(
                &activity,
                "openUrl",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&url)],
            )?;
            Ok(())
        })();
        if let Err(error) = result {
            log::warn!("cannot open external link: {error}");
        }
    }

    fn pick_folder(&self) {
        let vm = match unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) } {
            Ok(vm) => vm,
            Err(error) => {
                log::warn!("cannot attach the folder picker JVM: {error}");
                return;
            }
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let mut env = match vm.attach_current_thread() {
            Ok(env) => env,
            Err(error) => {
                log::warn!("cannot attach the folder picker thread: {error}");
                return;
            }
        };
        if let Err(error) = env.call_method(&activity, "pickFolder", "()V", &[]) {
            log::warn!("cannot open the folder picker: {error}");
        }
    }

    fn poll_folder(&mut self) {
        if let Some((tree, name)) = crate::sync_source::take_folder_chosen() {
            self.dispatch(Message::FolderChosen(tree, name));
        }
    }

    fn set_keep_awake(&self, on: bool) {
        let vm = match unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) } {
            Ok(vm) => vm,
            Err(_) => return,
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let _ = env.call_method(
            &activity,
            "setKeepAwake",
            "(Z)V",
            &[JValue::Bool(u8::from(on))],
        );
    }

    fn sync_system_flags(&mut self) {
        self.sync_reader_back(false);
        self.sync_navigation_appearance();
        self.sync_audio_timeline();
        let keep = self.app.keep_awake_enabled();
        if BRIDGE.swap_keep_awake(keep) != keep {
            self.set_keep_awake(keep);
        }
        BRIDGE.set_can_volume(self.app.volume_keys());
    }

    fn sync_audio_timeline(&mut self) {
        let visible = self.data.is_some() && self.app.audio_timeline().is_some();
        if self.timeline_visible == visible {
            return;
        }
        let Ok(vm) = (unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) }) else {
            return;
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        if let Ok(mut env) = vm.attach_current_thread()
            && env.call_method(&activity, "setAudioTimelineVisible", "(Z)V", &[JValue::Bool(u8::from(visible))]).is_ok()
        {
            self.timeline_visible = visible;
        }
    }

    fn sync_navigation_appearance(&mut self) {
        let light = self.app.effective_theme().is_light();
        if self.light_navigation == Some(light) {
            return;
        }
        let Ok(vm) = (unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) }) else {
            return;
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        if let Ok(mut env) = vm.attach_current_thread()
            && env.call_method(&activity, "setLightNavigation", "(Z)V", &[JValue::Bool(u8::from(light))]).is_ok()
        {
            self.light_navigation = Some(light);
        }
    }

    fn sync_reader_back(&self, refresh: bool) {
        let owns_back = self.app.can_go_back();
        if BRIDGE.swap_can_back(owns_back) == owns_back && !refresh {
            return;
        }
        let Ok(vm) = (unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) }) else {
            return;
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        if let Ok(mut env) = vm.attach_current_thread() {
            let _ = env.call_method(&activity, "setReaderOwnsBack", "(Z)V", &[JValue::Bool(u8::from(owns_back))]);
        }
    }

    fn refresh_status(&mut self) {
        if !self.app.status_line_enabled()
            || self.last_status.elapsed() < std::time::Duration::from_secs(30)
        {
            return;
        }
        self.last_status = std::time::Instant::now();
        let vm = match unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) } {
            Ok(vm) => vm,
            Err(_) => return,
        };
        let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let value = env.call_method(&activity, "statusLine", "()Ljava/lang/String;", &[]);
        if let Ok(value) = value
            && let Ok(object) = value.l()
        {
            let string = JString::from(object);
            if let Ok(text) = env.get_string(&string) {
                let _ = self.app.update(Message::StatusLine(text.into()));
                self.repaint();
            }
        }
    }

    fn poll_night_mode(&mut self) {
        if let Some(dark) = BRIDGE.night_mode()
            && self.night_mode != Some(dark)
        {
            self.night_mode = Some(dark);
            self.dispatch(Message::SystemDark(dark));
        }
    }

    fn poll_fold_angle(&mut self) {
        let value = BRIDGE.fold_angle();
        let changed = match (self.fold_angle, value) {
            (Some(old), Some(new)) => (old - new).abs() >= 0.5,
            (None, None) => false,
            _ => true,
        };
        if changed {
            self.fold_angle = value;
            let step = self.app.page_step();
            let _ = self.app.update(Message::FoldAngle(value));
            if step != self.app.page_step() {
                self.stop_motion();
                self.repaint();
            }
        }
    }

    fn poll_window_fold(&mut self) {
        let Some(data) = &self.data else { return };
        let size = data.viewport.logical_size();
        if self.app.set_viewport(size.width, size.height, fold_for(&data.viewport)) {
            self.stop_motion();
            self.touch = None;
            self.cursor = mouse::Cursor::Unavailable;
            self.repaint();
        }
    }

    fn poll_volume(&mut self) {
        let request = BRIDGE.take_volume_request();
        if request != 0 && self.app.volume_keys() {
            let forward = if self.app.volume_reversed() {
                request > 0
            } else {
                request < 0
            };
            self.turn_page(forward, 0.0, None);
        }
    }

    fn poll_text(&mut self) {
        if let Some((id, text)) = BRIDGE.take_text_result() {
            self.dispatch(Message::TextResult(id, text));
        }
    }

    fn poll_import(&mut self) {
        if let Some(file) = BRIDGE.take_imported() {
            self.app.rescan();
            self.dispatch(Message::Open(file));
        }
    }

    fn poll_sync(&mut self) {
        if let Some((generation, report)) = crate::sync_source::take_report() {
            self.dispatch(Message::SyncDone(generation, report));
        }
    }

    fn poll_back(&mut self) {
        if BRIDGE.take_back_requested() {
            self.dispatch(Message::Back);
        }
    }

    fn initialize(&mut self, event_loop: &ActiveEventLoop) {
        load_reader_fonts();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..Default::default()
        });

        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes())
                .expect("create Android window"),
        );
        // Winit shows the IME immediately here if enabled. Only the Java
        // dialogs have Android text fields and request the keyboard.
        window.set_ime_allowed(false);

        let size = window.inner_size();
        let viewport = Viewport::with_physical_size(
            iced_winit::core::Size::new(size.width, size.height),
            window.scale_factor() as f32,
        );
        self.app.set_viewport(
            viewport.logical_size().width,
            viewport.logical_size().height,
            fold_for(&viewport),
        );

        let surface = instance
            .create_surface(window.clone())
            .expect("create Android wgpu surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("request Android GPU adapter");

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .or_else(|| capabilities.formats.first().copied())
            .expect("GPU surface format");

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("iced-android"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
        }))
        .expect("create Android GPU device");

        surface.configure(
            &device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width: size.width,
                height: size.height,
                present_mode: wgpu::PresentMode::AutoVsync,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
            },
        );

        let blit = blit::Blit::new(&device, format, size.width, size.height);
        let renderer = iced::Renderer::new(crate::appearance::SANS, Pixels::from(16));
        let clipboard = Clipboard::connect(window.clone());

        event_loop.set_control_flow(ControlFlow::Wait);
        window.request_redraw();

        self.data = Some(AppData {
            window,
            device,
            queue,
            surface,
            format,
            renderer,
            clipboard,
            viewport,
            blit,
            pixmap: tiny_skia::Pixmap::new(size.width, size.height).expect("create Folio raster"),
            mask: tiny_skia::Mask::new(size.width, size.height).expect("create Folio clip mask"),
        });
        self.dirty = true;
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.light_navigation = None;
        self.motion = None;
        self.touch = None;
        self.cursor = mouse::Cursor::Unavailable;
        let _ = self.app.update(Message::CancelProgress);
        let Some(data) = &mut self.data else {
            return;
        };
        data.viewport = Viewport::with_physical_size(
            iced_winit::core::Size::new(width, height),
            data.window.scale_factor() as f32,
        );
        let logical_width = data.viewport.logical_size().width;
        let logical_height = data.viewport.logical_size().height;
        data.surface.configure(
            &data.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: data.format,
                width,
                height,
                present_mode: wgpu::PresentMode::AutoVsync,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
            },
        );
        data.blit.resize(&data.device, width, height);
        data.pixmap = tiny_skia::Pixmap::new(width, height).expect("resize Folio raster");
        data.mask = tiny_skia::Mask::new(width, height).expect("resize Folio clip mask");
        self.app.set_viewport(logical_width, logical_height, fold_for(&data.viewport));
        self.dirty = true;
        data.window.request_redraw();
    }

    fn draw(&mut self) {
        self.poll_import();
        self.poll_folder();
        self.poll_text();
        self.poll_sync();
        self.poll_back();
        self.refresh_status();
        self.poll_night_mode();
        self.poll_fold_angle();
        self.poll_volume();
        self.sync_system_flags();
        if !BRIDGE.animations_enabled()
            && (self.motion.is_some() || self.touch.as_ref().is_some_and(|touch| touch.slide.is_some()))
        {
            self.stop_motion();
        }
        let Some(data) = &mut self.data else {
            return;
        };

        let frame = match data.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::OutOfMemory) => {
                panic!("Android GPU surface is out of memory");
            }
            Err(error) => {
                log::debug!("surface error: {error:?}");
                data.window.request_redraw();
                return;
            }
        };
        if self.dirty {
            self.cache = data.paint(self.app.view(), std::mem::take(&mut self.cache), self.cursor, false);
            self.dirty = false;
        }
        let range = self.app.page_band();
        let scale = data.viewport.scale_factor();
        let band = range.start * scale..range.end * scale;
        let blend = if let Some(held) = self.touch.as_mut().and_then(|touch| touch.slide.as_mut()) {
            if !held.painted && let Some(target) = &held.target {
                data.paint(self.app.turn_preview(target), user_interface::Cache::new(), mouse::Cursor::Unavailable, true);
                held.painted = true;
            }
            Some(blit::Blend {
                band, fraction: held.fraction, forward: held.slide.forward, committed: false,
                fade: false, has_neighbor: held.target.is_some(),
            })
        } else if let Some(motion) = &mut self.motion {
            if let Some(fraction) = motion.sample(Instant::now()) {
                Some(blit::Blend {
                    band, fraction, forward: motion.forward, committed: motion.committed,
                    fade: motion.style == TurnAnimation::Fade, has_neighbor: motion.has_neighbor,
                })
            } else {
                self.motion = None;
                None
            }
        } else { None };
        data.blit.present(&data.device, &data.queue, frame, blend);
        if self.motion.is_some() { data.window.request_redraw(); }
    }
}

impl ApplicationHandler for Runner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.light_navigation = None;
        if self.data.is_none() {
            self.initialize(event_loop);
        } else {
            let size = self.data.as_ref().map(|data| data.window.inner_size());
            if let Some(size) = size
                && size.width > 0
                && size.height > 0
            {
                self.resize(size.width, size.height);
            }
        }
        self.poll_audio();
        self.app.reload_library();
        let _ = self.app.update(Message::AutoSync);
        self.poll_import();
        self.sync_reader_back(true);
        self.repaint();
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, (): ()) {
        self.poll_window_fold();
        self.poll_sync();
        self.poll_audio();
        self.poll_text();
        if !BRIDGE.animations_enabled()
            && (self.motion.is_some() || self.touch.as_ref().is_some_and(|touch| touch.slide.is_some()))
            && let Some(data) = &self.data
        {
            data.window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let WindowEvent::Resized(size) = &event {
            if size.width > 0 && size.height > 0 {
                self.resize(size.width, size.height);
            }
            return;
        }

        if matches!(&event, WindowEvent::RedrawRequested) {
            self.draw();
            return;
        }

        if matches!(&event, WindowEvent::Focused(false)) {
            self.stop_motion();
            self.touch = None;
            self.cursor = mouse::Cursor::Unavailable;
            let _ = self.app.update(Message::CancelProgress);
            self.repaint();
        }

        let Some(data) = &mut self.data else {
            return;
        };

        let mut clear_touch_cursor = false;
        let mut page_tap = None;
        let mut swipe_turn = None;
        let mut progress_finish = None;
        if let WindowEvent::Touch(touch) = &event {
            use winit::event::TouchPhase;
            let live_rect = self.android_app.content_rect();
            self.content_rect = live_rect;
            let location = winit::dpi::PhysicalPosition::new(
                touch.location.x - f64::from(self.content_rect.left),
                touch.location.y - f64::from(self.content_rect.top),
            );
            let position = conversion::cursor_position(location, data.viewport.scale_factor());
            let reading = self.app.is_reading();
            let sliding = self.app.library.settings.turn_animation == TurnAnimation::Slide
                && BRIDGE.animations_enabled();
            match touch.phase {
                TouchPhase::Started if self.touch.is_none() => {
                    if self.motion.take().is_some() { data.window.request_redraw(); }
                    let track = if self.app.audio_timeline().is_some() {
                        Some(TrackKind::Chapter)
                    } else if self.app.can_scrub_progress() && self.app.in_reader_footer(position.y) {
                        Some(TrackKind::Book)
                    } else {
                        None
                    };
                    let progress = track.and_then(|kind| {
                        // Measure the track itself, including the panel or footer's centered width cap.
                        let mut operation = ProgressBounds { id: kind.id().into(), bounds: None };
                        let mut interface = UserInterface::build(
                            self.app.view(), data.viewport.logical_size(), std::mem::take(&mut self.cache),
                            &mut data.renderer,
                        );
                        interface.operate(&data.renderer, &mut operation);
                        self.cache = interface.into_cache();
                        operation.bounds.filter(|bounds| bounds.contains(position)).map(|bounds| (kind, bounds))
                    });
                    if let Some((kind, bounds)) = progress {
                        let _ = self.app.update(kind.preview(track_fraction(bounds, position.x)));
                        self.dirty = true;
                        data.window.request_redraw();
                    }
                    let page_swipe = reading && self.app.in_page_area(position.y) && self.app.swipe_enabled();
                    let velocity = (page_swipe && sliding && !self.app.listening.pick).then(|| {
                        let mut velocity = Velocity::default();
                        velocity.push(Instant::now(), position.x);
                        velocity
                    });
                    self.touch = Some(ScreenTouch {
                        id: touch.id, start: position, last_y: position.y, dragged: false, progress, page_swipe,
                        velocity, slide: None,
                    });
                }
                TouchPhase::Moved => {
                    if let Some(gesture) = self.touch.as_mut().filter(|gesture| gesture.id == touch.id) {
                        if let Some((kind, bounds)) = gesture.progress {
                            let fraction = track_fraction(bounds, position.x);
                            let preview = match kind {
                                TrackKind::Book => self.app.progress.preview(),
                                TrackKind::Chapter => self.app.listening.scrubber.preview(),
                            };
                            if preview.is_some_and(|preview| preview != fraction) {
                                let _ = self.app.update(kind.preview(fraction));
                                self.dirty = true;
                                data.window.request_redraw();
                            }
                        } else {
                            let delta = position - gesture.start;
                            gesture.dragged |= delta.x.abs().max(delta.y.abs()) >= TOUCH_SLOP;
                            if let Some(velocity) = &mut gesture.velocity {
                                velocity.push(Instant::now(), position.x);
                                if gesture.slide.is_none() && gesture.dragged {
                                    if delta.x.abs() > delta.y.abs() * 1.5 {
                                        let slide = Slide { forward: delta.x < 0.0 };
                                        let target = self.app.plan_turn(slide.forward).ok().flatten();
                                        gesture.slide = Some(HeldPage { slide, target, fraction: 0.0, painted: false });
                                    } else {
                                        // Don't take over a vertical gesture after it crossed the slop.
                                        gesture.velocity = None;
                                        gesture.page_swipe = false;
                                    }
                                }
                            }
                            if let Some(held) = &mut gesture.slide {
                                let fraction = held.slide.fraction(delta.x, self.app.view_size().width, held.target.is_some());
                                if held.fraction != fraction {
                                    held.fraction = fraction;
                                    data.window.request_redraw();
                                }
                            }
                        }
                        if gesture.progress.is_none() && !reading && gesture.dragged {
                            // Iced buttons capture a touch press before its scrollable sees it.
                            // Send scroll deltas to the pane where the finger landed instead.
                            self.cursor = mouse::Cursor::Available(gesture.start);
                            let y = position.y - gesture.last_y;
                            if y != 0.0 {
                                self.events.push(Event::Mouse(mouse::Event::WheelScrolled {
                                    delta: mouse::ScrollDelta::Pixels { x: 0.0, y },
                                }));
                            }
                            gesture.last_y = position.y;
                        }
                    }
                }
                TouchPhase::Ended if self.touch.as_ref().is_some_and(|gesture| gesture.id == touch.id) => {
                    let mut gesture = self.touch.take().expect("touch matches");
                    let delta = position - gesture.start;
                    let tap = !gesture.dragged && delta.x.abs().max(delta.y.abs()) < TOUCH_SLOP;
                    let on_page = reading && self.app.in_page_area(gesture.start.y);
                    let swipe = on_page && gesture.page_swipe && self.app.swipe_enabled()
                        && delta.x.abs() >= 48.0 && delta.x.abs() > delta.y.abs() * 1.5;
                    if let Some((kind, bounds)) = gesture.progress {
                        progress_finish = Some(kind.finish(track_fraction(bounds, position.x)));
                    } else if let Some(mut held) = gesture.slide {
                        let now = Instant::now();
                        let velocity = gesture.velocity.as_mut().map_or(0.0, |velocity| {
                            velocity.push(now, position.x);
                            velocity.at(now)
                        });
                        let fraction = held.slide.fraction(delta.x, self.app.view_size().width, held.target.is_some());
                        if held.slide.commits(fraction, velocity) && let Some(target) = held.target.take() {
                            swipe_turn = Some((held.slide.forward, fraction, Some(target)));
                        } else {
                            self.motion = held.settle();
                        }
                    } else if swipe {
                        swipe_turn = Some((delta.x < 0.0, 0.0, None));
                    } else if tap {
                        if on_page && self.app.in_page_area(position.y) {
                            page_tap = Some(position.x);
                        }
                        self.cursor = mouse::Cursor::Available(position);
                        self.events.extend([
                            Event::Mouse(mouse::Event::CursorMoved { position }),
                            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                        ]);
                    }
                    clear_touch_cursor = true;
                }
                TouchPhase::Cancelled if self.touch.as_ref().is_some_and(|gesture| gesture.id == touch.id) => {
                    let gesture = self.touch.take().expect("touch matches");
                    if gesture.progress.is_some() {
                        let _ = self.app.update(Message::CancelProgress);
                        self.dirty = true;
                    }
                    self.motion = gesture.slide.and_then(HeldPage::settle);
                    clear_touch_cursor = true;
                }
                _ => {}
            }
        }
        if clear_touch_cursor && self.events.is_empty() {
            self.cursor = mouse::Cursor::Unavailable;
            data.window.request_redraw();
        }

        match event {
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            _ => {}
        }

        if !matches!(&event, WindowEvent::Touch(_))
            && let Some(event) = conversion::window_event(event, data.window.scale_factor() as f32, self.modifiers)
        {
            self.events.push(event);
        }

        if !self.events.is_empty() {
            let mut interface = UserInterface::build(
                self.app.view(),
                data.viewport.logical_size(),
                std::mem::take(&mut self.cache),
                &mut data.renderer,
            );
            let mut messages = Vec::new();
            let (_, statuses) = interface.update(
                &self.events,
                self.cursor,
                &mut data.renderer,
                &mut data.clipboard,
                &mut messages,
            );
            // Let Iced's links, sentence targets and scrollbars handle the tap first.
            if let Some(x) = page_tap
                && messages.is_empty()
                && !statuses.contains(&iced::event::Status::Captured)
                && let Some(message) = self.app.blank_page_tap(x)
            {
                messages.push(message);
            }
            self.events.clear();
            self.cache = interface.into_cache();
            if clear_touch_cursor {
                self.cursor = mouse::Cursor::Unavailable;
            }
            data.window.request_redraw();

            let mut pick_book = false;
            let mut pick_folder = false;
            let mut open_about = false;
            let mut import_audio = None;
            let mut external: Option<String> = None;
            let mut forget: Option<String> = None;
            let mut prompt: Option<(&'static str, &'static str, String)> = None;
            for message in messages {
                match message {
                    Message::Import => pick_book = true,
                    Message::OpenAbout => open_about = true,
                    Message::PromptSearch => {
                        prompt = Some(("search", "Search", self.app.query().to_string()))
                    }
                    Message::PromptSource => {
                        prompt = Some((
                            "source",
                            "Bookshelf or calibre address",
                            self.app.source_input().to_string(),
                        ))
                    }
                    Message::PromptFolder => pick_folder = true,
                    Message::PromptAudioServer => {
                        prompt = Some(("audio-server", "Audio server address (blank to turn off)",
                            self.app.library.settings.audio_server.clone()));
                    }
                    Message::ImportAudio => {
                        import_audio = self.app.open.as_ref().map(|open| ("pickAudioPack", open.file.clone()));
                    }
                    Message::ImportFolderAudio => {
                        if let Some(open) = self.app.open.as_ref()
                            && let Some((source, path)) = self.app.linked_audio_source(|kind| kind == SourceKind::Folder)
                        {
                            let request = serde_json::json!({"tree": source.tree, "path": path, "book": open.file});
                            import_audio = Some(("importFolderAudio", request.to_string()));
                        }
                    }
                    Message::PromptTitle => {
                        prompt = Some(("title", "Book title", self.app.current_title()))
                    }
                    Message::PromptAuthor => {
                        prompt = Some(("author", "Book author", self.app.current_author()))
                    }
                    Message::ForgetSource(tree) => forget = Some(tree),
                    Message::FollowLink { href, .. }
                        if href.contains("://") || href.starts_with("mailto:") =>
                    {
                        external = Some(href);
                    }
                    message => {
                        self.dispatch(message);
                    }
                }
            }

            self.sync_reader_back(false);
            if pick_book {
                self.pick_book();
            }
            if open_about {
                let activity = unsafe { JObject::from_raw(self.android_app.activity_as_ptr().cast()) };
                if let Ok(vm) = unsafe { JavaVM::from_raw(self.android_app.vm_as_ptr().cast()) }
                    && let Ok(mut env) = vm.attach_current_thread()
                    && let Err(error) = env.call_method(&activity, "openAbout", "()V", &[])
                {
                    log::warn!("cannot open About: {error}");
                }
            }
            if let Some((id, title, initial)) = prompt {
                self.prompt_text(id, title, &initial);
            }
            if pick_folder {
                self.pick_folder();
            }
            if let Some(url) = external {
                self.open_url(&url);
            }
            if let Some(tree) = forget {
                self.forget_folder(&tree);
                self.dispatch(Message::ForgetSource(tree));
            }
            if let Some((method, request)) = import_audio
                && let Err(error) = self.audio_text_call(method, &request)
            {
                self.app.listening.notice = format!("Cannot start audio import: {error}");
            }
            // A scroll or hover can change widget state without publishing a message.
            if self.motion.is_none() { self.dirty = true; }
        }
        if let Some(message) = progress_finish {
            self.dispatch(message);
        }
        if let Some((forward, fraction, target)) = swipe_turn {
            self.turn_page(forward, fraction, target);
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // The document picker takes the activity off screen; Android destroys
        // the native window. Keep reader state, but rebuild the surface on
        // resume instead of drawing into the old one.
        let _ = self.app.update(Message::CancelProgress);
        self.motion = None;
        self.touch = None;
        self.cursor = mouse::Cursor::Unavailable;
        self.data = None;
        self.sync_audio_timeline();
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {
        self.poll_import();
        self.poll_folder();
        self.poll_text();
        self.poll_sync();
        self.poll_back();
        self.refresh_status();
        self.poll_night_mode();
        self.poll_fold_angle();
        self.poll_volume();
        self.sync_system_flags();
    }
}

#[unsafe(no_mangle)]
pub fn android_main(android_app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let app_for_runner = android_app.clone();
    crate::sync_source::set_android_app(app_for_runner.clone());
    let root = android_app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp/folio-reader"));
    let event_loop = EventLoop::with_user_event()
        .with_android_app(android_app)
        .build()
        .expect("create Android event loop");
    BRIDGE.set_wake_proxy(event_loop.create_proxy());
    let mut runner = Runner::new(root, app_for_runner);
    event_loop
        .run_app(&mut runner)
        .expect("run Android event loop");
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeOpenNarration(_env: JNIEnv, _class: JClass) {
    audio_result(Message::OpenNarration);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeNightMode(
    _env: JNIEnv,
    _class: JClass,
    dark: jboolean,
) {
    BRIDGE.set_night_mode(dark != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeAnimationsEnabled(
    _env: JNIEnv, _class: JClass, enabled: jboolean,
) {
    BRIDGE.set_animations_enabled(enabled != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeFoldAngle(
    _env: JNIEnv,
    _class: JClass,
    degrees: jfloat,
) {
    BRIDGE.set_fold_angle(degrees);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeWindowFold(
    _env: JNIEnv, _class: JClass, width: jint, height: jint, vertical: jboolean, start: jint, end: jint,
) {
    let fold = WindowFold::from_metrics(width, height, vertical != 0, start, end);
    BRIDGE.set_window_fold(fold);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeVolume(
    _env: JNIEnv,
    _class: JClass,
    up: jboolean,
) -> jboolean {
    jboolean::from(BRIDGE.request_volume(up != 0))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeBack(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    jboolean::from(BRIDGE.request_back())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeFolderChosen(
    mut env: JNIEnv,
    _class: JClass,
    tree: JString,
    name: JString,
) {
    let tree: String = env.get_string(&tree).map(Into::into).unwrap_or_default();
    let name: String = env.get_string(&name).map(Into::into).unwrap_or_default();
    crate::sync_source::queue_folder_chosen(tree, name);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeTextResult(
    mut env: JNIEnv,
    _class: JClass,
    id: JString,
    text: JString,
) {
    let id: String = env.get_string(&id).map(Into::into).unwrap_or_default();
    let text: String = env.get_string(&text).map(Into::into).unwrap_or_default();
    BRIDGE.set_text_result(id, text);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeImported(
    mut env: JNIEnv,
    _class: JClass,
    path: JString,
) {
    let path: String = env.get_string(&path).map(Into::into).unwrap_or_default();
    if let Some(name) = Path::new(&path).file_name().and_then(|name| name.to_str()) {
        BRIDGE.set_imported(name.to_string());
    }
}

fn audio_request_lane(voice_switch: jboolean) -> &'static crate::pack_client::RequestLane {
    BRIDGE.audio_request_lane(voice_switch != 0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeRetireChapter(
    _env: JNIEnv, _class: JClass, voice_switch: jboolean, generation: jlong,
) {
    if let Ok(generation) = u64::try_from(generation) {
        audio_request_lane(voice_switch).advance(generation);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeChapter(
    mut env: JNIEnv, _class: JClass, root: JString, request: JString, cache_only: jboolean,
    voice_switch: jboolean, generation: jlong,
) -> jstring {
    let Ok(generation) = u64::try_from(generation) else { return std::ptr::null_mut() };
    let ticket = audio_request_lane(voice_switch).ticket(generation);
    if !ticket.current() {
        return std::ptr::null_mut();
    }
    let result = (|| -> anyhow::Result<Option<String>> {
        let root: String = env.get_string(&root)?.into();
        let request: String = env.get_string(&request)?.into();
        crate::listening::prepare(Path::new(&root), &request, cache_only != 0, Some(ticket))
    })();
    if !ticket.current() {
        return std::ptr::null_mut();
    }
    let payload = match result {
        Ok(Some(chapter)) => chapter,
        Ok(None) => return std::ptr::null_mut(),
        Err(error) => serde_json::json!({
            "error": error.to_string(),
            "transport_interrupted": crate::pack_client::playback_transport_interrupted(&error),
        }).to_string(),
    };
    env.new_string(payload).map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeCheckpoint(
    mut env: JNIEnv, _class: JClass, root: JString, file: JString, revision: JString,
    spine: jint, block: jint, offset: jint, progress: jfloat, updated: jlong,
) {
    let result = (|| -> anyhow::Result<()> {
        let root: String = env.get_string(&root)?.into();
        let file: String = env.get_string(&file)?.into();
        let stamp: String = env.get_string(&revision)?.into();
        let locator = folio_engine::doc::Locator { spine: spine.try_into()?, position: folio_engine::doc::TextPosition {
            block: block.try_into()?, offset: offset.try_into()?,
        }};
        crate::listening::checkpoint(Path::new(&root), &file, &stamp, locator, progress, updated.try_into()?)
    })();
    if let Err(error) = result { log::warn!("Audio position not saved: {error}"); }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeListeningEvent(
    mut env: JNIEnv, _class: JClass, update: JString,
) {
    let Ok(update) = env.get_string(&update).map(String::from) else { return };
    let Ok(event) = serde_json::from_str(&update) else { return };
    BRIDGE.publish_listening_event(event);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeFocusDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::focus::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeRouteDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::route::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeSleepDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::sleep::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeSeekDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::seek::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeVoiceDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::voice::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeRolloverDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::rollover::decide_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeMediaDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::media::media_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeBufferDecision(
    mut env: JNIEnv, _class: JClass, request: JString,
) -> jstring {
    let Ok(request) = env.get_string(&request).map(String::from) else {
        return std::ptr::null_mut();
    };
    let response = crate::narration::media::buffer_json(&request);
    env.new_string(response)
        .map_or(std::ptr::null_mut(), JString::into_raw)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioPackImport_nativeImport(
    mut env: JNIEnv, _class: JClass, root: JString, file: JString, staging: JString,
) {
    let Ok(file) = env.get_string(&file).map(String::from) else { return };
    let result = (|| -> anyhow::Result<String> {
        let root: String = env.get_string(&root)?.into();
        let staging: String = env.get_string(&staging)?.into();
        anyhow::ensure!(crate::listening::valid_file(&file), "Invalid EPUB name");
        let root = Path::new(&root);
        crate::pack_client::import(root, &root.join("books").join(&file), Path::new(&staging))
    })();
    let note = match result {
        Ok(voice) => format!("Imported {voice}. Choose it under Voices for this book."),
        Err(error) => format!("Could not import audio: {error}"),
    };
    audio_result(Message::AudioImported { file, note });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioPackImport_nativeImportFailed(
    mut env: JNIEnv, _class: JClass, file: JString, reason: JString,
) {
    if let Ok(file) = env.get_string(&file).map(String::from)
        && let Ok(note) = env.get_string(&reason).map(String::from)
    {
        audio_result(Message::AudioImported { file, note });
    }
}

fn load_reader_fonts() {
    let fonts: [&'static [u8]; 4] = [
        include_bytes!("../assets/fonts/Literata-Regular.ttf").as_slice(),
        include_bytes!("../assets/fonts/Literata-Bold.ttf").as_slice(),
        include_bytes!("../assets/fonts/Literata-Italic.ttf").as_slice(),
        include_bytes!("../assets/fonts/Literata-BoldItalic.ttf").as_slice(),
    ];
    let mut system = iced_winit::graphics::text::font_system()
        .write()
        .expect("font system");
    for font in fonts {
        system.load_font(Cow::Borrowed(font));
    }
}
} // mod platform

#[cfg(target_os = "android")]
pub use platform::*;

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

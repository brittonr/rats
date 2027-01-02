//! Outbound Android Activity/JNI calls and inbound bridge polling for [`Runner`].

use crate::Message;
use iced_winit::core::mouse;
use jni::JavaVM;
use jni::objects::{JObject, JString, JValue};

use super::app::Runner;
use super::mailbox::{BRIDGE, fold_for};

impl Runner {
    pub(super) fn pick_book(&self) {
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

    pub(super) fn audio_text_call(&self, method: &str, value: &str) -> jni::errors::Result<()> {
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

    pub(super) fn send_audio_commands(&mut self) {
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

    pub(super) fn poll_audio(&mut self) {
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

    pub(super) fn prompt_text(&self, id: &str, title: &str, initial: &str) {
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

    pub(super) fn forget_folder(&self, tree: &str) {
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

    pub(super) fn open_url(&self, url: &str) {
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

    pub(super) fn pick_folder(&self) {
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

    pub(super) fn poll_folder(&mut self) {
        if let Some((tree, name)) = crate::sync_source::take_folder_chosen() {
            self.dispatch(Message::FolderChosen(tree, name));
        }
    }

    pub(super) fn set_keep_awake(&self, on: bool) {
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

    pub(super) fn sync_system_flags(&mut self) {
        self.sync_reader_back(false);
        self.sync_navigation_appearance();
        self.sync_audio_timeline();
        let keep = self.app.keep_awake_enabled();
        if BRIDGE.swap_keep_awake(keep) != keep {
            self.set_keep_awake(keep);
        }
        BRIDGE.set_can_volume(self.app.volume_keys());
    }

    pub(super) fn sync_audio_timeline(&mut self) {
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

    pub(super) fn sync_navigation_appearance(&mut self) {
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

    pub(super) fn sync_reader_back(&self, refresh: bool) {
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

    pub(super) fn refresh_status(&mut self) {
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

    pub(super) fn poll_night_mode(&mut self) {
        if let Some(dark) = BRIDGE.night_mode()
            && self.night_mode != Some(dark)
        {
            self.night_mode = Some(dark);
            self.dispatch(Message::SystemDark(dark));
        }
    }

    pub(super) fn poll_fold_angle(&mut self) {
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

    pub(super) fn poll_window_fold(&mut self) {
        let Some(data) = &self.data else { return };
        let size = data.viewport.logical_size();
        if self.app.set_viewport(size.width, size.height, fold_for(&data.viewport)) {
            self.stop_motion();
            self.touch = None;
            self.cursor = mouse::Cursor::Unavailable;
            self.repaint();
        }
    }

    pub(super) fn poll_volume(&mut self) {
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

    pub(super) fn poll_text(&mut self) {
        if let Some((id, text)) = BRIDGE.take_text_result() {
            self.dispatch(Message::TextResult(id, text));
        }
    }

    pub(super) fn poll_import(&mut self) {
        if let Some(file) = BRIDGE.take_imported() {
            self.app.rescan();
            self.dispatch(Message::Open(file));
        }
    }

    pub(super) fn poll_sync(&mut self) {
        if let Some((generation, report)) = crate::sync_source::take_report() {
            self.dispatch(Message::SyncDone(generation, report));
        }
    }

    pub(super) fn poll_back(&mut self) {
        if BRIDGE.take_back_requested() {
            self.dispatch(Message::Back);
        }
    }

}

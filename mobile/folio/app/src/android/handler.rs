//! Winit [`ApplicationHandler`] touch gesture and window event dispatch for Android.

use crate::Message;
use crate::reader_motion::{Slide, TOUCH_SLOP, Velocity};
use crate::reader_progress::TrackKind;
use folio_engine::library::TurnAnimation;
use folio_engine::sync::SourceKind;
use iced_widgets::scrubber::track_fraction;
use iced_winit::conversion;
use iced_winit::core::{Event, mouse, time::Instant};
use iced_winit::runtime::user_interface::UserInterface;
use jni::JavaVM;
use jni::objects::JObject;
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use super::app::{HeldPage, ProgressBounds, Runner, ScreenTouch};
use super::mailbox::BRIDGE;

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


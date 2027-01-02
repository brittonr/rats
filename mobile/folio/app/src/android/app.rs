//! Android GPU surface lifecycle, frame blitting, page motion, and entrypoint.

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;

use crate::Message;
use crate::reader_motion::{Motion, Slide, Velocity};
use crate::reader_progress::TrackKind;
use crate::{FolioReader, Spread};
use folio_engine::library::TurnAnimation;
use iced::Color;
use iced_winit::core::{Event, Pixels, Point, Rectangle, mouse, renderer, time::Instant, window};
use iced_winit::graphics::Viewport;
use iced_winit::runtime::user_interface::{self, UserInterface};
use iced_winit::{Clipboard, conversion};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::platform::android::EventLoopBuilderExtAndroid;
use winit::platform::android::activity::AndroidApp;
use winit::window::Window;

use super::blit;
use super::mailbox::{BRIDGE, fold_for};

pub(super) struct AppData {
    pub(super) window: Arc<Window>,
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) format: wgpu::TextureFormat,
    pub(super) renderer: iced::Renderer,
    pub(super) clipboard: Clipboard,
    pub(super) viewport: Viewport,
    pub(super) blit: blit::Blit,
    pub(super) pixmap: tiny_skia::Pixmap,
    pub(super) mask: tiny_skia::Mask,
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

pub(super) struct ScreenTouch {
    pub(super) id: u64,
    pub(super) start: Point,
    pub(super) last_y: f32,
    pub(super) dragged: bool,
    pub(super) progress: Option<(TrackKind, Rectangle)>,
    pub(super) page_swipe: bool,
    pub(super) velocity: Option<Velocity>,
    pub(super) slide: Option<HeldPage>,
}

pub(super) struct HeldPage {
    pub(super) slide: Slide,
    pub(super) target: Option<Spread>,
    pub(super) fraction: f32,
    pub(super) painted: bool,
}

impl HeldPage {
    pub(super) fn settle(self) -> Option<Motion> {
        let has_neighbor = self.target.is_some();
        if has_neighbor && !self.painted { return None; }
        Motion::new(TurnAnimation::Slide, self.slide.forward, self.fraction, false, has_neighbor)
    }
}

pub(super) struct ProgressBounds {
    pub(super) id: iced::advanced::widget::Id,
    pub(super) bounds: Option<Rectangle>,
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

pub(super) struct Runner {
    pub(super) data: Option<AppData>,
    pub(super) app: FolioReader,
    pub(super) events: Vec<Event>,
    pub(super) cache: user_interface::Cache,
    pub(super) cursor: mouse::Cursor,
    pub(super) modifiers: ModifiersState,
    pub(super) content_rect: android_activity::Rect,
    pub(super) android_app: android_activity::AndroidApp,
    pub(super) touch: Option<ScreenTouch>,
    pub(super) night_mode: Option<bool>,
    pub(super) light_navigation: Option<bool>,
    pub(super) fold_angle: Option<f32>,
    pub(super) last_status: std::time::Instant,
    pub(super) audio_serial: u64,
    pub(super) timeline_visible: bool,
    pub(super) motion: Option<Motion>,
    pub(super) dirty: bool,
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

    pub(super) fn stop_motion(&mut self) {
        self.motion = None;
        if let Some(touch) = &mut self.touch {
            touch.page_swipe = false;
            touch.velocity = None;
            touch.slide = None;
        }
    }

    pub(super) fn repaint(&mut self) {
        self.dirty = true;
        if let Some(data) = &self.data { data.window.request_redraw(); }
    }

    pub(super) fn dispatch(&mut self, message: Message) {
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

    pub(super) fn turn_page(&mut self, forward: bool, fraction: f32, target: Option<Spread>) {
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


    pub(super) fn initialize(&mut self, event_loop: &ActiveEventLoop) {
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

    pub(super) fn resize(&mut self, width: u32, height: u32) {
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

    pub(super) fn draw(&mut self) {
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


fn load_reader_fonts() {
    let fonts: [&'static [u8]; 4] = [
        include_bytes!("../../assets/fonts/Literata-Regular.ttf").as_slice(),
        include_bytes!("../../assets/fonts/Literata-Bold.ttf").as_slice(),
        include_bytes!("../../assets/fonts/Literata-Italic.ttf").as_slice(),
        include_bytes!("../../assets/fonts/Literata-BoldItalic.ttf").as_slice(),
    ];
    let mut system = iced_winit::graphics::text::font_system()
        .write()
        .expect("font system");
    for font in fonts {
        system.load_font(Cow::Borrowed(font));
    }
}

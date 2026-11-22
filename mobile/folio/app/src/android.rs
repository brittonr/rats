use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{FolioReader, Message};
use folio_engine::sync::SourceKind;
use iced::Color;
use iced_winit::core::{Event, Pixels, Point, Rectangle, mouse, renderer, time::Instant, window};
use iced_winit::graphics::Viewport;
use iced_winit::runtime::user_interface::{self, UserInterface};
use iced_winit::{Clipboard, conversion};
use jni::objects::{JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jfloat, jint, jlong, jstring};
use jni::{JNIEnv, JavaVM};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::ModifiersState;
use winit::platform::android::EventLoopBuilderExtAndroid;
use winit::platform::android::activity::AndroidApp;
use winit::window::{Window, WindowId};

static IMPORTED: Mutex<Option<String>> = Mutex::new(None);
static BACK_REQUESTED: AtomicBool = AtomicBool::new(false);
static CAN_BACK: AtomicBool = AtomicBool::new(false);
static CAN_VOLUME: AtomicBool = AtomicBool::new(false);
static KEEP_AWAKE: AtomicBool = AtomicBool::new(false);
static VOLUME_REQUEST: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static NIGHT_MODE: std::sync::atomic::AtomicI8 = std::sync::atomic::AtomicI8::new(-1);
static FOLD_ANGLE: Mutex<Option<f32>> = Mutex::new(None);
static TEXT_RESULT: Mutex<Option<(String, String)>> = Mutex::new(None);
static READER_WAKE: Mutex<Option<EventLoopProxy<()>>> = Mutex::new(None);

pub(crate) fn wake_reader() {
    if let Ok(proxy) = READER_WAKE.lock()
        && let Some(proxy) = proxy.as_ref()
    {
        let _ = proxy.send_event(());
    }
}

#[derive(Default)]
struct AudioUpdates {
    serial: u64,
    current: Option<crate::listening::Event>,
    replies: Vec<Message>,
}

static AUDIO: Mutex<AudioUpdates> = Mutex::new(AudioUpdates {
    serial: 0, current: None, replies: Vec::new(),
});

pub(crate) fn audio_result(message: Message) {
    if let Ok(mut audio) = AUDIO.lock() {
        audio.replies.push(message);
    }
    wake_reader();
}

fn take_imported() -> Option<String> {
    IMPORTED.lock().ok().and_then(|mut slot| slot.take())
}

fn take_text_result() -> Option<(String, String)> {
    TEXT_RESULT.lock().ok().and_then(|mut slot| slot.take())
}

const SHADER: &str = r#"
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(pos[idx], 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) coord: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(tex));
    let color = textureSample(tex, samp, coord.xy / size);
    // Iced's tiny-skia compositor packs pixels in desktop BGRA order.
    return vec4<f32>(color.bgr, 1.0);
}
"#;

struct AppData {
    window: Arc<Window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    format: wgpu::TextureFormat,
    renderer: iced::Renderer,
    clipboard: Clipboard,
    viewport: Viewport,
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    bind_group_layout: wgpu::BindGroupLayout,
}

struct ScreenTouch {
    id: u64,
    start: Point,
    last_y: f32,
    dragged: bool,
    progress: Option<Rectangle>,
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
}

impl Runner {
    fn new(root: PathBuf, android_app: android_activity::AndroidApp) -> Self {
        let content_rect = android_app.content_rect();
        Self {
            data: None,
            app: FolioReader::new(root),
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
        }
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
                let mut event = self.app.listening.current.clone();
                event.state = crate::listening::Playback::Error;
                event.error = "Could not reach Android audio playback".into();
                let _ = self.app.update(Message::AudioEvent(event));
            }
        }
    }

    fn poll_audio(&mut self) {
        let (event, replies) = {
            let Ok(mut audio) = AUDIO.lock() else { return };
            let event = if self.audio_serial != audio.serial {
                self.audio_serial = audio.serial;
                audio.current.clone()
            } else { None };
            (event, std::mem::take(&mut audio.replies))
        };
        if event.is_some() || !replies.is_empty() {
            if let Some(event) = event { let _ = self.app.update(Message::AudioEvent(event)); }
            for reply in replies { let _ = self.app.update(reply); }
            self.sync_system_flags();
            if let Some(data) = &self.data { data.window.request_redraw(); }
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
            let _ = self.app.update(Message::FolderChosen(tree, name));
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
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
        let keep = self.app.keep_awake_enabled();
        if KEEP_AWAKE.swap(keep, Ordering::Relaxed) != keep {
            self.set_keep_awake(keep);
        }
        CAN_VOLUME.store(self.app.volume_keys(), Ordering::Relaxed);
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
        if CAN_BACK.swap(owns_back, Ordering::Relaxed) == owns_back && !refresh {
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
                if let Some(data) = &self.data {
                    data.window.request_redraw();
                }
            }
        }
    }

    fn poll_night_mode(&mut self) {
        let value = NIGHT_MODE.load(Ordering::Relaxed);
        if value >= 0 {
            let dark = value == 1;
            if self.night_mode != Some(dark) {
                self.night_mode = Some(dark);
                let _ = self.app.update(Message::SystemDark(dark));
                if let Some(data) = &self.data {
                    data.window.request_redraw();
                }
            }
        }
    }

    fn poll_fold_angle(&mut self) {
        let value = FOLD_ANGLE.lock().ok().and_then(|angle| *angle);
        let changed = match (self.fold_angle, value) {
            (Some(old), Some(new)) => (old - new).abs() >= 0.5,
            (None, None) => false,
            _ => true,
        };
        if changed {
            self.fold_angle = value;
            let _ = self.app.update(Message::FoldAngle(value));
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
        }
    }

    fn poll_volume(&mut self) {
        let request = VOLUME_REQUEST.swap(0, Ordering::Relaxed);
        if request != 0 && self.app.volume_keys() {
            let forward = if self.app.volume_reversed() {
                request > 0
            } else {
                request < 0
            };
            let message = if forward {
                Message::Next
            } else {
                Message::Previous
            };
            let _ = self.app.update(message);
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
        }
    }

    fn poll_text(&mut self) {
        if let Some((id, text)) = take_text_result() {
            let _ = self.app.update(Message::TextResult(id, text));
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
        }
    }

    fn poll_import(&mut self) {
        if let Some(file) = take_imported() {
            self.app.rescan();
            self.app.open(&file);
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
        }
    }

    fn poll_sync(&mut self) {
        if let Some(report) = crate::sync_source::take_report() {
            let _ = self.app.update(Message::SyncDone(report));
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
        }
    }

    fn poll_back(&mut self) {
        if BACK_REQUESTED.swap(false, Ordering::Relaxed) {
            let _ = self.app.update(Message::Back);
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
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
        let _ = self.app.update(Message::Viewport(
            viewport.logical_size().width,
            viewport.logical_size().height,
        ));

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

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("iced-android-blit"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("iced-android-sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("iced-android-bind-group-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("iced-android-pipeline-layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("iced-android-blit-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });

        let (texture, bind_group) = create_target_texture(
            &device,
            &bind_group_layout,
            &sampler,
            size.width,
            size.height,
        );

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
            texture,
            bind_group,
            pipeline,
            sampler,
            bind_group_layout,
        });
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.light_navigation = None;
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
        let (texture, bind_group) = create_target_texture(
            &data.device,
            &data.bind_group_layout,
            &data.sampler,
            width,
            height,
        );
        data.texture = texture;
        data.bind_group = bind_group;
        let _ = self
            .app
            .update(Message::Viewport(logical_width, logical_height));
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
        let frame_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let physical = data.viewport.physical_size();
        let mut pixmap = tiny_skia::Pixmap::new(physical.width, physical.height)
            .expect("create tiny-skia pixmap");
        let mut mask =
            tiny_skia::Mask::new(physical.width, physical.height).expect("create tiny-skia mask");

        let mut interface = UserInterface::build(
            self.app.view(),
            data.viewport.logical_size(),
            std::mem::take(&mut self.cache),
            &mut data.renderer,
        );
        let (state, _) = interface.update(
            &[Event::Window(
                window::Event::RedrawRequested(Instant::now()),
            )],
            self.cursor,
            &mut data.renderer,
            &mut data.clipboard,
            &mut Vec::new(),
        );
        if let user_interface::State::Updated {
            mouse_interaction, ..
        } = state
        {
            if let Some(icon) = conversion::mouse_interaction(mouse_interaction) {
                data.window.set_cursor(icon);
                data.window.set_cursor_visible(true);
            } else {
                data.window.set_cursor_visible(false);
            }
        }
        interface.draw(
            &mut data.renderer,
            &iced::Theme::Dark,
            &renderer::Style {
                text_color: Color::WHITE,
            },
            self.cursor,
        );
        self.cache = interface.into_cache();

        let mut pixels = pixmap.as_mut();
        data.renderer.draw(
            &mut pixels,
            &mut mask,
            &data.viewport,
            &[Rectangle::with_size(data.viewport.logical_size())],
            Color::BLACK,
        );

        upload_pixmap(
            &data.queue,
            &data.texture,
            pixmap.data(),
            physical.width,
            physical.height,
        );

        let mut encoder = data
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("iced-android-encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("iced-android-blit-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &frame_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&data.pipeline);
            pass.set_bind_group(0, &data.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        data.queue.submit([encoder.finish()]);
        frame.present();
    }
}

fn create_target_texture(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::BindGroup) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("iced-android-target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("iced-android-bind-group"),
        layout: bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    });
    (texture, bind_group)
}

fn upload_pixmap(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    data: &[u8],
    width: u32,
    height: u32,
) {
    let unpadded = (width * 4) as usize;
    let padded = (unpadded + 255) & !255;
    let mut bytes = Vec::with_capacity(padded * height as usize);
    for row in data.chunks_exact(unpadded) {
        bytes.extend_from_slice(row);
        bytes.resize(bytes.len() + (padded - unpadded), 0);
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(padded as u32),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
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
            if let Some(data) = &self.data {
                data.window.request_redraw();
            }
        }
        self.poll_audio();
        self.app.reload_library();
        let _ = self.app.update(Message::AutoSync);
        self.poll_import();
        self.sync_reader_back(true);
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, (): ()) {
        self.poll_sync();
        self.poll_audio();
        self.poll_text();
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

        let Some(data) = &mut self.data else {
            return;
        };

        let mut clear_touch_cursor = false;
        let mut page_tap = None;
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
            match touch.phase {
                TouchPhase::Started if self.touch.is_none() => {
                    let mut progress = None;
                    if self.app.can_scrub_progress() && self.app.in_reader_footer(position.y) {
                        // Measure the laid-out track, including the centered width cap on a spread.
                        let mut operation = ProgressBounds { id: crate::reader_progress::TRACK_ID.into(), bounds: None };
                        let mut interface = UserInterface::build(
                            self.app.view(), data.viewport.logical_size(), std::mem::take(&mut self.cache),
                            &mut data.renderer,
                        );
                        interface.operate(&data.renderer, &mut operation);
                        self.cache = interface.into_cache();
                        progress = operation.bounds.filter(|bounds| bounds.contains(position));
                    }
                    if let Some(bounds) = progress {
                        let fraction = crate::reader_progress::track_fraction(bounds, position.x);
                        let _ = self.app.update(Message::PreviewProgress(fraction));
                        data.window.request_redraw();
                    }
                    self.touch = Some(ScreenTouch {
                        id: touch.id, start: position, last_y: position.y, dragged: false, progress,
                    });
                }
                TouchPhase::Moved => {
                    if let Some(gesture) = self.touch.as_mut().filter(|gesture| gesture.id == touch.id) {
                        if let Some(bounds) = gesture.progress {
                            let fraction = crate::reader_progress::track_fraction(bounds, position.x);
                            if self.app.progress_preview.is_some_and(|preview| preview != fraction) {
                                let _ = self.app.update(Message::PreviewProgress(fraction));
                                data.window.request_redraw();
                            }
                        } else {
                            let delta = position - gesture.start;
                            gesture.dragged |= delta.x.abs().max(delta.y.abs()) >= 8.0;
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
                    let gesture = self.touch.take().expect("touch matches");
                    let delta = position - gesture.start;
                    let tap = !gesture.dragged && delta.x.abs().max(delta.y.abs()) < 8.0;
                    let on_page = reading && self.app.in_page_area(gesture.start.y);
                    let swipe = on_page && self.app.swipe_enabled()
                        && delta.x.abs() >= 48.0 && delta.x.abs() > delta.y.abs() * 1.5;
                    if let Some(bounds) = gesture.progress {
                        let fraction = crate::reader_progress::track_fraction(bounds, position.x);
                        let _ = self.app.update(Message::FinishProgress(fraction));
                    } else if swipe {
                        let _ = self.app.update(if delta.x < 0.0 { Message::Next } else { Message::Previous });
                        data.window.request_redraw();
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
                    if self.touch.as_ref().is_some_and(|gesture| gesture.progress.is_some()) {
                        let _ = self.app.update(Message::CancelProgress);
                    }
                    self.touch = None;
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
                    Message::FollowLink(href)
                        if href.contains("://") || href.starts_with("mailto:") =>
                    {
                        external = Some(href);
                    }
                    message => {
                        let _ = self.app.update(message);
                    }
                }
            }

            data.window.request_redraw();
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
                let _ = self.app.update(Message::ForgetSource(tree));
            }
            if let Some((method, request)) = import_audio
                && let Err(error) = self.audio_text_call(method, &request)
            {
                self.app.listening.notice = format!("Cannot start audio import: {error}");
            }
            self.send_audio_commands();
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // The document picker takes the activity off screen; Android destroys
        // the native window. Keep reader state, but rebuild the surface on
        // resume instead of drawing into the old one.
        let _ = self.app.update(Message::CancelProgress);
        self.touch = None;
        self.cursor = mouse::Cursor::Unavailable;
        self.data = None;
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
    if let Ok(mut proxy) = READER_WAKE.lock() {
        *proxy = Some(event_loop.create_proxy());
    }
    let mut runner = Runner::new(root, app_for_runner);
    event_loop
        .run_app(&mut runner)
        .expect("run Android event loop");
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeNightMode(
    _env: JNIEnv,
    _class: JClass,
    dark: jboolean,
) {
    NIGHT_MODE.store(if dark != 0 { 1 } else { 0 }, Ordering::Relaxed);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeFoldAngle(
    _env: JNIEnv,
    _class: JClass,
    degrees: jfloat,
) {
    if let Ok(mut slot) = FOLD_ANGLE.lock() {
        *slot = (degrees >= 0.0).then_some(degrees);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeVolume(
    _env: JNIEnv,
    _class: JClass,
    up: jboolean,
) -> jboolean {
    if !CAN_VOLUME.load(Ordering::Relaxed) {
        return jboolean::from(false);
    }
    VOLUME_REQUEST.store(if up != 0 { 1 } else { -1 }, Ordering::Relaxed);
    jboolean::from(true)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeBack(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    if !CAN_BACK.load(Ordering::Relaxed) {
        return jboolean::from(false);
    }
    BACK_REQUESTED.store(true, Ordering::Relaxed);
    wake_reader();
    jboolean::from(true)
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
    if let Ok(mut slot) = TEXT_RESULT.lock() {
        *slot = Some((id, text));
    }
    wake_reader();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_MainActivity_nativeImported(
    mut env: JNIEnv,
    _class: JClass,
    path: JString,
) {
    let path: String = env.get_string(&path).map(Into::into).unwrap_or_default();
    if let Some(name) = Path::new(&path).file_name().and_then(|name| name.to_str()) {
        if let Ok(mut slot) = IMPORTED.lock() {
            *slot = Some(name.to_string());
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ch_robitzs_rats_reader_AudioService_nativeChapter(
    mut env: JNIEnv, _class: JClass, root: JString, request: JString,
) -> jstring {
    let result = (|| -> anyhow::Result<String> {
        let root: String = env.get_string(&root)?.into();
        let request: String = env.get_string(&request)?.into();
        crate::listening::prepare(Path::new(&root), &request)
    })();
    let payload = result.unwrap_or_else(|error| serde_json::json!({ "error": error.to_string() }).to_string());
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
    if let Ok(mut audio) = AUDIO.lock() {
        if audio.current.as_ref() == Some(&event) { return }
        audio.serial = audio.serial.wrapping_add(1);
        audio.current = Some(event);
    }
    wake_reader();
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

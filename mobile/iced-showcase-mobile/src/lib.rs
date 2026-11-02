#![cfg(target_os = "android")]

use std::sync::Arc;

use iced::widget::{button, column, row, scrollable, text};
use iced::{Color, Element, Rectangle, Task};
use iced_showcase::fixtures::{
    IcedChromeFixture, IcedDialogFixture, IcedThemeFixture, iced_chrome_fixture,
    iced_dialog_fixture, iced_theme_fixture, iced_workspace_fixture,
};
use iced_showcase::replay::IcedReplayArtifact;
use iced_showcase::runtime::IcedShellState;
use iced_showcase::{gallery, views};
use iced_widgets::dialog::IcedDialogEvent;
use iced_winit::core::{Event, Font, Pixels, mouse, renderer, time::Instant, touch, window};
use iced_winit::graphics::Viewport;
use iced_winit::runtime::user_interface::{self, UserInterface};
use iced_winit::{Clipboard, conversion};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::platform::android::EventLoopBuilderExtAndroid;
use winit::platform::android::activity::AndroidApp;
use winit::window::{Window, WindowId};

#[derive(Debug, Clone)]
enum Message {
    Select(Section),
    Dialog(IcedDialogEvent),
    NoOp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Theme,
    Chrome,
    Dialog,
    Adapters,
    Workspace,
}

impl Section {
    const ALL: [Self; 5] = [
        Self::Theme,
        Self::Chrome,
        Self::Dialog,
        Self::Adapters,
        Self::Workspace,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Theme => "Theme",
            Self::Chrome => "Chrome",
            Self::Dialog => "Dialog",
            Self::Adapters => "Adapters",
            Self::Workspace => "Workspace",
        }
    }
}

struct Showcase {
    section: Section,
    theme_fixture: IcedThemeFixture,
    chrome_fixture: IcedChromeFixture,
    dialog_fixture: IcedDialogFixture,
    dialog_outcome: String,
    workspace_fixture: Vec<IcedReplayArtifact>,
    shell: IcedShellState,
}

impl Showcase {
    fn new() -> Self {
        let theme_fixture = iced_theme_fixture().expect("theme fixture");
        let chrome_fixture = iced_chrome_fixture(120);
        Self {
            section: Section::Theme,
            theme_fixture,
            chrome_fixture,
            dialog_fixture: iced_dialog_fixture().expect("dialog fixture"),
            dialog_outcome: "none".to_string(),
            workspace_fixture: iced_workspace_fixture(),
            shell: IcedShellState::default(),
        }
    }
}

fn update(state: &mut Showcase, message: Message) -> Task<Message> {
    match message {
        Message::Select(section) => {
            state.section = section;
            Task::none()
        }
        Message::NoOp => Task::none(),
        Message::Dialog(event) => {
            let outcome = state.dialog_fixture.apply(event);
            state.dialog_outcome = outcome.label();
            state.shell.record_diagnostics(&outcome.diagnostics);
            Task::none()
        }
    }
}

fn view(state: &Showcase) -> Element<'_, Message> {
    let selected_theme = &state.theme_fixture.themes[0];

    let mut tabs = row![].spacing(6);
    for section in Section::ALL {
        tabs = tabs.push(
            button(section.label())
                .on_press(Message::Select(section))
                .padding(6),
        );
    }

    let content: Element<'_, Message> = match state.section {
        Section::Theme => views::theme_tokens(&state.theme_fixture),
        Section::Chrome => views::chrome_shell(&state.chrome_fixture, &Message::NoOp),
        Section::Dialog => column![
            views::dialog_basic(&state.dialog_fixture, selected_theme, Message::Dialog),
            text(format!("dialog-outcome={}", state.dialog_outcome)),
        ]
        .spacing(selected_theme.gap)
        .into(),
        Section::Adapters => gallery::adapter_gallery(selected_theme, &Message::NoOp),
        Section::Workspace => views::workspace_shell_compact(
            state.shell.model.accepted_transitions,
            &state.workspace_fixture,
        ),
    };

    let body = column![
        text("Rats · Iced native").size(28),
        text(format!(
            "target={} · iced={} · backend=tiny-skia+android",
            iced_showcase::TARGET_TRIPLE,
            iced_showcase::ICED_VERSION
        )),
        tabs,
        content,
    ]
    .spacing(selected_theme.gap)
    .padding(8);

    views::themed_frame(selected_theme, scrollable(body))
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
    return vec4<f32>(color.rgb, 1.0);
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

struct Runner {
    data: Option<AppData>,
    showcase: Showcase,
    events: Vec<Event>,
    cache: user_interface::Cache,
    cursor: mouse::Cursor,
    modifiers: ModifiersState,
}

impl Runner {
    fn new() -> Self {
        Self {
            data: None,
            showcase: Showcase::new(),
            events: Vec::new(),
            cache: user_interface::Cache::new(),
            cursor: mouse::Cursor::Unavailable,
            modifiers: ModifiersState::default(),
        }
    }

    fn initialize(&mut self, event_loop: &ActiveEventLoop) {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..Default::default()
        });

        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes())
                .expect("create Android window"),
        );
        window.set_ime_allowed(true);

        let size = window.inner_size();
        let viewport = Viewport::with_physical_size(
            iced_winit::core::Size::new(size.width, size.height),
            window.scale_factor() as f32,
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

        let renderer = iced::Renderer::new(Font::default(), Pixels::from(16));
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
        let Some(data) = &mut self.data else {
            return;
        };
        data.viewport = Viewport::with_physical_size(
            iced_winit::core::Size::new(width, height),
            data.window.scale_factor() as f32,
        );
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
    }

    fn draw(&mut self) {
        let Some(data) = &mut self.data else {
            return;
        };

        let frame = match data.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::OutOfMemory) => {
                panic!("Android GPU surface is out of memory");
            }
            Err(_) => {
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
            view(&self.showcase),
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
            &views::shell_theme(),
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
        if self.data.is_none() {
            self.initialize(event_loop);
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

        let Some(data) = &mut self.data else {
            return;
        };

        if let WindowEvent::Touch(touch) = &event {
            if matches!(
                touch.phase,
                winit::event::TouchPhase::Started | winit::event::TouchPhase::Moved
            ) {
                let position =
                    conversion::cursor_position(touch.location, data.viewport.scale_factor());
                self.cursor = mouse::Cursor::Available(position);
                if matches!(touch.phase, winit::event::TouchPhase::Started) {
                    self.events
                        .push(Event::Mouse(mouse::Event::CursorMoved { position }));
                }
            }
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

        if let Some(event) =
            conversion::window_event(event, data.window.scale_factor() as f32, self.modifiers)
        {
            let event = match event {
                Event::Touch(touch::Event::FingerPressed { .. }) => {
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                }
                Event::Touch(touch::Event::FingerLifted { .. })
                | Event::Touch(touch::Event::FingerLost { .. }) => {
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                }
                Event::Touch(touch::Event::FingerMoved { position, .. }) => {
                    Event::Mouse(mouse::Event::CursorMoved { position })
                }
                event => event,
            };
            self.events.push(event);
        }

        if !self.events.is_empty() {
            let mut interface = UserInterface::build(
                view(&self.showcase),
                data.viewport.logical_size(),
                std::mem::take(&mut self.cache),
                &mut data.renderer,
            );
            let mut messages = Vec::new();
            let _ = interface.update(
                &self.events,
                self.cursor,
                &mut data.renderer,
                &mut data.clipboard,
                &mut messages,
            );
            self.events.clear();
            self.cache = interface.into_cache();

            for message in messages {
                let _ = update(&mut self.showcase, message);
            }

            data.window.request_redraw();
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {}
}

#[unsafe(no_mangle)]
pub fn android_main(android_app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let event_loop = EventLoop::with_user_event()
        .with_android_app(android_app)
        .build()
        .expect("create Android event loop");
    let mut runner = Runner::new();
    event_loop
        .run_app(&mut runner)
        .expect("run Android event loop");
}

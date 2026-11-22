//! Keep the live UI and one spare spread on the GPU. Motion changes only the
//! blit's coordinates/opacity; Iced does not lay out or rasterize every tick.

const SHADER: &str = r#"
struct Presentation {
    band: vec2<f32>,
    offset: f32,
    fraction: f32,
    live: u32,
    mode: u32, // 0: static, 1: slide, 2: fade, 3: slide at the book boundary
    committed: u32,
    padding: u32,
}

@group(0) @binding(0) var first: texture_2d<f32>;
@group(0) @binding(1) var second: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var<uniform> show: Presentation;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    let pos = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    return vec4<f32>(pos[idx], 0.0, 1.0);
}

fn pixel(slot: u32, uv: vec2<f32>) -> vec4<f32> {
    var color: vec4<f32>;
    if slot == 0u { color = textureSampleLevel(first, samp, uv, 0.0); }
    else { color = textureSampleLevel(second, samp, uv, 0.0); }
    // Iced's tiny-skia compositor packs pixels in desktop BGRA order.
    return vec4<f32>(color.bgr, 1.0);
}

@fragment
fn fs_main(@builtin(position) coord: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = coord.xy / vec2<f32>(textureDimensions(first));
    // Header, controls, and system navigation reserve never travel with a page.
    if show.mode == 0u || coord.y < show.band.x || coord.y >= show.band.y {
        return pixel(show.live, uv);
    }
    let leaving = show.live ^ show.committed;
    let arriving = 1u - leaving;
    if show.mode == 2u { return mix(pixel(leaving, uv), pixel(arriving, uv), show.fraction); }
    let x = uv.x + show.offset;
    if x >= 0.0 && x < 1.0 { return pixel(leaving, vec2<f32>(x, uv.y)); }
    if show.mode == 3u {
        // The navigation reserve at the bottom is filled with the page palette.
        return pixel(show.live, vec2<f32>(0.5, 1.0));
    }
    return pixel(arriving, vec2<f32>(x - sign(show.offset), uv.y));
}
"#;

pub(super) struct Blend {
    pub band: std::ops::Range<f32>,
    pub fraction: f32,
    pub forward: bool,
    pub committed: bool,
    pub fade: bool,
    pub has_neighbor: bool,
}

pub(super) struct Blit {
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    bindings: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    frames: [Option<wgpu::Texture>; 2],
    size: wgpu::Extent3d,
    live: usize,
}

impl Blit {
    pub(super) fn new(device: &wgpu::Device, format: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Folio spread blit"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Folio spread blit"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader, entry_point: Some("fs_main"), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Folio spread presentation"), size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let first = make_frame(device, size);
        let bindings = bind_frames(device, &pipeline, &sampler, &uniform, &first, &first);
        Self { pipeline, sampler, bindings, uniform, frames: [Some(first), None], size, live: 0 }
    }

    pub(super) fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        self.size.width = width;
        self.size.height = height;
        self.frames = [Some(make_frame(device, self.size)), None];
        self.live = 0;
        self.bind(device);
    }

    fn bind(&mut self, device: &wgpu::Device) {
        let first = self.frames[0].as_ref().expect("first frame");
        let second = self.frames[1].as_ref().unwrap_or(first);
        self.bindings = bind_frames(device, &self.pipeline, &self.sampler, &self.uniform, first, second);
    }

    fn reserve(&mut self, device: &wgpu::Device) {
        if self.frames[1].is_none() {
            self.frames[1] = Some(make_frame(device, self.size));
            self.bind(device);
        }
    }

    pub(super) fn turn(&mut self, device: &wgpu::Device) {
        self.reserve(device);
        self.live ^= 1;
    }

    pub(super) fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, pixels: &[u8], preview: bool) {
        if preview { self.reserve(device); }
        queue.write_texture(
            self.frames[self.live ^ usize::from(preview)].as_ref().expect("frame allocated").as_image_copy(),
            pixels,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.size.width * 4), rows_per_image: None },
            self.size,
        );
    }

    pub(super) fn present(
        &self, device: &wgpu::Device, queue: &wgpu::Queue, frame: wgpu::SurfaceTexture, blend: Option<Blend>,
    ) {
        let mut words = [0; 8];
        words[4] = self.live as u32;
        if let Some(blend) = blend {
            words[0] = blend.band.start.to_bits();
            words[1] = blend.band.end.to_bits();
            words[2] = (if blend.forward { blend.fraction } else { -blend.fraction }).to_bits();
            words[3] = blend.fraction.to_bits();
            words[5] = if blend.fade { 2 } else if blend.has_neighbor { 1 } else { 3 };
            words[6] = u32::from(blend.committed);
        }
        let mut bytes = [0; 32];
        for (chunk, word) in bytes.chunks_exact_mut(4).zip(words) { chunk.copy_from_slice(&word.to_le_bytes()); }
        queue.write_buffer(&self.uniform, 0, &bytes);

        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Folio frame") });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Folio frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view, resolve_target: None, depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
        frame.present();
    }
}

fn make_frame(device: &wgpu::Device, size: wgpu::Extent3d) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Folio raster frame"), size, mip_level_count: 1, sample_count: 1,
        dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[],
    })
}

fn bind_frames(
    device: &wgpu::Device, pipeline: &wgpu::RenderPipeline, sampler: &wgpu::Sampler, uniform: &wgpu::Buffer,
    first: &wgpu::Texture, second: &wgpu::Texture,
) -> wgpu::BindGroup {
    let view = |texture: &wgpu::Texture| texture.create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Folio frame textures"), layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view(first)) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view(second)) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(sampler) },
            wgpu::BindGroupEntry { binding: 3, resource: uniform.as_entire_binding() },
        ],
    })
}

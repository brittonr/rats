//! GPU-side projection for large single-set Gaussian scenes.
//!
//! The CPU projection path visits every Gaussian once per camera change, packs
//! an interleaved instance buffer and uploads it. At one million Gaussians
//! that is tens of milliseconds of main-thread work per frame, which no
//! worker-side sort can hide. This module keeps the Gaussian attributes in
//! two textures uploaded once at mount and evaluates exactly the same pinhole
//! and three-sigma footprint formula in the vertex shader:
//!
//! - `u_gaussians`: `RGBA32F` texels, three per Gaussian, holding position,
//!   scale, colour and opacity.
//! - `u_order`: an `R32UI` texture holding the worker's stable front-to-back
//!   permutation. A new order is a 4 MiB `texSubImage2D`, never a per-frame
//!   repack.
//!
//! A camera change then costs a handful of uniform writes, and the instance
//! order is resolved by `texelFetch` in the vertex shader. The CPU projector in
//! [`crate::model`] stays the host-tested oracle and the fallback for small
//! scenes, meshes and multi-set scenes.

use splat_core::{PrimitiveSet, SplatScene, ViewBasis};
use wasm_bindgen::JsCast;
use web_sys::WebGl2RenderingContext as Gl;

/// Vertex shader that projects each Gaussian from the attribute textures.
pub(crate) const GAUSSIAN_VERTEX_GPU: &str = r#"#version 300 es
precision highp float;
precision highp int;
uniform highp sampler2D u_gaussians;
uniform highp usampler2D u_order;
uniform vec3 u_camera_position;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_forward;
uniform vec2 u_center;
uniform vec2 u_resolution;
uniform float u_focal;
uniform float u_near;
uniform float u_far;
uniform int u_count;
in vec2 a_corner;
out vec2 v_local;
out vec4 v_color;
void main() {
    int instance = int(gl_InstanceID);
    int position = clamp(u_count - 1 - instance, 0, u_count - 1);
    uint sorted = texelFetch(u_order, ivec2(position & 1023, position >> 10), 0).r;
    ivec2 cell = ivec2(int(sorted % 1024u) * 3, int(sorted / 1024u));
    vec4 first = texelFetch(u_gaussians, cell, 0);
    vec4 second = texelFetch(u_gaussians, cell + ivec2(1, 0), 0);
    vec4 third = texelFetch(u_gaussians, cell + ivec2(2, 0), 0);
    vec3 relative = first.xyz - u_camera_position;
    float depth = dot(relative, u_forward);
    float x = dot(relative, u_right);
    float y = dot(relative, u_up);
    float inverse = 1.0 / depth;
    float max_scale = max(max(abs(first.w), abs(second.x)), abs(second.y));
    float radius_pixels = 3.0 * max_scale * u_focal * inverse;
    vec2 pixel = u_center + vec2(x, -y) * u_focal * inverse;
    vec2 ndc = vec2(2.0 * pixel.x / u_resolution.x - 1.0, 1.0 - 2.0 * pixel.y / u_resolution.y);
    vec2 axes =
        max(vec2(radius_pixels * 2.0 / u_resolution.x, radius_pixels * 2.0 / u_resolution.y), vec2(1.0e-6));
    v_local = a_corner;
    v_color = vec4(second.z, second.w, third.x, clamp(third.y, 0.0, 1.0));
    if (depth < u_near || depth > u_far || isnan(radius_pixels) || isinf(radius_pixels)) {
        gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
        v_local = vec2(2.0);
        v_color = vec4(0.0);
        return;
    }
    gl_Position = vec4(ndc + a_corner * axes, 0.0, 1.0);
}
"#;

/// Gaussians per texture row; the order texture is this wide.
const ROW: usize = 1024;
/// `RGBA32F` texels per Gaussian.
const TEXELS_PER_GAUSSIAN: usize = 3;

struct Uniforms {
    gaussians: web_sys::WebGlUniformLocation,
    order: web_sys::WebGlUniformLocation,
    camera_position: web_sys::WebGlUniformLocation,
    right: web_sys::WebGlUniformLocation,
    up: web_sys::WebGlUniformLocation,
    forward: web_sys::WebGlUniformLocation,
    center: web_sys::WebGlUniformLocation,
    resolution: web_sys::WebGlUniformLocation,
    focal: web_sys::WebGlUniformLocation,
    near: web_sys::WebGlUniformLocation,
    far: web_sys::WebGlUniformLocation,
    count: web_sys::WebGlUniformLocation,
}

/// The attribute textures and uniforms of one GPU-projected Gaussian set.
pub(crate) struct GpuGaussians {
    data: web_sys::WebGlTexture,
    order: web_sys::WebGlTexture,
    uniforms: Uniforms,
    count: usize,
}

impl GpuGaussians {
    /// Uploads the Gaussian attributes once and allocates an identity order.
    ///
    /// # Errors
    ///
    /// Returns a stable token when a texture, upload, or uniform location is
    /// unavailable.
    pub(crate) fn create(gl: &Gl, program: &web_sys::WebGlProgram, scene: &SplatScene) -> Result<Self, &'static str> {
        let [PrimitiveSet::Gaussians(items)] = scene.sets() else {
            return Err("gpu-transform-not-gaussian-set");
        };
        let count = items.len();
        let rows = count.div_ceil(ROW);
        let width = ROW * TEXELS_PER_GAUSSIAN;
        let mut data = vec![0.0_f32; width * rows * 4];
        for (index, gaussian) in items.iter().enumerate() {
            let x = (index % ROW) * TEXELS_PER_GAUSSIAN;
            let row = index / ROW;
            write_texel(
                &mut data,
                width,
                x,
                row,
                [
                    gaussian.position[0],
                    gaussian.position[1],
                    gaussian.position[2],
                    gaussian.scale[0],
                ],
            );
            write_texel(
                &mut data,
                width,
                x + 1,
                row,
                [
                    gaussian.scale[1],
                    gaussian.scale[2],
                    gaussian.color[0],
                    gaussian.color[1],
                ],
            );
            write_texel(&mut data, width, x + 2, row, [gaussian.color[2], gaussian.opacity, 0.0, 0.0]);
        }

        let texture = gl.create_texture().ok_or("texture-create-failed")?;
        let order = gl.create_texture().ok_or("texture-create-failed")?;
        gl.pixel_storei(Gl::UNPACK_ALIGNMENT, 1);
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
        nearest_texture(gl);
        let view = unsafe { js_sys::Float32Array::view(&data) };
        let view: wasm_bindgen::JsValue = view.into();
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA32F as i32,
            width as i32,
            rows as i32,
            0,
            Gl::RGBA,
            Gl::FLOAT,
            Some(view.unchecked_ref()),
        )
        .map_err(|_| "texture-upload-failed")?;

        let order_scratch = (0..ROW * rows)
            .map(|index| {
                if index < count {
                    u32::try_from(index).unwrap_or(0)
                } else {
                    0
                }
            })
            .collect::<Vec<u32>>();
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&order));
        nearest_texture(gl);
        let order_view = unsafe { js_sys::Uint32Array::view(&order_scratch) };
        let order_view: wasm_bindgen::JsValue = order_view.into();
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
            Gl::TEXTURE_2D,
            0,
            Gl::R32UI as i32,
            ROW as i32,
            rows as i32,
            0,
            Gl::RED_INTEGER,
            Gl::UNSIGNED_INT,
            Some(order_view.unchecked_ref()),
        )
        .map_err(|_| "texture-upload-failed")?;
        gl.bind_texture(Gl::TEXTURE_2D, None);

        let uniforms = Uniforms {
            gaussians: uniform(gl, program, "u_gaussians")?,
            order: uniform(gl, program, "u_order")?,
            camera_position: uniform(gl, program, "u_camera_position")?,
            right: uniform(gl, program, "u_right")?,
            up: uniform(gl, program, "u_up")?,
            forward: uniform(gl, program, "u_forward")?,
            center: uniform(gl, program, "u_center")?,
            resolution: uniform(gl, program, "u_resolution")?,
            focal: uniform(gl, program, "u_focal")?,
            near: uniform(gl, program, "u_near")?,
            far: uniform(gl, program, "u_far")?,
            count: uniform(gl, program, "u_count")?,
        };
        Ok(Self {
            data: texture,
            order,
            uniforms,
            count,
        })
    }

    /// Replaces the sorted order with the worker's stable front-to-back
    /// permutation. The texture holds it as-is; the vertex shader reverses it
    /// for back-to-front source-alpha blending. The transferred array is
    /// uploaded directly, with no wasm-side copy.
    pub(crate) fn upload_order(&self, gl: &Gl, order: &js_sys::Uint32Array) {
        if order.length() as usize != self.count {
            return;
        }
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.order));
        let full_rows = self.count / ROW;
        if full_rows > 0 {
            let view: wasm_bindgen::JsValue = order.clone().into();
            let _ = gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_array_buffer_view(
                Gl::TEXTURE_2D,
                0,
                0,
                0,
                ROW as i32,
                full_rows as i32,
                Gl::RED_INTEGER,
                Gl::UNSIGNED_INT,
                Some(view.unchecked_ref()),
            );
        }
        let remainder = self.count % ROW;
        if remainder > 0 {
            let tail = order.subarray((full_rows * ROW) as u32, self.count as u32);
            let view: wasm_bindgen::JsValue = tail.into();
            let _ = gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_array_buffer_view(
                Gl::TEXTURE_2D,
                0,
                0,
                full_rows as i32,
                remainder as i32,
                1,
                Gl::RED_INTEGER,
                Gl::UNSIGNED_INT,
                Some(view.unchecked_ref()),
            );
        }
        gl.bind_texture(Gl::TEXTURE_2D, None);
    }

    /// Writes the camera uniforms for one frame.
    pub(crate) fn bind(&self, gl: &Gl, basis: &ViewBasis, width: u32, height: u32) {
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.data));
        gl.uniform1i(Some(&self.uniforms.gaussians), 0);
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.order));
        gl.uniform1i(Some(&self.uniforms.order), 1);
        gl.uniform3f(Some(&self.uniforms.camera_position), basis.position[0], basis.position[1], basis.position[2]);
        gl.uniform3f(Some(&self.uniforms.right), basis.right[0], basis.right[1], basis.right[2]);
        gl.uniform3f(Some(&self.uniforms.up), basis.up[0], basis.up[1], basis.up[2]);
        gl.uniform3f(Some(&self.uniforms.forward), basis.forward[0], basis.forward[1], basis.forward[2]);
        gl.uniform2f(Some(&self.uniforms.center), basis.center[0], basis.center[1]);
        gl.uniform2f(Some(&self.uniforms.resolution), width as f32, height as f32);
        gl.uniform1f(Some(&self.uniforms.focal), basis.focal);
        gl.uniform1f(Some(&self.uniforms.near), basis.near);
        gl.uniform1f(Some(&self.uniforms.far), basis.far);
        gl.uniform1i(Some(&self.uniforms.count), i32::try_from(self.count).unwrap_or(i32::MAX));
    }

    /// Number of instanced quads submitted for this set.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Releases both textures.
    pub(crate) fn delete(&self, gl: &Gl) {
        gl.delete_texture(Some(&self.data));
        gl.delete_texture(Some(&self.order));
    }
}

fn write_texel(data: &mut [f32], width: usize, x: usize, row: usize, texel: [f32; 4]) {
    let offset = (row * width + x) * 4;
    if let Some(slot) = data.get_mut(offset..offset + 4) {
        slot.copy_from_slice(&texel);
    }
}

fn nearest_texture(gl: &Gl) {
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::NEAREST as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::NEAREST as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE as i32);
}

fn uniform(
    gl: &Gl,
    program: &web_sys::WebGlProgram,
    name: &str,
) -> Result<web_sys::WebGlUniformLocation, &'static str> {
    gl.get_uniform_location(program, name).ok_or("gaussian-uniform-missing")
}

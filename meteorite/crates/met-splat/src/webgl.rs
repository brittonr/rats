//! WebGL2 renderer for Gaussian quads and opaque meshes.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::{Signal, WritableExt};
use splat_core::orbit::OrbitCamera;
use splat_core::{SplatError, SplatScene};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::WebGl2RenderingContext as Gl;

use crate::model::{
    DrawData, SplatLifecycle, WORKER_SORT_THRESHOLD, gaussian_sort_keys, project_draw_data,
    project_draw_data_with_order,
};
use crate::worker::SortWorker;

const GAUSSIAN_VERTEX: &str = r#"#version 300 es
precision highp float;
in vec2 a_corner;
in vec2 a_center;
in vec2 a_axes;
in vec4 a_color;
out vec2 v_local;
out vec4 v_color;
void main() {
    vec2 position = a_center + a_corner * a_axes;
    gl_Position = vec4(position, 0.0, 1.0);
    v_local = a_corner;
    v_color = a_color;
}
"#;

const GAUSSIAN_FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec2 v_local;
in vec4 v_color;
out vec4 out_color;
void main() {
    float radius2 = dot(v_local, v_local);
    if (radius2 > 1.0) {
        discard;
    }
    float falloff = exp(-4.5 * radius2);
    float alpha = v_color.a * falloff;
    if (alpha < (1.0 / 255.0)) {
        discard;
    }
    out_color = vec4(v_color.rgb, alpha);
}
"#;

const MESH_VERTEX: &str = r#"#version 300 es
precision highp float;
in vec3 a_position;
in vec4 a_color;
out vec4 v_color;
void main() {
    gl_Position = vec4(a_position, 1.0);
    v_color = a_color;
}
"#;

const MESH_FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec4 v_color;
out vec4 out_color;
void main() {
    out_color = v_color;
}
"#;

/// One mounted WebGL2 splat renderer.
pub struct Renderer {
    canvas: web_sys::HtmlCanvasElement,
    gl: Gl,
    gaussian_program: web_sys::WebGlProgram,
    gaussian_vertex: web_sys::WebGlShader,
    gaussian_fragment: web_sys::WebGlShader,
    gaussian_vao: web_sys::WebGlVertexArrayObject,
    corner_buffer: web_sys::WebGlBuffer,
    gaussian_instance_buffer: web_sys::WebGlBuffer,
    mesh_program: web_sys::WebGlProgram,
    mesh_vertex: web_sys::WebGlShader,
    mesh_fragment: web_sys::WebGlShader,
    mesh_vao: web_sys::WebGlVertexArrayObject,
    mesh_vertex_buffer: web_sys::WebGlBuffer,
    mesh_index_buffer: web_sys::WebGlBuffer,
    lost: Closure<dyn FnMut(web_sys::Event)>,
    restored: Closure<dyn FnMut(web_sys::Event)>,
    lifecycle: Signal<SplatLifecycle>,
    scene: SplatScene,
    camera: splat_core::Camera,
    width: u32,
    height: u32,
    worker: RefCell<Option<SortWorker>>,
}

impl Renderer {
    /// Builds every GL object, renders the first frame and starts the worker
    /// sort for large Gaussian scenes.
    ///
    /// # Errors
    ///
    /// Returns a stable token when the canvas or WebGL2 context is absent, a
    /// shader fails to compile, or the first frame cannot be projected.
    pub fn mount(
        canvas_id: &str,
        scene: &SplatScene,
        orbit: &OrbitCamera,
        width: u32,
        height: u32,
        lifecycle: Signal<SplatLifecycle>,
    ) -> Result<Rc<Self>, &'static str> {
        let document = web_sys::window().and_then(|window| window.document()).ok_or("document-unavailable")?;
        let canvas = document
            .get_element_by_id(canvas_id)
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .ok_or("canvas-unavailable")?;
        canvas.set_width(width);
        canvas.set_height(height);
        let gl = canvas
            .get_context("webgl2")
            .ok()
            .flatten()
            .and_then(|value| value.dyn_into::<Gl>().ok())
            .ok_or("webgl2-unavailable")?;

        let gaussian_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, GAUSSIAN_VERTEX)?;
        let gaussian_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, GAUSSIAN_FRAGMENT)?;
        let gaussian_program = link_program(&gl, &gaussian_vertex, &gaussian_fragment)?;
        let mesh_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, MESH_VERTEX)?;
        let mesh_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, MESH_FRAGMENT)?;
        let mesh_program = link_program(&gl, &mesh_vertex, &mesh_fragment)?;

        let (gaussian_vao, corner_buffer, gaussian_instance_buffer) = create_gaussian_buffers(&gl, &gaussian_program)?;
        let (mesh_vao, mesh_vertex_buffer, mesh_index_buffer) = create_mesh_buffers(&gl, &mesh_program)?;

        let lost_canvas = canvas.clone();
        let mut lost_lifecycle = lifecycle;
        let lost = Closure::wrap(Box::new(move |event: web_sys::Event| {
            event.prevent_default();
            let _ = lost_canvas.set_attribute("data-splat-webgl-status", "context-lost");
            lost_lifecycle.write().context_lost();
        }) as Box<dyn FnMut(_)>);
        let restored_canvas = canvas.clone();
        let mut restored_lifecycle = lifecycle;
        let restored = Closure::wrap(Box::new(move |_event: web_sys::Event| {
            let _ = restored_canvas.set_attribute("data-splat-webgl-status", "restoring");
            restored_lifecycle.write().context_restored();
        }) as Box<dyn FnMut(_)>);
        canvas
            .add_event_listener_with_callback("webglcontextlost", lost.as_ref().unchecked_ref())
            .map_err(|_| "context-listener-failed")?;
        canvas
            .add_event_listener_with_callback("webglcontextrestored", restored.as_ref().unchecked_ref())
            .map_err(|_| "context-listener-failed")?;
        let _ = canvas.set_attribute("data-splat-webgl-status", "mounted");

        let renderer = Rc::new(Self {
            canvas,
            gl,
            gaussian_program,
            gaussian_vertex,
            gaussian_fragment,
            gaussian_vao,
            corner_buffer,
            gaussian_instance_buffer,
            mesh_program,
            mesh_vertex,
            mesh_fragment,
            mesh_vao,
            mesh_vertex_buffer,
            mesh_index_buffer,
            lost,
            restored,
            lifecycle,
            scene: scene.clone(),
            camera: orbit.camera(),
            width,
            height,
            worker: RefCell::new(None),
        });
        renderer.render().map_err(|_| "first-render-failed")?;
        renderer.start_worker_sort();
        Ok(renderer)
    }

    /// Projects and draws the full scene with the CPU sort.
    ///
    /// # Errors
    ///
    /// Propagates projection errors from `splat-core`.
    pub fn render(&self) -> Result<(), SplatError> {
        let data = project_draw_data(&self.scene, &self.camera, self.width, self.height)?;
        self.draw(&data);
        Ok(())
    }

    fn start_worker_sort(self: &Rc<Self>) {
        if self.worker.borrow().is_some() {
            return;
        }
        let Some(keys) = gaussian_sort_keys(&self.scene, &self.camera) else {
            return;
        };
        if keys.len() < WORKER_SORT_THRESHOLD {
            return;
        }
        let weak = Rc::downgrade(self);
        let callback = move |order: Vec<u32>| {
            if let Some(renderer) = weak.upgrade() {
                renderer.apply_worker_order(&order);
            }
        };
        if let Ok(worker) = SortWorker::start(&keys, callback) {
            *self.worker.borrow_mut() = Some(worker);
        }
    }

    fn apply_worker_order(&self, order: &[u32]) {
        if let Ok(data) = project_draw_data_with_order(&self.scene, &self.camera, self.width, self.height, Some(order))
        {
            self.draw(&data);
        }
    }

    fn draw(&self, data: &DrawData) {
        let gl = &self.gl;
        gl.viewport(0, 0, self.width as i32, self.height as i32);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.depth_mask(true);

        if !data.mesh_indices.is_empty() {
            gl.enable(Gl::DEPTH_TEST);
            gl.depth_func(Gl::LEQUAL);
            gl.disable(Gl::BLEND);
            gl.use_program(Some(&self.mesh_program));
            gl.bind_vertex_array(Some(&self.mesh_vao));
            let vertices = js_sys::Float32Array::from(data.mesh_buffer().as_slice());
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.mesh_vertex_buffer));
            gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &vertices, Gl::DYNAMIC_DRAW);
            let indices = js_sys::Uint32Array::from(data.mesh_indices.as_slice());
            gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&self.mesh_index_buffer));
            gl.buffer_data_with_array_buffer_view(Gl::ELEMENT_ARRAY_BUFFER, &indices, Gl::DYNAMIC_DRAW);
            gl.draw_elements_with_i32(Gl::TRIANGLES, data.mesh_indices.len() as i32, Gl::UNSIGNED_INT, 0);
        }

        if !data.gaussians.is_empty() {
            gl.disable(Gl::DEPTH_TEST);
            gl.enable(Gl::BLEND);
            gl.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(&self.gaussian_program));
            gl.bind_vertex_array(Some(&self.gaussian_vao));
            let instances = js_sys::Float32Array::from(data.gaussian_buffer().as_slice());
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.gaussian_instance_buffer));
            gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &instances, Gl::DYNAMIC_DRAW);
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, data.gaussians.len() as i32);
        }
        gl.bind_vertex_array(None);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self
            .canvas
            .remove_event_listener_with_callback("webglcontextlost", self.lost.as_ref().unchecked_ref());
        let _ = self
            .canvas
            .remove_event_listener_with_callback("webglcontextrestored", self.restored.as_ref().unchecked_ref());
        let _ = self.worker.borrow_mut().take();
        self.gl.delete_buffer(Some(&self.corner_buffer));
        self.gl.delete_buffer(Some(&self.gaussian_instance_buffer));
        self.gl.delete_vertex_array(Some(&self.gaussian_vao));
        self.gl.delete_buffer(Some(&self.mesh_vertex_buffer));
        self.gl.delete_buffer(Some(&self.mesh_index_buffer));
        self.gl.delete_vertex_array(Some(&self.mesh_vao));
        self.gl.delete_program(Some(&self.gaussian_program));
        self.gl.delete_shader(Some(&self.gaussian_vertex));
        self.gl.delete_shader(Some(&self.gaussian_fragment));
        self.gl.delete_program(Some(&self.mesh_program));
        self.gl.delete_shader(Some(&self.mesh_vertex));
        self.gl.delete_shader(Some(&self.mesh_fragment));
        let _ = self.lifecycle;
    }
}

fn compile_shader(gl: &Gl, kind: u32, source: &str) -> Result<web_sys::WebGlShader, &'static str> {
    let shader = gl.create_shader(kind).ok_or("shader-create-failed")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).as_bool().unwrap_or(false) {
        Ok(shader)
    } else {
        gl.delete_shader(Some(&shader));
        Err("shader-compile-failed")
    }
}

fn link_program(
    gl: &Gl,
    vertex: &web_sys::WebGlShader,
    fragment: &web_sys::WebGlShader,
) -> Result<web_sys::WebGlProgram, &'static str> {
    let program = gl.create_program().ok_or("program-create-failed")?;
    gl.attach_shader(&program, vertex);
    gl.attach_shader(&program, fragment);
    gl.link_program(&program);
    if gl.get_program_parameter(&program, Gl::LINK_STATUS).as_bool().unwrap_or(false) {
        Ok(program)
    } else {
        gl.delete_program(Some(&program));
        Err("program-link-failed")
    }
}

fn create_gaussian_buffers(
    gl: &Gl,
    program: &web_sys::WebGlProgram,
) -> Result<(web_sys::WebGlVertexArrayObject, web_sys::WebGlBuffer, web_sys::WebGlBuffer), &'static str> {
    let vao = gl.create_vertex_array().ok_or("vao-create-failed")?;
    gl.bind_vertex_array(Some(&vao));

    let corner_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&corner_buffer));
    let corners = js_sys::Float32Array::from(&[-1.0_f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0][..]);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &corners, Gl::STATIC_DRAW);
    let corner = attribute(gl, program, "a_corner");
    gl.enable_vertex_attrib_array(corner);
    gl.vertex_attrib_pointer_with_i32(corner, 2, Gl::FLOAT, false, 0, 0);

    let instance_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&instance_buffer));
    let empty = js_sys::Float32Array::new_with_length(0);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &empty, Gl::DYNAMIC_DRAW);
    let stride = (crate::model::GAUSSIAN_STRIDE_FLOATS * 4) as i32;
    let center = attribute(gl, program, "a_center");
    let axes = attribute(gl, program, "a_axes");
    let color = attribute(gl, program, "a_color");
    for (location, size, offset) in [(center, 2, 0), (axes, 2, 8), (color, 4, 16)] {
        gl.enable_vertex_attrib_array(location);
        gl.vertex_attrib_pointer_with_i32(location, size, Gl::FLOAT, false, stride, offset);
        gl.vertex_attrib_divisor(location, 1);
    }
    gl.bind_vertex_array(None);
    Ok((vao, corner_buffer, instance_buffer))
}

fn create_mesh_buffers(
    gl: &Gl,
    program: &web_sys::WebGlProgram,
) -> Result<(web_sys::WebGlVertexArrayObject, web_sys::WebGlBuffer, web_sys::WebGlBuffer), &'static str> {
    let vao = gl.create_vertex_array().ok_or("vao-create-failed")?;
    gl.bind_vertex_array(Some(&vao));
    let vertex_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&vertex_buffer));
    let empty = js_sys::Float32Array::new_with_length(0);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &empty, Gl::DYNAMIC_DRAW);
    let stride = (crate::model::MESH_STRIDE_FLOATS * 4) as i32;
    let position = attribute(gl, program, "a_position");
    let color = attribute(gl, program, "a_color");
    gl.enable_vertex_attrib_array(position);
    gl.vertex_attrib_pointer_with_i32(position, 3, Gl::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(color);
    gl.vertex_attrib_pointer_with_i32(color, 4, Gl::FLOAT, false, stride, 12);
    let index_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&index_buffer));
    gl.bind_vertex_array(None);
    Ok((vao, vertex_buffer, index_buffer))
}

fn attribute(gl: &Gl, program: &web_sys::WebGlProgram, name: &str) -> u32 {
    u32::try_from(gl.get_attrib_location(program, name)).unwrap_or(0)
}

use crate::camera::Camera;
use arc_scene::Scene;
use bytemuck::{Pod, Zeroable};
use eframe::{
    egui,
    egui_wgpu::RenderState,
    wgpu::{self, util::DeviceExt},
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    color: [f32; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct EdgeVertex {
    start: [f32; 3],
    end: [f32; 3],
    endpoint: f32,
    side: f32,
    color: [f32; 3],
    _padding: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_projection: [[f32; 4]; 4],
    viewport_size: [f32; 2],
    edge_width_pixels: f32,
    edge_depth_bias: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VisualStyle {
    Wireframe,
    HiddenLine,
    #[default]
    Shading,
}
impl VisualStyle {
    pub const ALL: [Self; 3] = [Self::Wireframe, Self::HiddenLine, Self::Shading];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Wireframe => "Wireframe",
            Self::HiddenLine => "Hidden Line",
            Self::Shading => "Shading",
        }
    }
}

pub struct ViewportRenderer {
    state: RenderState,
    shading_pipeline: wgpu::RenderPipeline,
    hidden_line_surface_pipeline: wgpu::RenderPipeline,
    visible_line_pipeline: wgpu::RenderPipeline,
    visible_edge_pipeline: wgpu::RenderPipeline,
    wire_edge_pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    vertices: wgpu::Buffer,
    vertex_count: u32,
    edges: wgpu::Buffer,
    edge_count: u32,
    grid: wgpu::Buffer,
    grid_count: u32,
    size: [u32; 2],
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    texture_id: egui::TextureId,
}

impl ViewportRenderer {
    pub fn new(state: RenderState, scene: &Scene) -> Self {
        let device = &state.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Arc shaded geometry"),
            source: wgpu::ShaderSource::Wgsl(include_str!("viewport.wgsl").into()),
        });
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera matrix"),
            contents: bytemuck::bytes_of(&Uniforms::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Camera layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera bind group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Viewport layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let make_pipeline = |label, topology, fragment, depth_write, depth_compare, depth_bias| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label), layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader, entry_point: Some("vs_main"), compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3] }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader, entry_point: Some(fragment), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba8Unorm, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState { topology, cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: depth_write,
                depth_compare, stencil: Default::default(), bias: depth_bias }),
            multisample: Default::default(), multiview: None, cache: None,
        })
        };
        let shading_pipeline = make_pipeline(
            "White shading",
            wgpu::PrimitiveTopology::TriangleList,
            "fs_main",
            true,
            wgpu::CompareFunction::LessEqual,
            Default::default(),
        );
        let hidden_line_surface_pipeline = make_pipeline(
            "Hidden Line occluding surfaces",
            wgpu::PrimitiveTopology::TriangleList,
            "fs_hidden",
            true,
            wgpu::CompareFunction::LessEqual,
            Default::default(),
        );
        let visible_line_pipeline = make_pipeline(
            "Visible grid lines",
            wgpu::PrimitiveTopology::LineList,
            "fs_line",
            false,
            wgpu::CompareFunction::LessEqual,
            wgpu::DepthBiasState {
                constant: -2,
                slope_scale: -1.0,
                clamp: 0.0,
            },
        );
        let make_edge_pipeline = |label, depth_compare| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_edge"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<EdgeVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3,
                            1 => Float32x3,
                            2 => Float32,
                            3 => Float32,
                            4 => Float32x3
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_line"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: false,
                    depth_compare,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let visible_edge_pipeline = make_edge_pipeline(
            "Depth-tested constant-width edges",
            wgpu::CompareFunction::LessEqual,
        );
        let wire_edge_pipeline = make_edge_pipeline(
            "Unoccluded constant-width edges",
            wgpu::CompareFunction::Always,
        );
        let (vertices, vertex_count) = Self::mesh_buffer(device, scene);
        let (edges, edge_count) = Self::edge_buffer(device, scene);
        let mut lines = Vec::new();
        let mut line = |a: [f32; 3], b: [f32; 3], color| {
            for position in [a, b] {
                lines.push(Vertex {
                    position,
                    normal: [0.0; 3],
                    color,
                });
            }
        };
        for i in -10..=10 {
            if i == 0 {
                continue;
            }
            let x = i as f32 * 0.1;
            line([x, -1.0, -0.001], [x, 1.0, -0.001], [0.79; 3]);
            line([-1.0, x, -0.001], [1.0, x, -0.001], [0.79; 3]);
        }
        line([-1.0, 0.0, -0.001], [1.0, 0.0, -0.001], [0.65, 0.31, 0.30]);
        line([0.0, -1.0, -0.001], [0.0, 1.0, -0.001], [0.32, 0.52, 0.38]);
        let grid_count = lines.len() as u32;
        let grid = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Ground grid, 0.1 meters"),
            contents: bytemuck::cast_slice(&lines),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let (color, depth) = Self::targets(device, [1, 1]);
        let texture_id = state.renderer.write().register_native_texture(
            device,
            &color,
            wgpu::FilterMode::Linear,
        );
        Self {
            state,
            shading_pipeline,
            hidden_line_surface_pipeline,
            visible_line_pipeline,
            visible_edge_pipeline,
            wire_edge_pipeline,
            uniform,
            bind_group,
            vertices,
            vertex_count,
            edges,
            edge_count,
            grid,
            grid_count,
            size: [1, 1],
            color,
            depth,
            texture_id,
        }
    }
    fn mesh_buffer(device: &wgpu::Device, scene: &Scene) -> (wgpu::Buffer, u32) {
        let vertices: Vec<_> = scene
            .triangles
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|t| {
                let normal = (t[1] - t[0])
                    .cross(t[2] - t[0])
                    .normalize_or_zero()
                    .as_vec3()
                    .to_array();
                t.iter().map(move |p| Vertex {
                    position: p.as_vec3().to_array(),
                    normal,
                    color: [1.0; 3],
                })
            })
            .collect();
        (
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("OCCT tessellation"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            vertices.len() as u32,
        )
    }
    fn edge_buffer(device: &wgpu::Device, scene: &Scene) -> (wgpu::Buffer, u32) {
        let vertices: Vec<_> = scene
            .edge_lines
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|segment| {
                let start = segment[0].as_vec3().to_array();
                let end = segment[1].as_vec3().to_array();
                let vertex = |endpoint, side| EdgeVertex {
                    start,
                    end,
                    endpoint,
                    side,
                    color: [0.12; 3],
                    _padding: 0.0,
                };
                [
                    vertex(0.0, -1.0),
                    vertex(0.0, 1.0),
                    vertex(1.0, 1.0),
                    vertex(0.0, -1.0),
                    vertex(1.0, 1.0),
                    vertex(1.0, -1.0),
                ]
            })
            .collect();
        (
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("OCCT topological edges"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            vertices.len() as u32,
        )
    }
    pub fn set_scene(&mut self, scene: &Scene) {
        (self.vertices, self.vertex_count) = Self::mesh_buffer(&self.state.device, scene);
        (self.edges, self.edge_count) = Self::edge_buffer(&self.state.device, scene);
    }
    fn targets(device: &wgpu::Device, size: [u32; 2]) -> (wgpu::TextureView, wgpu::TextureView) {
        let make = |format, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("Viewport target"),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        (
            make(
                wgpu::TextureFormat::Rgba8Unorm,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            ),
            make(
                wgpu::TextureFormat::Depth32Float,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            ),
        )
    }
    pub fn render(
        &mut self,
        camera: &Camera,
        scene: &Scene,
        size: [u32; 2],
        style: VisualStyle,
        show_grid: bool,
    ) -> egui::TextureId {
        let max = self.state.device.limits().max_texture_dimension_2d;
        let size = [size[0].clamp(1, max), size[1].clamp(1, max)];
        if self.size != size {
            (self.color, self.depth) = Self::targets(&self.state.device, size);
            self.size = size;
            self.state
                .renderer
                .write()
                .update_egui_texture_from_wgpu_texture(
                    &self.state.device,
                    &self.color,
                    wgpu::FilterMode::Linear,
                    self.texture_id,
                );
        }
        let uniforms = Uniforms {
            view_projection: camera
                .matrix(size[0] as f64 / size[1] as f64, scene.bounds)
                .as_mat4()
                .to_cols_array_2d(),
            viewport_size: [size[0] as f32, size[1] as f32],
            edge_width_pixels: 1.5,
            // Moves the overlay slightly toward the camera after projection. This avoids
            // coplanar depth disagreement without making genuinely occluded edges visible.
            edge_depth_bias: 1e-5,
        };
        self.state
            .queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniforms));
        let mut encoder =
            self.state
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Arc viewport"),
                });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Visual style scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 217.0 / 255.0,
                            g: 217.0 / 255.0,
                            b: 217.0 / 255.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind_group, &[]);
            match style {
                VisualStyle::Wireframe => {}
                VisualStyle::HiddenLine => {
                    pass.set_pipeline(&self.hidden_line_surface_pipeline);
                    pass.set_vertex_buffer(0, self.vertices.slice(..));
                    pass.draw(0..self.vertex_count, 0..1);
                }
                VisualStyle::Shading => {
                    pass.set_pipeline(&self.shading_pipeline);
                    pass.set_vertex_buffer(0, self.vertices.slice(..));
                    pass.draw(0..self.vertex_count, 0..1);
                }
            }
            if show_grid {
                pass.set_pipeline(&self.visible_line_pipeline);
                pass.set_vertex_buffer(0, self.grid.slice(..));
                pass.draw(0..self.grid_count, 0..1);
            }
            pass.set_pipeline(match style {
                VisualStyle::Wireframe => &self.wire_edge_pipeline,
                VisualStyle::HiddenLine | VisualStyle::Shading => &self.visible_edge_pipeline,
            });
            pass.set_vertex_buffer(0, self.edges.slice(..));
            pass.draw(0..self.edge_count, 0..1);
        }
        self.state.queue.submit([encoder.finish()]);
        self.texture_id
    }
}
impl Drop for ViewportRenderer {
    fn drop(&mut self) {
        self.state.renderer.write().free_texture(&self.texture_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn offscreen_gpu_pipeline_renders_cube_and_nurbs() {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .expect("a native wgpu adapter is required for the viewport smoke test");
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .expect("wgpu device creation failed");
        let renderer = eframe::egui_wgpu::Renderer::new(
            &device,
            wgpu::TextureFormat::Rgba8Unorm,
            Default::default(),
        );
        let state = RenderState {
            adapter,
            available_adapters: Vec::new(),
            device,
            queue,
            target_format: wgpu::TextureFormat::Rgba8Unorm,
            renderer: Arc::new(egui::mutex::RwLock::new(renderer)),
        };
        let cube = Scene::cube().unwrap();
        let mut viewport = ViewportRenderer::new(state, &cube);
        assert_eq!(viewport.edge_count, 12 * 6);
        let mut camera = Camera::default();
        camera.fit(cube.bounds, 1.0);
        for style in VisualStyle::ALL {
            viewport.render(&camera, &cube, [128, 128], style, true);
        }
        let nurbs = Scene::nurbs_patch().unwrap();
        viewport.set_scene(&nurbs);
        camera.fit(nurbs.bounds, 1.0);
        for style in VisualStyle::ALL {
            viewport.render(&camera, &nurbs, [128, 128], style, false);
        }
        viewport
            .state
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
    }
}

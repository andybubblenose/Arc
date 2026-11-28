use crate::camera::Camera;
use arc_scene::Scene;
use bytemuck::{Pod, Zeroable};
use eframe::{
    egui,
    egui_wgpu::RenderState,
    wgpu::{self, util::DeviceExt},
};
use lyon_tessellation::{
    LineCap, StrokeOptions, StrokeTessellator,
    geometry_builder::{BuffersBuilder, VertexBuffers},
    math::point,
    path::Path,
};
use std::collections::HashSet;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    color: [f32; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuStrokeVertex {
    position: [f32; 2],
    color: [f32; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_projection: [[f32; 4]; 4],
    viewport_size: [f32; 2],
    _padding: [f32; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VisualStyle {
    Wireframe,
    HiddenLine,
    #[default]
    Shading,
    FlatShading,
}
impl VisualStyle {
    pub const ALL: [Self; 4] = [
        Self::Wireframe,
        Self::HiddenLine,
        Self::Shading,
        Self::FlatShading,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Wireframe => "Wireframe",
            Self::HiddenLine => "Hidden Line",
            Self::Shading => "Shading",
            Self::FlatShading => "Flat Shading",
        }
    }
}

pub struct ViewportRenderer {
    state: RenderState,
    shading_pipeline: wgpu::RenderPipeline,
    hidden_line_surface_pipeline: wgpu::RenderPipeline,
    visible_line_pipeline: wgpu::RenderPipeline,
    stroke_pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    smooth_vertices: wgpu::Buffer,
    flat_vertices: wgpu::Buffer,
    vertex_count: u32,
    stroke_vertices: wgpu::Buffer,
    stroke_indices: wgpu::Buffer,
    stroke_index_count: u32,
    grid: wgpu::Buffer,
    grid_count: u32,
    size: [u32; 2],
    color_texture: wgpu::Texture,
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
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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
        let surface_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Viewport surface layout"),
                bind_group_layouts: &[&layout],
                push_constant_ranges: &[],
            });
        let make_pipeline = |label, topology, fragment, depth_write, depth_compare, depth_bias| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label), layout: Some(&surface_pipeline_layout),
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
        let stroke_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Lyon screen-space edge strokes"),
            layout: Some(&surface_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_stroke"),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GpuStrokeVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_stroke"),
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
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let (smooth_vertices, flat_vertices, vertex_count) = Self::mesh_buffers(device, scene);
        let stroke_vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Empty stroke vertices"),
            size: 4,
            usage: wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
        let stroke_indices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Empty stroke indices"),
            size: 4,
            usage: wgpu::BufferUsages::INDEX,
            mapped_at_creation: false,
        });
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
        let (color_texture, color, depth) = Self::targets(device, [1, 1]);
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
            stroke_pipeline,
            uniform,
            bind_group,
            smooth_vertices,
            flat_vertices,
            vertex_count,
            stroke_vertices,
            stroke_indices,
            stroke_index_count: 0,
            grid,
            grid_count,
            size: [1, 1],
            color_texture,
            color,
            depth,
            texture_id,
        }
    }
    fn mesh_buffers(device: &wgpu::Device, scene: &Scene) -> (wgpu::Buffer, wgpu::Buffer, u32) {
        let mut smooth = Vec::with_capacity(scene.triangles.len());
        let mut flat = Vec::with_capacity(scene.triangles.len());
        for (triangle, surface_normals) in scene
            .triangles
            .as_chunks::<3>()
            .0
            .iter()
            .zip(scene.triangle_normals.as_chunks::<3>().0)
        {
            let flat_normal = (triangle[1] - triangle[0])
                .cross(triangle[2] - triangle[0])
                .normalize_or_zero()
                .as_vec3()
                .to_array();
            for index in 0..3 {
                let position = triangle[index].as_vec3().to_array();
                smooth.push(Vertex {
                    position,
                    normal: surface_normals[index].as_vec3().to_array(),
                    color: [1.0; 3],
                });
                flat.push(Vertex {
                    position,
                    normal: flat_normal,
                    color: [1.0; 3],
                });
            }
        }
        let make_buffer = |label, vertices: &[Vertex]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::cast_slice(vertices),
                usage: wgpu::BufferUsages::VERTEX,
            })
        };
        let vertex_count = smooth.len() as u32;
        (
            make_buffer("OCCT smooth surface tessellation", &smooth),
            make_buffer("Flat triangle tessellation", &flat),
            vertex_count,
        )
    }
    pub fn set_scene(&mut self, scene: &Scene) {
        (self.smooth_vertices, self.flat_vertices, self.vertex_count) =
            Self::mesh_buffers(&self.state.device, scene);
    }

    fn rebuild_strokes(
        &mut self,
        camera: &Camera,
        scene: &Scene,
        size: [u32; 2],
        style: VisualStyle,
    ) {
        let lines = match style {
            VisualStyle::Wireframe => scene.edge_lines.clone(),
            VisualStyle::HiddenLine | VisualStyle::Shading | VisualStyle::FlatShading => scene
                .visible_edge_lines(camera.eye, camera.target, camera.up(), !camera.orthographic)
                .unwrap_or_default(),
        };
        let matrix = camera.matrix(size[0] as f64 / size[1] as f64, scene.bounds);
        let mut unique = HashSet::new();
        let mut projected = Vec::new();
        for segment in lines.as_chunks::<2>().0 {
            let to_screen = |world| {
                let ndc = matrix.project_point3(world);
                [
                    ((ndc.x * 0.5 + 0.5) * f64::from(size[0])) as f32,
                    ((0.5 - ndc.y * 0.5) * f64::from(size[1])) as f32,
                ]
            };
            let start = to_screen(segment[0]);
            let end = to_screen(segment[1]);
            if !start.into_iter().chain(end).all(f32::is_finite) {
                continue;
            }
            let quantize = |point: [f32; 2]| {
                (
                    (point[0] * 32.0).round() as i32,
                    (point[1] * 32.0).round() as i32,
                )
            };
            let mut key = [quantize(start), quantize(end)];
            if key[1] < key[0] {
                key.swap(0, 1);
            }
            if key[0] != key[1] && unique.insert(key) {
                projected.push((start, end));
            }
        }
        let mut geometry: VertexBuffers<GpuStrokeVertex, u32> = VertexBuffers::new();
        let mut tessellator = StrokeTessellator::new();
        let options = StrokeOptions::default()
            .with_line_width(2.0)
            .with_line_cap(LineCap::Butt);
        for (start, end) in projected {
            let mut path = Path::builder();
            path.begin(point(start[0], start[1]));
            path.line_to(point(end[0], end[1]));
            path.end(false);
            let path = path.build();
            tessellator
                .tessellate_path(
                    &path,
                    &options,
                    &mut BuffersBuilder::new(
                        &mut geometry,
                        |vertex: lyon_tessellation::StrokeVertex| GpuStrokeVertex {
                            position: [vertex.position().x, vertex.position().y],
                            color: [0.12; 3],
                        },
                    ),
                )
                .expect("a two-point stroke must tessellate");
        }
        self.stroke_index_count = geometry.indices.len() as u32;
        if geometry.vertices.is_empty() {
            return;
        }
        self.stroke_vertices =
            self.state
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Lyon edge stroke vertices"),
                    contents: bytemuck::cast_slice(&geometry.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
        self.stroke_indices =
            self.state
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Lyon edge stroke indices"),
                    contents: bytemuck::cast_slice(&geometry.indices),
                    usage: wgpu::BufferUsages::INDEX,
                });
    }
    fn targets(
        device: &wgpu::Device,
        size: [u32; 2],
    ) -> (wgpu::Texture, wgpu::TextureView, wgpu::TextureView) {
        let make = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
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
        };
        let color_texture = make(
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
        );
        let color = color_texture.create_view(&Default::default());
        let depth = make(
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        (color_texture, color, depth)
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
            (self.color_texture, self.color, self.depth) = Self::targets(&self.state.device, size);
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
            _padding: [0.0; 2],
        };
        self.state
            .queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uniforms));
        self.rebuild_strokes(camera, scene, size, style);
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
                    pass.set_vertex_buffer(0, self.smooth_vertices.slice(..));
                    pass.draw(0..self.vertex_count, 0..1);
                }
                VisualStyle::Shading => {
                    pass.set_pipeline(&self.shading_pipeline);
                    pass.set_vertex_buffer(0, self.smooth_vertices.slice(..));
                    pass.draw(0..self.vertex_count, 0..1);
                }
                VisualStyle::FlatShading => {
                    pass.set_pipeline(&self.shading_pipeline);
                    pass.set_vertex_buffer(0, self.flat_vertices.slice(..));
                    pass.draw(0..self.vertex_count, 0..1);
                }
            }
            if show_grid {
                pass.set_pipeline(&self.visible_line_pipeline);
                pass.set_vertex_buffer(0, self.grid.slice(..));
                pass.draw(0..self.grid_count, 0..1);
            }
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("OCCT HLR and lyon edge overlay"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_pipeline(&self.stroke_pipeline);
            pass.set_vertex_buffer(0, self.stroke_vertices.slice(..));
            pass.set_index_buffer(self.stroke_indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..self.stroke_index_count, 0, 0..1);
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
    use crate::camera::StandardView;
    use std::sync::{Arc, mpsc};

    fn read_pixels(viewport: &ViewportRenderer, size: [u32; 2]) -> Vec<u8> {
        let unpadded_row = size[0] * 4;
        let alignment = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_row = unpadded_row.div_ceil(alignment) * alignment;
        let buffer = viewport
            .state
            .device
            .create_buffer(&wgpu::BufferDescriptor {
                label: Some("Viewport test readback"),
                size: u64::from(padded_row * size[1]),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
        let mut encoder =
            viewport
                .state
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Viewport test readback"),
                });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &viewport.color_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(size[1]),
                },
            },
            wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
        );
        viewport.state.queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        let (sender, receiver) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            sender.send(result).unwrap();
        });
        viewport
            .state
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        receiver.recv().unwrap().unwrap();
        let mapped = slice.get_mapped_range();
        let pixels = mapped
            .chunks(padded_row as usize)
            .flat_map(|row| row[..unpadded_row as usize].iter().copied())
            .collect();
        drop(mapped);
        buffer.unmap();
        pixels
    }

    fn is_edge_pixel(pixels: &[u8], width: usize, x: usize, y: usize) -> bool {
        let offset = (y * width + x) * 4;
        pixels[offset] < 100 && pixels[offset + 1] < 100 && pixels[offset + 2] < 100
    }

    fn edge_pixels(pixels: &[u8], size: [u32; 2]) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        for y in 0..size[1] as usize {
            for x in 0..size[0] as usize {
                if is_edge_pixel(pixels, size[0] as usize, x, y) {
                    result.push((x, y));
                }
            }
        }
        result
    }

    fn interior_edge_count(edge_pixels: &[(usize, usize)]) -> usize {
        let min_x = edge_pixels.iter().map(|p| p.0).min().unwrap();
        let max_x = edge_pixels.iter().map(|p| p.0).max().unwrap();
        let min_y = edge_pixels.iter().map(|p| p.1).min().unwrap();
        let max_y = edge_pixels.iter().map(|p| p.1).max().unwrap();
        edge_pixels
            .iter()
            .filter(|(x, y)| *x > min_x + 4 && *x + 4 < max_x && *y > min_y + 4 && *y + 4 < max_y)
            .count()
    }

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
        let mut camera = Camera::default();
        camera.fit(cube.bounds, 1.0);
        for style in VisualStyle::ALL {
            viewport.render(&camera, &cube, [128, 128], style, true);
            assert!(viewport.stroke_index_count > 0);
        }

        let image_size = [256, 256];
        camera.set_standard_view(StandardView::Front, cube.bounds, 1.0);
        viewport.render(&camera, &cube, image_size, VisualStyle::Shading, false);
        let pixels = read_pixels(&viewport, image_size);
        let edge_coords = edge_pixels(&pixels, image_size);
        assert!(!edge_coords.is_empty());
        let min_x = edge_coords.iter().map(|p| p.0).min().unwrap();
        let max_x = edge_coords.iter().map(|p| p.0).max().unwrap();
        let min_y = edge_coords.iter().map(|p| p.1).min().unwrap();
        let max_y = edge_coords.iter().map(|p| p.1).max().unwrap();
        let interior_back_lines = interior_edge_count(&edge_coords);
        assert_eq!(interior_back_lines, 0, "occluded back edges leaked through");

        let center_x = (min_x + max_x) / 2;
        let center_y = (min_y + max_y) / 2;
        let vertical_weight = |x: usize, y: usize| {
            (y.saturating_sub(3)..=(y + 3).min(image_size[1] as usize - 1))
                .filter(|sample_y| is_edge_pixel(&pixels, image_size[0] as usize, x, *sample_y))
                .count()
        };
        let horizontal_weight = |x: usize, y: usize| {
            (x.saturating_sub(3)..=(x + 3).min(image_size[0] as usize - 1))
                .filter(|sample_x| is_edge_pixel(&pixels, image_size[0] as usize, *sample_x, y))
                .count()
        };
        let weights = [
            vertical_weight(center_x, min_y),
            vertical_weight(center_x, max_y),
            horizontal_weight(min_x, center_y),
            horizontal_weight(max_x, center_y),
        ];
        assert!(weights.iter().all(|weight| *weight > 0), "{weights:?}");
        assert!(
            weights.iter().max().unwrap() - weights.iter().min().unwrap() <= 1,
            "edge weights are not uniform: {weights:?}"
        );

        camera.zoom(200.0, camera.target);
        viewport.render(&camera, &cube, image_size, VisualStyle::Shading, false);
        let close_pixels = read_pixels(&viewport, image_size);
        let close_edges = edge_pixels(&close_pixels, image_size);
        assert!(!close_edges.is_empty());
        assert_eq!(
            interior_edge_count(&close_edges),
            0,
            "occluded back edges leaked through at close range"
        );

        let nurbs = Scene::nurbs_patch().unwrap();
        viewport.set_scene(&nurbs);
        camera.set_standard_view(StandardView::Iso, nurbs.bounds, 1.0);
        for style in VisualStyle::ALL {
            viewport.render(&camera, &nurbs, [128, 128], style, false);
        }
        viewport.render(&camera, &nurbs, image_size, VisualStyle::Shading, false);
        let smooth_pixels = read_pixels(&viewport, image_size);
        viewport.render(&camera, &nurbs, image_size, VisualStyle::FlatShading, false);
        let flat_pixels = read_pixels(&viewport, image_size);
        let differing_pixels = smooth_pixels
            .as_chunks::<4>()
            .0
            .iter()
            .zip(flat_pixels.as_chunks::<4>().0)
            .filter(|(smooth, flat)| {
                smooth[..3]
                    .iter()
                    .zip(&flat[..3])
                    .any(|(a, b)| a.abs_diff(*b) > 2)
            })
            .count();
        assert!(
            differing_pixels > 100,
            "curved NURBS must visibly distinguish smooth and flat shading: {differing_pixels} pixels"
        );
        viewport
            .state
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
    }
}

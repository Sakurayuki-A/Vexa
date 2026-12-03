use std::collections::HashMap;

use vexa_core::{
    Color, DrawCommand, DrawList, ImageTiling, Point, Rect, Size, TextureId, Transform2D,
};

const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
    0 => Float32x2,
    1 => Float32x2,
    2 => Float32x4,
    3 => Float32x2,
    4 => Float32x2,
    5 => Float32,
    6 => Float32,
    7 => Float32x4,
    8 => Float32
];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex
{
    pos: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    local: [f32; 2],
    size: [f32; 2],
    radius: f32,
    border: f32,
    border_color: [f32; 4],
    smoothing: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform
{
    screen: [f32; 2],
    _pad: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct BlurUniform
{
    texel: [f32; 2],
    direction: [f32; 2],
    _pad: [f32; 2],
}

struct Batch
{
    texture: TextureId,
    clip: Rect,
    repeat: bool,
    first: u32,
    count: u32,
}

pub struct RenderTarget
{
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

impl RenderTarget
{
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self
    {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("vexa-render-target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Self {
            texture,
            view,
            width,
            height,
        }
    }
}

pub struct Renderer
{
    pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    blur_layout: wgpu::BindGroupLayout,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    repeat_sampler: wgpu::Sampler,
    white_bind_group: wgpu::BindGroup,
    textures: HashMap<u32, wgpu::BindGroup>,
    repeat_textures: HashMap<u32, wgpu::BindGroup>,
    vertex_buffer: wgpu::Buffer,
    vertex_capacity: u64,
    index_buffer: wgpu::Buffer,
    index_capacity: u64,
}

impl Renderer
{
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self
    {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("vexa-ui-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vexa-ui-uniform"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("vexa-ui-uniform-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vexa-ui-uniform-bind-group"),
            layout: &uniform_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("vexa-ui-texture-layout"),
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

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("vexa-ui-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let repeat_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("vexa-ui-repeat-sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let white_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("vexa-ui-white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &white_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let white_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let white_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vexa-ui-white-bind-group"),
            layout: &texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&white_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("vexa-ui-pipeline-layout"),
            bind_group_layouts: &[&uniform_layout, &texture_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("vexa-ui-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &VERTEX_ATTRIBUTES,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("vexa-blur-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("blur.wgsl").into()),
        });
        let blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("vexa-blur-layout"),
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
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let blur_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("vexa-blur-pipeline-layout"),
            bind_group_layouts: &[&blur_layout],
            push_constant_ranges: &[],
        });
        let blur_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("vexa-blur-pipeline"),
            layout: Some(&blur_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &blur_shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &blur_shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let vertex_capacity = 4096;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vexa-ui-vertices"),
            size: std::mem::size_of::<Vertex>() as u64 * vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let index_capacity = 8192;
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vexa-ui-indices"),
            size: std::mem::size_of::<u32>() as u64 * index_capacity,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            blur_pipeline,
            blur_layout,
            uniform_buffer,
            uniform_bind_group,
            texture_layout,
            sampler,
            repeat_sampler,
            white_bind_group,
            textures: HashMap::new(),
            repeat_textures: HashMap::new(),
            vertex_buffer,
            vertex_capacity,
            index_buffer,
            index_capacity,
        }
    }

    pub fn register_texture(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        id: TextureId,
        width: u32,
        height: u32,
        rgba: &[u8],
    )
    {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("vexa-ui-texture"),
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
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vexa-ui-texture-bind-group"),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let repeat_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vexa-ui-texture-repeat-bind-group"),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.repeat_sampler),
                },
            ],
        });
        self.textures.insert(id.0, bind_group);
        self.repeat_textures.insert(id.0, repeat_bind_group);
    }

    pub fn render_to_target(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: &RenderTarget,
        list: &DrawList,
    )
    {
        let size = Size::new(target.width as f32, target.height as f32);
        self.render_to_target_scaled(device, queue, target, size, 1.0, list);
    }

    pub fn render_to_target_scaled(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: &RenderTarget,
        screen: Size,
        scale: f32,
        list: &DrawList,
    )
    {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("vexa-target-encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("vexa-target-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.render(device, queue, &mut pass, screen, scale, list);
        }
        queue.submit(Some(encoder.finish()));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_layered(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        screen: Size,
        scale: f32,
        base: &DrawList,
        blur_rect: Rect,
        strength: f32,
        corner_radius: f32,
        overlay: &DrawList,
    )
    {
        let pixel_width = screen.width.round().max(1.0) as u32;
        let pixel_height = screen.height.round().max(1.0) as u32;
        let target = RenderTarget::new(device, pixel_width, pixel_height);
        self.render_to_target_scaled(device, queue, &target, screen, scale, base);
        let blurred = self.blur(device, queue, &target, strength);

        let base_texture = TextureId::new(100_000);
        let blurred_texture = TextureId::new(100_001);
        self.register_target_texture(device, &target, base_texture);
        self.register_target_texture(device, &blurred, blurred_texture);

        let uv = Rect::from_xywh(
            (blur_rect.min.x * scale) / screen.width,
            (blur_rect.min.y * scale) / screen.height,
            (blur_rect.width() * scale) / screen.width,
            (blur_rect.height() * scale) / screen.height,
        );
        let logical_screen = Size::new(screen.width / scale, screen.height / scale);
        let mut composed = DrawList::new();
        composed.image(
            Rect::from_xywh(0.0, 0.0, logical_screen.width, logical_screen.height),
            Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
            base_texture,
            Color::WHITE,
            0.0,
        );
        composed.image(blur_rect, uv, blurred_texture, Color::WHITE, corner_radius);
        composed.append(overlay);
        self.render(device, queue, pass, screen, scale, &composed);
    }

    pub fn register_target_texture(
        &mut self,
        device: &wgpu::Device,
        target: &RenderTarget,
        id: TextureId,
    )
    {
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vexa-target-bind-group"),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&target.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let repeat_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vexa-target-repeat-bind-group"),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&target.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.repeat_sampler),
                },
            ],
        });
        self.textures.insert(id.0, bind_group);
        self.repeat_textures.insert(id.0, repeat_bind_group);
    }

    pub fn blur(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &RenderTarget,
        strength: f32,
    ) -> RenderTarget
    {
        let kernel = (strength * 3.0).round().max(3.0) as u32;
        let downsample = if kernel > 9
        {
            if kernel >= 64
            {
                if kernel >= 96
                {
                    4
                }
                else
                {
                    3
                }
            }
            else
            {
                2
            }
        }
        else
        {
            1
        };
        let width = source.width.div_ceil(downsample).max(1);
        let height = source.height.div_ceil(downsample).max(1);
        let low = RenderTarget::new(device, width, height);
        let temporary = RenderTarget::new(device, width, height);
        self.blur_pass(device, queue, source, &low, [1.0, 0.0], 0.0);
        let radius = (kernel as f32 / downsample as f32) * 0.5;
        self.blur_pass(device, queue, &low, &temporary, [1.0, 0.0], radius);
        self.blur_pass(device, queue, &temporary, &low, [0.0, 1.0], radius);
        low
    }

    fn blur_pass(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &RenderTarget,
        destination: &RenderTarget,
        direction: [f32; 2],
        radius: f32,
    )
    {
        let uniform = BlurUniform {
            texel: [
                1.0 / source.width.max(1) as f32,
                1.0 / source.height.max(1) as f32,
            ],
            direction: [direction[0] * radius, direction[1] * radius],
            _pad: [0.0, 0.0],
        };
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vexa-blur-uniform"),
            size: std::mem::size_of::<BlurUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&uniform_buffer, 0, bytemuck::bytes_of(&uniform));
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vexa-blur-bind-group"),
            layout: &self.blur_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&source.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: uniform_buffer.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("vexa-blur-encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("vexa-blur-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &destination.view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.blur_pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit(Some(encoder.finish()));
    }

    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        screen: Size,
        scale: f32,
        list: &DrawList,
    )
    {
        if screen.width <= 0.0 || screen.height <= 0.0 || scale <= 0.0
        {
            return;
        }

        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        let mut batches: Vec<Batch> = Vec::new();
        let mut clip = Rect::from_xywh(0.0, 0.0, screen.width / scale, screen.height / scale);
        let mut clip_stack: Vec<Rect> = Vec::new();
        let mut transform = Transform2D::IDENTITY;
        let mut transform_stack: Vec<Transform2D> = Vec::new();

        for command in list.commands()
        {
            match command
            {
                DrawCommand::PushClip(rect) => {
                    clip_stack.push(clip);
                    clip = clip.intersect(*rect);
                }
                DrawCommand::PopClip => {
                    if let Some(previous) = clip_stack.pop()
                    {
                        clip = previous;
                    }
                }
                DrawCommand::PushTransform(next) => {
                    transform_stack.push(transform);
                    transform = *next;
                }
                DrawCommand::PopTransform => {
                    if let Some(previous) = transform_stack.pop()
                    {
                        transform = previous;
                    }
                }
                DrawCommand::BackgroundBlur { .. } => {}
                DrawCommand::Rect { rect, style } => {
                    push_quad(
                        &mut vertices,
                        &mut indices,
                        *rect,
                        Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
                        style.fill,
                        style.radius,
                        style.border_width,
                        style.border_color,
                        0.0,
                        transform,
                        scale,
                    );
                    push_batch(&mut batches, TextureId::WHITE, clip, false, 6);
                }
                DrawCommand::Gradient {
                    rect,
                    start,
                    end,
                    angle,
                    radius,
                } => {
                    let colors = gradient_corners(*rect, *start, *end, *angle);
                    push_quad_corners(
                        &mut vertices,
                        &mut indices,
                        *rect,
                        Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
                        colors,
                        *radius,
                        0.0,
                        Color::TRANSPARENT,
                        0.0,
                        transform,
                        scale,
                    );
                    push_batch(&mut batches, TextureId::WHITE, clip, false, 6);
                }
                DrawCommand::Image {
                    rect,
                    uv,
                    texture,
                    tint,
                    radius,
                    smoothing,
                    tiling,
                } => {
                    push_quad(
                        &mut vertices,
                        &mut indices,
                        *rect,
                        *uv,
                        *tint,
                        *radius,
                        0.0,
                        Color::TRANSPARENT,
                        *smoothing,
                        transform,
                        scale,
                    );
                    push_batch(
                        &mut batches,
                        *texture,
                        clip,
                        *tiling != ImageTiling::NoTile,
                        6,
                    );
                }
                DrawCommand::Line {
                    from,
                    to,
                    thickness,
                    color,
                } => {
                    push_line(
                        &mut vertices,
                        &mut indices,
                        *from,
                        *to,
                        *thickness,
                        *color,
                        transform,
                        scale,
                    );
                    push_batch(&mut batches, TextureId::WHITE, clip, false, 6);
                }
                DrawCommand::Mesh {
                    vertices: mesh_vertices,
                    indices: mesh_indices,
                } => {
                    let base = vertices.len() as u32;
                    for vertex in mesh_vertices
                    {
                        let position = transform.apply(vertex.position);
                        vertices.push(Vertex {
                            pos: [
                                (position.x * scale).round(),
                                (position.y * scale).round(),
                            ],
                            uv: [vertex.uv.x, vertex.uv.y],
                            color: vertex.color.to_array(),
                            local: [0.0, 0.0],
                            size: [0.0, 0.0],
                            radius: -1.0,
                            border: 0.0,
                            border_color: [0.0; 4],
                            smoothing: 0.0,
                        });
                    }
                    indices.extend(mesh_indices.iter().map(|index| base + *index));
                    push_batch(
                        &mut batches,
                        TextureId::WHITE,
                        clip,
                        false,
                        mesh_indices.len() as u32,
                    );
                }
            }
        }

        let vertex_bytes = bytemuck::cast_slice(&vertices);
        if vertex_bytes.len() as u64 > self.vertex_capacity * std::mem::size_of::<Vertex>() as u64
        {
            self.vertex_capacity = (vertices.len() as u64).next_power_of_two();
            self.vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("vexa-ui-vertices"),
                size: self.vertex_capacity * std::mem::size_of::<Vertex>() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        let index_bytes = bytemuck::cast_slice(&indices);
        if index_bytes.len() as u64 > self.index_capacity * std::mem::size_of::<u32>() as u64
        {
            self.index_capacity = (indices.len() as u64).next_power_of_two();
            self.index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("vexa-ui-indices"),
                size: self.index_capacity * std::mem::size_of::<u32>() as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }

        if !vertices.is_empty()
        {
            queue.write_buffer(&self.vertex_buffer, 0, vertex_bytes);
        }
        if !indices.is_empty()
        {
            queue.write_buffer(&self.index_buffer, 0, index_bytes);
        }

        queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::bytes_of(&Uniform {
                screen: [screen.width, screen.height],
                _pad: [0.0, 0.0],
            }),
        );

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.uniform_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);

        for batch in &batches
        {
            let clipped = batch.clip.intersect(clip);
            let x = (clipped.min.x * scale).floor().max(0.0) as u32;
            let y = (clipped.min.y * scale).floor().max(0.0) as u32;
            let width = (clipped.width() * scale).ceil().max(0.0) as u32;
            let height = (clipped.height() * scale).ceil().max(0.0) as u32;
            let max_width = screen.width as u32;
            let max_height = screen.height as u32;
            let width = width.min(max_width.saturating_sub(x));
            let height = height.min(max_height.saturating_sub(y));
            if width == 0 || height == 0
            {
                continue;
            }
            pass.set_scissor_rect(x, y, width, height);
            let bind_group = if batch.repeat
            {
                self.repeat_textures
                    .get(&batch.texture.0)
                    .unwrap_or(&self.white_bind_group)
            }
            else
            {
                self.textures
                    .get(&batch.texture.0)
                    .unwrap_or(&self.white_bind_group)
            };
            pass.set_bind_group(1, bind_group, &[]);
            pass.draw_indexed(batch.first..batch.first + batch.count, 0, 0..1);
        }
    }
}

fn push_batch(
    batches: &mut Vec<Batch>,
    texture: TextureId,
    clip: Rect,
    repeat: bool,
    count: u32,
)
{
    let extend = match batches.last()
    {
        Some(batch) => batch.texture != texture || batch.clip != clip || batch.repeat != repeat,
        None => true,
    };
    if extend
    {
        batches.push(Batch {
            texture,
            clip,
            repeat,
            first: batches
                .last()
                .map(|batch| batch.first + batch.count)
                .unwrap_or(0),
            count: 0,
        });
    }
    if let Some(batch) = batches.last_mut()
    {
        batch.count += count;
    }
}

#[allow(clippy::too_many_arguments)]
fn push_line(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    from: vexa_core::Point,
    to: vexa_core::Point,
    thickness: f32,
    color: Color,
    transform: Transform2D,
    scale: f32,
)
{
    let a = transform.apply(from);
    let b = transform.apply(to);
    let a = Point::new((a.x * scale).round(), (a.y * scale).round());
    let b = Point::new((b.x * scale).round(), (b.y * scale).round());
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = (dx * dx + dy * dy).sqrt();
    if length <= 0.0
    {
        return;
    }
    let half = thickness * scale * 0.5;
    let nx = -dy / length * half;
    let ny = dx / length * half;
    let base = vertices.len() as u32;
    let color = color.to_array();
    let vertex = |pos: [f32; 2]| Vertex {
        pos,
        uv: [0.5, 0.5],
        color,
        local: [0.0, 0.0],
        size: [0.0, 0.0],
        radius: -1.0,
        border: 0.0,
        border_color: [0.0; 4],
        smoothing: 0.0,
    };
    vertices.push(vertex([a.x + nx, a.y + ny]));
    vertices.push(vertex([b.x + nx, b.y + ny]));
    vertices.push(vertex([b.x - nx, b.y - ny]));
    vertices.push(vertex([a.x - nx, a.y - ny]));
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

#[allow(clippy::too_many_arguments)]
fn push_quad(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    rect: Rect,
    uv: Rect,
    color: Color,
    radius: f32,
    border: f32,
    border_color: Color,
    smoothing: f32,
    transform: Transform2D,
    scale: f32,
)
{
    push_quad_corners(
        vertices,
        indices,
        rect,
        uv,
        [color; 4],
        radius,
        border,
        border_color,
        smoothing,
        transform,
        scale,
    );
}

#[allow(clippy::too_many_arguments)]
fn push_quad_corners(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    rect: Rect,
    uv: Rect,
    colors: [Color; 4],
    radius: f32,
    border: f32,
    border_color: Color,
    smoothing: f32,
    transform: Transform2D,
    scale: f32,
)
{
    let width = (rect.width() * scale).round();
    let height = (rect.height() * scale).round();
    if width <= 0.0 || height <= 0.0
    {
        return;
    }
    let corners = [
        transform.apply(Point::new(rect.min.x, rect.min.y)),
        transform.apply(Point::new(rect.max.x, rect.min.y)),
        transform.apply(Point::new(rect.max.x, rect.max.y)),
        transform.apply(Point::new(rect.min.x, rect.max.y)),
    ];
    let position = |point: Point| [(point.x * scale).round(), (point.y * scale).round()];
    let base = vertices.len() as u32;
    let colors = [
        colors[0].to_array(),
        colors[1].to_array(),
        colors[2].to_array(),
        colors[3].to_array(),
    ];
    let border_color = border_color.to_array();
    let scaled_radius = radius * scale;
    let scaled_border = border * scale;

    vertices.push(Vertex {
        pos: position(corners[0]),
        uv: [uv.min.x, uv.min.y],
        color: colors[0],
        local: [0.0, 0.0],
        size: [width, height],
        radius: scaled_radius,
        border: scaled_border,
        border_color,
        smoothing,
    });
    vertices.push(Vertex {
        pos: position(corners[1]),
        uv: [uv.max.x, uv.min.y],
        color: colors[1],
        local: [width, 0.0],
        size: [width, height],
        radius: scaled_radius,
        border: scaled_border,
        border_color,
        smoothing,
    });
    vertices.push(Vertex {
        pos: position(corners[2]),
        uv: [uv.max.x, uv.max.y],
        color: colors[2],
        local: [width, height],
        size: [width, height],
        radius: scaled_radius,
        border: scaled_border,
        border_color,
        smoothing,
    });
    vertices.push(Vertex {
        pos: position(corners[3]),
        uv: [uv.min.x, uv.max.y],
        color: colors[3],
        local: [0.0, height],
        size: [width, height],
        radius: scaled_radius,
        border: scaled_border,
        border_color,
        smoothing,
    });
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn gradient_corners(rect: Rect, start: Color, end: Color, angle: f32) -> [Color; 4]
{
    let direction = (angle.cos(), angle.sin());
    let extent = rect.width().abs() * direction.0.abs() + rect.height().abs() * direction.1.abs();
    if extent <= f32::EPSILON
    {
        return [start; 4];
    }
    let corners = [
        Point::new(rect.min.x, rect.min.y),
        Point::new(rect.max.x, rect.min.y),
        Point::new(rect.max.x, rect.max.y),
        Point::new(rect.min.x, rect.max.y),
    ];
    let mut colors = [start; 4];
    for (color, point) in colors.iter_mut().zip(corners)
    {
        let projection =
            (point.x - rect.min.x) * direction.0 + (point.y - rect.min.y) * direction.1;
        let t = (projection / extent).clamp(0.0, 1.0);
        *color = start.lerp(end, t);
    }
    colors
}
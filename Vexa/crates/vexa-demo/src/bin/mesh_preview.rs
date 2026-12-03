use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, MeshVertex, PaintCtx, Panel, Point,
    Rect, Row, Size, UiTree, Widget, WidgetId,
};
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::Renderer;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

struct DiscMesh
{
    size: Size,
}

impl Widget for DiscMesh
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(self.size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let center = rect.center();
        let radius = rect.width().min(rect.height()) * 0.42;
        let segments = 32;
        let palette = [
            0x4DA3FF, 0x9B5CFF, 0xFF5A8A, 0xFFB347, 0x37D67A, 0x22D3EE,
        ];
        let mut vertices = Vec::with_capacity(segments + 1);
        vertices.push(MeshVertex {
            position: center,
            color: Color::WHITE,
            uv: Point::new(0.5, 0.5),
        });
        for index in 0..segments
        {
            let angle = index as f32 / segments as f32 * std::f32::consts::TAU;
            vertices.push(MeshVertex {
                position: Point::new(
                    center.x + angle.cos() * radius,
                    center.y + angle.sin() * radius,
                ),
                color: Color::hex_rgb(palette[index % palette.len()]),
                uv: Point::new(0.5, 0.5),
            });
        }
        let mut indices = Vec::new();
        for index in 0..segments
        {
            indices.push(0);
            indices.push(1 + index as u32);
            indices.push(1 + ((index + 1) % segments) as u32);
        }
        ctx.mesh(vertices, indices);
    }
}

struct StarMesh
{
    size: Size,
}

impl Widget for StarMesh
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(self.size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let center = rect.center();
        let outer = rect.width().min(rect.height()) * 0.46;
        let inner = outer * 0.42;
        let points = 10;
        let mut vertices = Vec::with_capacity(points + 1);
        vertices.push(MeshVertex {
            position: center,
            color: Color::hex_rgb(0xFFD166),
            uv: Point::new(0.5, 0.5),
        });
        for index in 0..points
        {
            let angle = index as f32 / points as f32 * std::f32::consts::TAU
                - std::f32::consts::FRAC_PI_2;
            let radius = if index % 2 == 0 { outer } else { inner };
            let color = if index % 2 == 0
            {
                Color::hex_rgb(0xFF5A8A)
            }
            else
            {
                Color::hex_rgb(0xFF8C42)
            };
            vertices.push(MeshVertex {
                position: Point::new(
                    center.x + angle.cos() * radius,
                    center.y + angle.sin() * radius,
                ),
                color,
                uv: Point::new(0.5, 0.5),
            });
        }
        let mut indices = Vec::new();
        for index in 0..points
        {
            indices.push(0);
            indices.push(1 + index as u32);
            indices.push(1 + ((index + 1) % points) as u32);
        }
        ctx.mesh(vertices, indices);
    }
}

fn label(tree: &mut UiTree, parent: WidgetId, text: &str, size: f32, color: Color)
{
    let id = tree.add(
        TextBlock::new(text, size)
            .weight(Weight::SEMIBOLD)
            .color(color),
    );
    tree.add_child(parent, id);
}

fn build_page() -> UiTree
{
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(36.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(20.0).cross(Align::Start));
    tree.add_child(root, column);

    label(
        &mut tree,
        column,
        "CUSTOM VERTS",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "PaintCtx::mesh · arbitrary triangle lists with per-vertex color",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let row = tree.add(Row::new().spacing(48.0).cross(Align::Start));
    tree.add_child(column, row);

    let disc_column = tree.add(Column::new().spacing(8.0).cross(Align::Start));
    tree.add_child(row, disc_column);
    let disc = tree.add(DiscMesh {
        size: Size::new(300.0, 300.0),
    });
    tree.add_child(disc_column, disc);
    label(
        &mut tree,
        disc_column,
        "triangle fan · 32 segments",
        12.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let star_column = tree.add(Column::new().spacing(8.0).cross(Align::Start));
    tree.add_child(row, star_column);
    let star = tree.add(StarMesh {
        size: Size::new(300.0, 300.0),
    });
    tree.add_child(star_column, star);
    label(
        &mut tree,
        star_column,
        "star polygon · 10 points",
        12.0,
        Color::hex_rgb(0xAAB5C8),
    );

    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))?;
    let (device, queue) = pollster::block_on(
        adapter.request_device(&wgpu::DeviceDescriptor::default()),
    )?;

    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(&device, &queue, format);

    let mut tree = build_page();
    tree.layout(Constraints::tight(Size::new(WIDTH as f32, HEIGHT as f32)));
    {
        let text = vexa_text::global()
            .lock()
            .expect("text system poisoned");
        let atlas = text.atlas();
        if atlas.version > 0
        {
            renderer.register_texture(
                &device,
                &queue,
                vexa_core::TextureId::GLYPH_ATLAS,
                atlas.width,
                atlas.height,
                &atlas.pixels,
            );
        }
    }
    let list = tree.paint();

    let size = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("mesh-preview-target"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bytes_per_row = WIDTH * 4;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("mesh-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("mesh-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("mesh-preview-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.04,
                        g: 0.05,
                        b: 0.08,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        let screen = Size::new(WIDTH as f32, HEIGHT as f32);
        renderer.render(&device, &queue, &mut pass, screen, 1.0, &list);
    }
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(HEIGHT),
            },
        },
        size,
    );
    queue.submit(Some(encoder.finish()));

    let slice = buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        sender.send(result).ok();
    });
    let _ = device.poll(wgpu::PollType::Wait);
    receiver.recv()??;
    let pixels = slice.get_mapped_range().to_vec();
    let _ = slice;
    buffer.unmap();

    let output = std::env::var("NV_GLAYER_MESH_OUT")
        .unwrap_or_else(|_| "artifacts/render_mesh.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("mesh preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Mesh preview written to {output}");
    Ok(())
}
use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, Panel, Point, Row, Size, UiTree,
    WidgetId,
};
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::Renderer;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

fn label(tree: &mut UiTree, parent: WidgetId, text: &str, size: f32, color: Color)
{
    let id = tree.add(
        TextBlock::new(text, size)
            .weight(Weight::SEMIBOLD)
            .color(color),
    );
    tree.add_child(parent, id);
}

fn entry(
    tree: &mut UiTree,
    parent: WidgetId,
    block: TextBlock,
    note: &str,
)
{
    let row = tree.add(Row::new().spacing(20.0).cross(Align::Center));
    tree.add_child(parent, row);
    let id = tree.add(block);
    tree.add_child(row, id);
    label(tree, row, note, 14.0, Color::hex_rgb(0x5A4700));
}

fn build_page() -> UiTree
{
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0xE9B949))).padding(EdgeInsets::all(48.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(24.0).cross(Align::Start));
    tree.add_child(root, column);

    label(
        &mut tree,
        column,
        "TEXT OUTLINE / SHADOW",
        20.0,
        Color::hex_rgb(0x2A1F00),
    );
    label(
        &mut tree,
        column,
        "White text on a bright background — only effects keep it readable",
        13.0,
        Color::hex_rgb(0x5A4700),
    );

    entry(
        &mut tree,
        column,
        TextBlock::new("PLAIN TEXT", 44.0)
            .weight(Weight::BOLD)
            .color(Color::WHITE),
        "no effects — edges disappear",
    );
    entry(
        &mut tree,
        column,
        TextBlock::new("OUTLINE TEXT", 44.0)
            .weight(Weight::BOLD)
            .color(Color::WHITE)
            .outline(3.0, Color::rgba_u8(0, 0, 0, 255)),
        "3px black outline",
    );
    entry(
        &mut tree,
        column,
        TextBlock::new("SHADOW TEXT", 44.0)
            .weight(Weight::BOLD)
            .color(Color::WHITE)
            .shadow(Point::new(3.0, 3.0), Color::rgba_u8(0, 0, 0, 180)),
        "offset soft shadow",
    );
    entry(
        &mut tree,
        column,
        TextBlock::new("OUTLINE + SHADOW", 44.0)
            .weight(Weight::BOLD)
            .color(Color::WHITE)
            .outline(3.0, Color::rgba_u8(0, 0, 0, 255))
            .shadow(Point::new(3.0, 3.0), Color::rgba_u8(0, 0, 0, 180)),
        "HUD safe combination",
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
        label: Some("text-effects-target"),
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
        label: Some("text-effects-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("text-effects-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("text-effects-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.9,
                        g: 0.6,
                        b: 0.2,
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

    let output = std::env::var("NV_GLAYER_TEXT_EFFECTS_OUT")
        .unwrap_or_else(|_| "artifacts/text_effects.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("text effects readback has an unexpected size")?;
    image.save(&output)?;
    println!("Text effects preview written to {output}");
    Ok(())
}
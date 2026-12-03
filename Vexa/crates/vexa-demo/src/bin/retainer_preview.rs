use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, DrawList, EdgeInsets, Image, Panel, Point, Rect,
    Size, TextureId, UiTree, WidgetId,
};
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::{RenderTarget, Renderer};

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

fn build_retained_list() -> DrawList
{
    let mut list = DrawList::new();
    let full = Rect::from_xywh(0.0, 0.0, 420.0, 280.0);
    list.gradient(
        full,
        Color::hex_rgb(0x4DA3FF),
        Color::hex_rgb(0x9B5CFF),
        0.55,
        24.0,
    );
    list.rect(
        Rect::from_xywh(28.0, 28.0, 170.0, 76.0),
        BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 54), 16.0),
    );
    list.rect(
        Rect::from_xywh(28.0, 124.0, 250.0, 10.0),
        BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 90), 5.0),
    );
    list.rect(
        Rect::from_xywh(28.0, 146.0, 180.0, 10.0),
        BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 60), 5.0),
    );
    list.rect(
        Rect::from_xywh(300.0, 40.0, 90.0, 90.0),
        BoxStyle::rounded(Color::rgba_u8(255, 209, 102, 220), 45.0),
    );
    for index in 0..5
    {
        let y = 196.0 + index as f32 * 14.0;
        list.line(
            Point::new(28.0, y),
            Point::new(392.0 - index as f32 * 24.0, y),
            2.0,
            Color::rgba_u8(255, 255, 255, 60),
        );
    }
    list
}

fn build_page(target_texture: TextureId) -> UiTree
{
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(36.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(18.0).cross(Align::Start));
    tree.add_child(root, column);

    label(
        &mut tree,
        column,
        "RETAINER / RENDER TARGET",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "Offscreen RenderTarget rendered once, registered as a texture, then composited by the UI",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let view = tree.add(
        Image::new(target_texture)
            .source_size(Size::new(420.0, 280.0))
            .width(420.0)
            .height(280.0),
    );
    tree.add_child(column, view);
    label(
        &mut tree,
        column,
        "Retained content: gradient panel + shapes + lines",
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

    let retained = build_retained_list();
    let target = RenderTarget::new(&device, 420, 280);
    renderer.render_to_target(&device, &queue, &target, &retained);
    let target_texture = TextureId::new(200);
    renderer.register_target_texture(&device, &target, target_texture);

    let mut tree = build_page(target_texture);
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
                TextureId::GLYPH_ATLAS,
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
        label: Some("retainer-preview-target"),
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
        label: Some("retainer-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("retainer-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("retainer-preview-pass"),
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

    let output = std::env::var("NV_GLAYER_RETAINER_OUT")
        .unwrap_or_else(|_| "artifacts/render_retainer.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("retainer preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Retainer preview written to {output}");
    Ok(())
}
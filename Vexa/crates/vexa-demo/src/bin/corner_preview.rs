use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, Image, Panel, Row, Size, UiTree,
    WidgetId,
};
use vexa_image::ImageLibrary;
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

fn build_page(library: &ImageLibrary) -> UiTree
{
    let handle = library.get("image").expect("image texture");
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(40.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(24.0).cross(Align::Center));
    tree.add_child(root, column);

    label(
        &mut tree,
        column,
        "NORMAL vs CONTINUOUS CURVATURE",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "radius 56 · left: smoothing 0.00 (circular arc) · right: smoothing 0.33 (continuous curvature)",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let row = tree.add(Row::new().spacing(48.0).cross(Align::Start));
    tree.add_child(column, row);

    for (caption, smoothing) in [
        ("NORMAL CORNER · r 56 · smoothing 0.00", 0.0),
        ("CONTINUOUS CURVATURE · r 56 · smoothing 0.33", 0.33),
    ]
    {
        let cell = tree.add(Column::new().spacing(10.0).cross(Align::Start));
        tree.add_child(row, cell);
        let view = tree.add(
            Image::new(handle.texture)
                .source_size(handle.size)
                .width(360.0)
                .height(360.0)
                .radius(56.0)
                .corner_smoothing(smoothing),
        );
        tree.add_child(cell, view);
        label(&mut tree, cell, caption, 13.0, Color::hex_rgb(0xAAB5C8));
    }

    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    let mut library = ImageLibrary::new();
    if let Some(path) = std::env::args().nth(1)
    {
        library.load_file("image", path)?;
    }
    else
    {
        let mut rgba = Vec::with_capacity(256 * 256 * 4);
        for _ in 0..256 * 256
        {
            rgba.extend_from_slice(&[255, 79, 159, 255]);
        }
        library.insert_rgba("image", 256, 256, rgba)?;
    }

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
    for pending in library.drain_pending()
    {
        renderer.register_texture(
            &device,
            &queue,
            pending.texture,
            pending.width,
            pending.height,
            &pending.rgba,
        );
    }

    let mut tree = build_page(&library);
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
        label: Some("corner-preview-target"),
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
        label: Some("corner-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("corner-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("corner-preview-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.02,
                        g: 0.03,
                        b: 0.05,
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

    let output = std::env::var("NV_GLAYER_CORNER_OUT")
        .unwrap_or_else(|_| "artifacts/corner_preview.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("corner preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Corner preview written to {output}");
    Ok(())
}
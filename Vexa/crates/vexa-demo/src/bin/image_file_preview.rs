use std::error::Error;

use vexa_core::{
    Anchor, BoxStyle, Canvas, Color, Constraints, DrawList, Image, Point, Rect, Size, UiTree,

};
use vexa_image::ImageLibrary;
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::Renderer;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const FULL_BOX: f32 = 560.0;
const CROP_BOX: f32 = 480.0;

fn build_page(library: &ImageLibrary, title: &str) -> UiTree
{
    let handle = library.get("test").expect("test image");
    let source = handle.size;
    let scale = (FULL_BOX / source.width)
        .min(FULL_BOX / source.height)
        .min(1.0);
    let full = Size::new(source.width * scale, source.height * scale);
    let crop = CROP_BOX.min(source.width).min(source.height);

    let mut tree = UiTree::new();
    let root = tree.add(
        Canvas::new()
            .slot_at(Anchor::TopLeft, Point::new(24.0, 20.0), Size::new(1000.0, 28.0))
            .slot_at(Anchor::Center, Point::new(-270.0, 34.0), full)
            .slot_at(
                Anchor::Center,
                Point::new(280.0, 34.0),
                Size::splat(crop),
            ),
    );
    tree.set_root(root);

    let title_id = tree.add(
        TextBlock::new(title, 14.0)
            .weight(Weight::SEMIBOLD)
            .color(Color::hex_rgb(0xE8EDF7)),
    );
    tree.add_child(root, title_id);

    let full_view = tree.add(
        Image::new(handle.texture)
            .source_size(source)
            .width(full.width)
            .height(full.height),
    );
    tree.add_child(root, full_view);

    let crop_view = tree.add(
        Image::new(handle.texture)
            .source_size(source)
            .uv(Rect::from_xywh(
                0.0,
                0.0,
                crop / source.width,
                crop / source.height,
            ))
            .width(crop)
            .height(crop),
    );
    tree.add_child(root, crop_view);

    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .unwrap_or_else(|| "D:/program/BLayer/test/testimg.jpg".to_string());
    let output = args
        .next()
        .unwrap_or_else(|| "artifacts/image_file_preview.png".to_string());

    let mut library = ImageLibrary::new();
    let handle = library.load_file("test", &path)?;
    let file_name = std::path::Path::new(&path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    let title = format!(
        "{file_name} · {}x{} · left: fit {:.0}% · right: 1:1 crop {:.0}px",
        handle.size.width,
        handle.size.height,
        (handle.size.width.min(FULL_BOX) / handle.size.width * 100.0).min(100.0),
        CROP_BOX.min(handle.size.width).min(handle.size.height),
    );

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

    let mut tree = build_page(&library, &title);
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
    let hud = tree.paint();

    let mut scene = DrawList::new();
    scene.rect(
        Rect::from_xywh(0.0, 0.0, WIDTH as f32, HEIGHT as f32),
        BoxStyle::fill(Color::hex_rgb(0x0B0E14)),
    );

    let size = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("image-file-preview-target"),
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
        label: Some("image-file-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("image-file-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("image-file-preview-pass"),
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
        renderer.render(&device, &queue, &mut pass, screen, 1.0, &scene);
        renderer.render(&device, &queue, &mut pass, screen, 1.0, &hud);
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

    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("image file preview readback has an unexpected size")?;
    image.save(&output)?;
    println!(
        "Image file preview written to {output} ({}x{})",
        handle.size.width, handle.size.height
    );
    Ok(())
}
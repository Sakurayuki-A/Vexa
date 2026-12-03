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
const CELL: f32 = 380.0;

fn label(tree: &mut UiTree, parent: WidgetId, text: &str, size: f32, color: Color)
{
    let id = tree.add(
        TextBlock::new(text, size)
            .weight(Weight::SEMIBOLD)
            .color(color),
    );
    tree.add_child(parent, id);
}

fn build_page(library: &ImageLibrary, names: &[String]) -> UiTree
{
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(24.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(18.0).cross(Align::Start));
    tree.add_child(root, column);

    label(
        &mut tree,
        column,
        &format!("IMAGE GALLERY · {} files", names.len()),
        20.0,
        Color::hex_rgb(0xE8EDF7),
    );

    let row = tree.add(Row::new().spacing(20.0).cross(Align::Start));
    tree.add_child(column, row);

    for name in names
    {
        let Some(handle) = library.get(name)
        else
        {
            continue;
        };
        let scale = (CELL / handle.size.width)
            .min(CELL / handle.size.height)
            .min(1.0);
        let display = Size::new(handle.size.width * scale, handle.size.height * scale);

        let cell = tree.add(Column::new().spacing(8.0).cross(Align::Start));
        tree.add_child(row, cell);
        let view = tree.add(
            Image::new(handle.texture)
                .source_size(handle.size)
                .width(display.width)
                .height(display.height),
        );
        tree.add_child(cell, view);
        label(
            &mut tree,
            cell,
            &format!(
                "{} · {}x{}",
                name, handle.size.width, handle.size.height
            ),
            12.0,
            Color::hex_rgb(0xAAB5C8),
        );
    }

    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths = if args.is_empty()
    {
        vec![
            "D:/program/BLayer/test/testimg.jpg".to_string(),
            "D:/program/BLayer/test/test1.jpg".to_string(),
            "D:/program/BLayer/test/test2.jpg".to_string(),
        ]
    }
    else
    {
        args
    };

    let mut library = ImageLibrary::new();
    let mut names = Vec::new();
    for path in &paths
    {
        let name = std::path::Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone());
        library.load_file(&name, path)?;
        names.push(name);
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

    let mut tree = build_page(&library, &names);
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
        label: Some("image-gallery-target"),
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
        label: Some("image-gallery-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("image-gallery-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("image-gallery-pass"),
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

    let output = std::env::var("NV_GLAYER_GALLERY_OUT")
        .unwrap_or_else(|_| "artifacts/image_gallery.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("image gallery readback has an unexpected size")?;
    image.save(&output)?;
    println!("Image gallery written to {output}");
    Ok(())
}
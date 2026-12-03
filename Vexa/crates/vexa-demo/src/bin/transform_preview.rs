use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, Image, Panel, Row, Size, Transform2D,
    UiTree, WidgetId,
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

fn cell(
    tree: &mut UiTree,
    parent: WidgetId,
    texture: vexa_core::TextureId,
    source: Size,
    transform: Transform2D,
    caption: &str,
)
{
    let column = tree.add(Column::new().spacing(8.0).cross(Align::Start));
    tree.add_child(parent, column);
    let view = tree.add(
        Image::new(texture)
            .source_size(source)
            .width(220.0)
            .height(160.0)
            .radius(12.0)
            .transform(transform),
    );
    tree.add_child(column, view);
    label(tree, column, caption, 12.0, Color::hex_rgb(0xAAB5C8));
}

fn build_page(library: &ImageLibrary) -> UiTree
{
    let checker = library.get("checker").expect("checker texture");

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
        "2D RENDER TRANSFORM",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "Transform2D · translate / scale / rotate / shear · applied around the widget center",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let row = tree.add(Row::new().spacing(36.0).cross(Align::Start));
    tree.add_child(column, row);
    cell(
        &mut tree,
        row,
        checker.texture,
        checker.size,
        Transform2D::translate(24.0, 14.0),
        "translate (24, 14)",
    );
    cell(
        &mut tree,
        row,
        checker.texture,
        checker.size,
        Transform2D::scale(0.72, 0.72),
        "scale 0.72",
    );
    cell(
        &mut tree,
        row,
        checker.texture,
        checker.size,
        Transform2D::rotate(0.35),
        "rotate 20°",
    );
    cell(
        &mut tree,
        row,
        checker.texture,
        checker.size,
        Transform2D::shear(0.25, 0.0),
        "shear 0.25",
    );

    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    let mut library = ImageLibrary::new();
    library.load_file("checker", "assets/textures/checker.png")?;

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
        label: Some("transform-preview-target"),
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
        label: Some("transform-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("transform-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("transform-preview-pass"),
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

    let output = std::env::var("NV_GLAYER_TRANSFORM_OUT")
        .unwrap_or_else(|_| "artifacts/render_transform.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("transform preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Transform preview written to {output}");
    Ok(())
}
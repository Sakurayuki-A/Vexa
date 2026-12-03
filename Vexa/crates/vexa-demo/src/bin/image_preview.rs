use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, Image, Panel, Rect, Row, Size, UiTree,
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

fn cell(tree: &mut UiTree, parent: WidgetId, caption: &str, widget: WidgetId)
{
    let column = tree.add(Column::new().spacing(6.0).cross(Align::Start));
    tree.add_child(parent, column);
    tree.add_child(column, widget);
    label(tree, column, caption, 12.0, Color::hex_rgb(0xAAB5C8));
}

fn build_page(library: &ImageLibrary) -> UiTree
{
    let photo = library.get("photo").expect("photo texture");
    let checker = library.get("checker").expect("checker texture");
    let panel = library.get("panel").expect("panel texture");

    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(28.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(20.0).cross(Align::Start));
    tree.add_child(root, column);

    label(
        &mut tree,
        column,
        "IMAGE LOADING",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "PNG / JPEG decoded from disk, uploaded as dynamic TextureId, painted by Image",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let row = tree.add(Row::new().spacing(18.0).cross(Align::Start));
    tree.add_child(column, row);

    let photo_view = tree.add(
        Image::new(photo.texture)
            .source_size(photo.size)
            .width(380.0)
            .height(214.0),
    );
    cell(&mut tree, row, "JPEG 640x360 (stretched)", photo_view);

    let tinted = tree.add(
        Image::new(photo.texture)
            .source_size(photo.size)
            .width(220.0)
            .height(124.0)
            .tint(Color::rgba_u8(90, 160, 255, 170)),
    );
    cell(&mut tree, row, "tinted", tinted);

    let sub_uv = tree.add(
        Image::new(checker.texture)
            .source_size(checker.size)
            .uv(Rect::from_xywh(0.0, 0.0, 0.5, 0.5))
            .width(124.0)
            .height(124.0),
    );
    cell(&mut tree, row, "UV sub-rect 0..0.5", sub_uv);

    let row2 = tree.add(Row::new().spacing(18.0).cross(Align::Start));
    tree.add_child(column, row2);

    let nine = tree.add(
        Image::new(panel.texture)
            .source_size(panel.size)
            .margin(EdgeInsets::all(24.0))
            .width(360.0)
            .height(120.0),
    );
    cell(&mut tree, row2, "9-slice 360x120", nine);

    let nine_small = tree.add(
        Image::new(panel.texture)
            .source_size(panel.size)
            .margin(EdgeInsets::all(24.0))
            .width(160.0)
            .height(72.0),
    );
    cell(&mut tree, row2, "9-slice 160x72", nine_small);

    let nine_tiny = tree.add(
        Image::new(panel.texture)
            .source_size(panel.size)
            .margin(EdgeInsets::all(24.0))
            .width(72.0)
            .height(40.0),
    );
    cell(&mut tree, row2, "9-slice 72x40 (clamped)", nine_tiny);

    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    let mut library = ImageLibrary::new();
    library.load_file("photo", "assets/textures/photo.jpg")?;
    library.load_file("checker", "assets/textures/checker.png")?;
    library.load_file("panel", "assets/textures/panel.png")?;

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
        label: Some("image-preview-target"),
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
        label: Some("image-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("image-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("image-preview-pass"),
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

    let output = std::env::var("NV_GLAYER_IMAGE_OUT")
        .unwrap_or_else(|_| "artifacts/image_preview.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("image preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Image preview written to {output}");
    Ok(())
}
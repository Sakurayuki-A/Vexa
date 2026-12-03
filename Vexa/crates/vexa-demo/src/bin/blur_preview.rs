use std::error::Error;

use vexa_core::{
    Align, Anchor, BoxStyle, Color, Constraints, DrawList, Point, Rect, Size, UiTree, WidgetId,
};
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::Renderer;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const PANEL: Rect = Rect {
    min: Point { x: 340.0, y: 200.0 },
    max: Point { x: 940.0, y: 560.0 },
};

fn build_base() -> DrawList
{
    let mut list = DrawList::new();
    list.gradient(
        Rect::from_xywh(0.0, 0.0, WIDTH as f32, HEIGHT as f32),
        Color::hex_rgb(0x0E1A2E),
        Color::hex_rgb(0x2A1450),
        0.4,
        0.0,
    );
    list.rect(
        Rect::from_xywh(120.0, 110.0, 300.0, 300.0),
        BoxStyle::rounded(Color::rgba_u8(77, 163, 255, 130), 150.0),
    );
    list.rect(
        Rect::from_xywh(760.0, 120.0, 360.0, 220.0),
        BoxStyle::rounded(Color::rgba_u8(255, 90, 138, 120), 30.0),
    );
    list.rect(
        Rect::from_xywh(180.0, 500.0, 420.0, 150.0),
        BoxStyle::rounded(Color::rgba_u8(55, 214, 122, 110), 26.0),
    );
    list.rect(
        Rect::from_xywh(760.0, 440.0, 260.0, 200.0),
        BoxStyle::rounded(Color::rgba_u8(255, 209, 102, 120), 100.0),
    );
    list.rect(
        Rect::from_xywh(380.0, 240.0, 520.0, 280.0),
        BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 26), 20.0),
    );
    list.rect(
        Rect::from_xywh(410.0, 280.0, 220.0, 56.0),
        BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 58), 12.0),
    );
    list.rect(
        Rect::from_xywh(410.0, 356.0, 460.0, 8.0),
        BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 80), 4.0),
    );
    list.rect(
        Rect::from_xywh(410.0, 378.0, 340.0, 8.0),
        BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 50), 4.0),
    );
    for index in 0..8
    {
        let y = 40.0 + index as f32 * 82.0;
        list.line(
            Point::new(0.0, y),
            Point::new(WIDTH as f32, y + 30.0),
            2.0,
            Color::rgba_u8(255, 255, 255, 26),
        );
    }
    list
}

fn label(tree: &mut UiTree, parent: WidgetId, text: &str, size: f32, color: Color)
{
    let id = tree.add(
        TextBlock::new(text, size)
            .weight(Weight::SEMIBOLD)
            .align(Align::Center)
            .shadow(Point::new(0.0, 2.0), Color::rgba_u8(0, 0, 0, 140))
            .color(color),
    );
    tree.add_child(parent, id);
}

fn build_overlay() -> UiTree
{
    let mut tree = UiTree::new();
    let root = tree.add(
        vexa_core::Canvas::new()
            .slot_at(Anchor::Center, Point::new(0.0, -66.0), Size::new(600.0, 34.0))
            .slot_at(Anchor::Center, Point::new(0.0, -30.0), Size::new(600.0, 24.0)),
    );
    tree.set_root(root);
    label(
        &mut tree,
        root,
        "BACKGROUND BLUR",
        26.0,
        Color::hex_rgb(0xFFFFFF),
    );
    label(
        &mut tree,
        root,
        "post-process blur · base UI to intermediate RT · widget rect only",
        13.0,
        Color::hex_rgb(0xC6D0E2),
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

    let base = build_base();
    let mut overlay = build_overlay();
    overlay.layout(Constraints::tight(Size::new(WIDTH as f32, HEIGHT as f32)));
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
    let overlay_list = overlay.paint();

    let size = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("blur-preview-target"),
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
        label: Some("blur-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("blur-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("blur-preview-pass"),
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
        renderer.render_layered(
            &device,
            &queue,
            &mut pass,
            Size::new(WIDTH as f32, HEIGHT as f32),
            1.0,
            &base,
            PANEL,
            10.0,
            28.0,
            &overlay_list,
        );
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

    let output = std::env::var("NV_GLAYER_BLUR_OUT")
        .unwrap_or_else(|_| "artifacts/render_blur.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("blur preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Blur preview written to {output}");
    Ok(())
}
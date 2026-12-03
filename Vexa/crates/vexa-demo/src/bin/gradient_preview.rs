use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, PaintCtx, Panel, Rect, Row, Size,
    UiTree, Widget, WidgetId,
};
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::Renderer;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

struct GradientSwatch
{
    size: Size,
    start: Color,
    end: Color,
    angle: f32,
    radius: f32,
}

impl Widget for GradientSwatch
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(self.size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.gradient(rect, self.start, self.end, self.angle, self.radius);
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

#[allow(clippy::too_many_arguments)]
fn swatch(
    tree: &mut UiTree,
    parent: WidgetId,
    size: Size,
    start: Color,
    end: Color,
    angle: f32,
    radius: f32,
    caption: &str,
)
{
    let column = tree.add(Column::new().spacing(8.0).cross(Align::Start));
    tree.add_child(parent, column);
    let view = tree.add(GradientSwatch {
        size,
        start,
        end,
        angle,
        radius,
    });
    tree.add_child(column, view);
    label(tree, column, caption, 12.0, Color::hex_rgb(0xAAB5C8));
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
        "GRADIENT FILL",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "PaintCtx::gradient · linear gradient with angle (radians) and corner radius",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let row = tree.add(Row::new().spacing(24.0).cross(Align::Start));
    tree.add_child(column, row);
    swatch(
        &mut tree,
        row,
        Size::new(260.0, 130.0),
        Color::hex_rgb(0x4DA3FF),
        Color::hex_rgb(0x9B5CFF),
        0.0,
        0.0,
        "angle 0° · blue → violet",
    );
    swatch(
        &mut tree,
        row,
        Size::new(260.0, 130.0),
        Color::hex_rgb(0xFF5A8A),
        Color::hex_rgb(0xFFB347),
        std::f32::consts::FRAC_PI_4,
        0.0,
        "angle 45° · pink → orange",
    );
    swatch(
        &mut tree,
        row,
        Size::new(260.0, 130.0),
        Color::hex_rgb(0x37D67A),
        Color::hex_rgb(0x22D3EE),
        std::f32::consts::FRAC_PI_2,
        0.0,
        "angle 90° · green → cyan",
    );

    let row2 = tree.add(Row::new().spacing(24.0).cross(Align::Start));
    tree.add_child(column, row2);
    swatch(
        &mut tree,
        row2,
        Size::new(200.0, 120.0),
        Color::hex_rgb(0xFF6B6B),
        Color::hex_rgb(0xFFD166),
        0.0,
        24.0,
        "r 24 · warm",
    );
    swatch(
        &mut tree,
        row2,
        Size::new(200.0, 120.0),
        Color::hex_rgb(0x6C63FF),
        Color::hex_rgb(0x00C2FF),
        std::f32::consts::FRAC_PI_2,
        24.0,
        "r 24 · cool",
    );
    swatch(
        &mut tree,
        row2,
        Size::new(200.0, 120.0),
        Color::hex_rgb(0x1F2937),
        Color::hex_rgb(0x4DA3FF),
        std::f32::consts::FRAC_PI_4,
        24.0,
        "r 24 · panel",
    );
    swatch(
        &mut tree,
        row2,
        Size::new(200.0, 120.0),
        Color::hex_rgb(0x37D67A),
        Color::hex_rgb(0x1F2937),
        std::f32::consts::PI,
        60.0,
        "r 60 · pill",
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
        label: Some("gradient-preview-target"),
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
        label: Some("gradient-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("gradient-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gradient-preview-pass"),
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

    let output = std::env::var("NV_GLAYER_GRADIENT_OUT")
        .unwrap_or_else(|_| "artifacts/render_gradient.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("gradient preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Gradient preview written to {output}");
    Ok(())
}
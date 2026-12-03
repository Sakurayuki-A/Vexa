use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, Easing, PaintCtx, Panel, Point, Rect,
    Row, Size, Solid, UiTree, Widget,
};
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::Renderer;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

const CURVES: [(Easing, u32); 6] = [
    (Easing::Linear, 0x8A93A6),
    (Easing::QuadOut, 0x4DA3FF),
    (Easing::CubicOut, 0x37D67A),
    (Easing::ExpoOut, 0xFFD166),
    (Easing::BackOut, 0xFF8C42),
    (Easing::ElasticOut, 0xFF5A5F),
];

struct CurvePlot
{
    size: Size,
}

impl Widget for CurvePlot
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(self.size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(
            rect,
            BoxStyle::fill(Color::hex_rgb(0x0E131C))
                .border(1.0, Color::rgba_u8(255, 255, 255, 24)),
        );
        let plot = rect.inset(EdgeInsets::all(42.0));
        for step in 0..=10
        {
            let t = step as f32 / 10.0;
            let x = plot.min.x + plot.width() * t;
            let y = plot.min.y + plot.height() * t;
            let color = Color::rgba_u8(255, 255, 255, if step % 5 == 0 { 42 } else { 18 });
            ctx.line(
                Point::new(x, plot.min.y),
                Point::new(x, plot.max.y),
                1.0,
                color,
            );
            ctx.line(
                Point::new(plot.min.x, y),
                Point::new(plot.max.x, y),
                1.0,
                color,
            );
        }

        for (easing, rgb) in CURVES
        {
            let color = Color::hex_rgb(rgb);
            let mut previous = None;
            for step in 0..=120
            {
                let t = step as f32 / 120.0;
                let value = easing.apply(t);
                let point = Point::new(
                    plot.min.x + plot.width() * t,
                    plot.max.y - plot.height() * ((value + 0.1) / 1.2),
                );
                if let Some(from) = previous
                {
                    ctx.line(from, point, 2.0, color);
                }
                previous = Some(point);
            }
        }
    }
}

fn legend(tree: &mut UiTree, parent: vexa_core::WidgetId, easing: Easing, rgb: u32)
{
    let row = tree.add(Row::new().spacing(10.0).cross(Align::Center));
    tree.add_child(parent, row);
    let swatch = tree.add(Solid::new(Color::hex_rgb(rgb)).size(14.0, 14.0));
    tree.add_child(row, swatch);
    let name = tree.add(
        TextBlock::new(format!("{easing:?}"), 14.0)
            .weight(Weight::SEMIBOLD)
            .color(Color::hex_rgb(0xE8EDF7)),
    );
    tree.add_child(row, name);
}

fn build_page() -> UiTree
{
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(32.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(16.0).cross(Align::Start));
    tree.add_child(root, column);

    let title = tree.add(
        TextBlock::new("EASING CURVES", 22.0)
            .weight(Weight::SEMIBOLD)
            .color(Color::hex_rgb(0xE8EDF7)),
    );
    tree.add_child(column, title);
    let subtitle = tree.add(
        TextBlock::new(
            "Tween + Easing · normalized time 0..1 · vertical range -0.1..1.1 shows overshoot",
            13.0,
        )
        .weight(Weight::SEMIBOLD)
        .color(Color::hex_rgb(0xAAB5C8)),
    );
    tree.add_child(column, subtitle);

    let row = tree.add(Row::new().spacing(30.0).cross(Align::Start));
    tree.add_child(column, row);
    let plot = tree.add(CurvePlot {
        size: Size::new(760.0, 520.0),
    });
    tree.add_child(row, plot);

    let legend_column = tree.add(Column::new().spacing(12.0).cross(Align::Start));
    tree.add_child(row, legend_column);
    for (easing, rgb) in CURVES
    {
        legend(&mut tree, legend_column, easing, rgb);
    }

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
        label: Some("animation-preview-target"),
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
        label: Some("animation-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("animation-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("animation-preview-pass"),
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

    let output = std::env::var("NV_GLAYER_ANIMATION_OUT")
        .unwrap_or_else(|_| "artifacts/easing_curves.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("animation preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Easing curves written to {output}");
    Ok(())
}
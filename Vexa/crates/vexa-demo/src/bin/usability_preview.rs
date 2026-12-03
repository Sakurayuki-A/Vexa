use std::error::Error;

use vexa_core::{
    Align, BoxStyle, Color, Column, Constraints, EdgeInsets, Panel, Point, Row, ScrollView, Size,
    Sized, UiEvent, UiTree, WidgetId,
};
use vexa_text::{PrimitiveTooltipSkin, TextBlock, TextBox, TooltipPopup, Weight};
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

fn build_page() -> (UiTree, WidgetId)
{
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(40.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(22.0).cross(Align::Start));
    tree.add_child(root, column);

    label(
        &mut tree,
        column,
        "USABILITY UPGRADES",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "TextBox selection · scrollbar states · tooltip following the pointer",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let row = tree.add(Row::new().spacing(48.0).cross(Align::Start));
    tree.add_child(column, row);

    let text_column = tree.add(Column::new().spacing(10.0).cross(Align::Start));
    tree.add_child(row, text_column);
    label(
        &mut tree,
        text_column,
        "TEXTBOX · SELECTION + CTRL+C / V",
        13.0,
        Color::hex_rgb(0x8FD3FF),
    );
    let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic())
        .multiline(true)
        .width(440.0)
        .height(150.0)
        .text("The quick brown fox\njumps over the lazy dog\nSecond paragraph here");
    input.select(4, 31);
    let input_id = tree.add(input);
    tree.add_child(text_column, input_id);
    label(
        &mut tree,
        text_column,
        "drag to select · Shift+arrows · Ctrl+A / C / V / X",
        12.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let scroll_skin = vexa_core::PrimitiveScrollViewSkin {
        track: Color::rgba_u8(255, 255, 255, 22),
        thumb: Color::rgba_u8(255, 255, 255, 110),
        thumb_hovered: Color::rgba_u8(255, 255, 255, 180),
        thumb_dragging: Color::rgba_u8(255, 255, 255, 230),
        radius: 3.0,
    };
    let scroll_column = tree.add(Column::new().spacing(10.0).cross(Align::Start));
    tree.add_child(row, scroll_column);
    label(
        &mut tree,
        scroll_column,
        "SCROLLBAR · HOVER STATE",
        13.0,
        Color::hex_rgb(0x8FD3FF),
    );
    let holder = tree.add(Sized::new(280.0, 220.0));
    tree.add_child(scroll_column, holder);
    let scroll = tree.add(ScrollView::new(scroll_skin));
    tree.add_child(holder, scroll);
    let content = tree.add(Column::new().spacing(6.0).cross(Align::Start));
    tree.add_child(scroll, content);
    for index in 0..18
    {
        let row_label = tree.add(
            TextBlock::new(format!("List row {index:02}"), 13.0)
                .weight(Weight::SEMIBOLD)
                .color(Color::hex_rgb(0xC6D0E2)),
        );
        tree.add_child(content, row_label);
    }
    label(
        &mut tree,
        scroll_column,
        "wheel · drag the thumb · hover highlight",
        12.0,
        Color::hex_rgb(0xAAB5C8),
    );

    let tooltip_column = tree.add(Column::new().spacing(10.0).cross(Align::Start));
    tree.add_child(column, tooltip_column);
    label(
        &mut tree,
        tooltip_column,
        "TOOLTIP · FOLLOWS POINTER",
        13.0,
        Color::hex_rgb(0x8FD3FF),
    );
    let tooltip = tree.add(
        TooltipPopup::new(
            PrimitiveTooltipSkin::basic(),
            "Tooltip position follows the cursor",
        )
        .width(260.0),
    );
    tree.add_child(tooltip_column, tooltip);

    (tree, scroll)
}

fn main() -> Result<(), Box<dyn Error>>
{
    let (mut tree, scroll) = build_page();
    tree.layout(Constraints::tight(Size::new(WIDTH as f32, HEIGHT as f32)));
    let scroll_rect = tree.node(scroll).rect;
    tree.dispatch(&UiEvent::MouseMove {
        pos: Point::new(scroll_rect.max.x - 7.0, scroll_rect.min.y + 60.0),
    });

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
        label: Some("usability-preview-target"),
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
        label: Some("usability-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("usability-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("usability-preview-pass"),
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

    let output = std::env::var("NV_GLAYER_USABILITY_OUT")
        .unwrap_or_else(|_| "artifacts/usability_preview.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("usability preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("Usability preview written to {output}");
    Ok(())
}
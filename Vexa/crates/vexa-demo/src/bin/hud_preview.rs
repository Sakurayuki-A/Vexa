use std::error::Error;

use vexa_core::{
    Align, Anchor, BoxStyle, Canvas, Color, Column, Constraints, DrawList, EdgeInsets, PaintCtx,
    Panel, Point, PrimitiveProgressBarSkin, ProgressBar, Rect, Row, Size, Sized, UiTree, Widget,
};
use vexa_text::{TextBlock, Weight};
use vexa_wgpu::Renderer;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

fn text_scale() -> f32
{
    std::env::var("NV_GLAYER_TEXT_SCALE")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(2.0)
}

struct Crosshair
{
    color: Color,
}

impl Widget for Crosshair
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::splat(32.0))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let center = rect.center();
        let gap = 5.0;
        let length = 8.0;
        let thickness = 1.5;
        ctx.line(
            Point::new(center.x - gap - length, center.y),
            Point::new(center.x - gap, center.y),
            thickness,
            self.color,
        );
        ctx.line(
            Point::new(center.x + gap, center.y),
            Point::new(center.x + gap + length, center.y),
            thickness,
            self.color,
        );
        ctx.line(
            Point::new(center.x, center.y - gap - length),
            Point::new(center.x, center.y - gap),
            thickness,
            self.color,
        );
        ctx.line(
            Point::new(center.x, center.y + gap),
            Point::new(center.x, center.y + gap + length),
            thickness,
            self.color,
        );
        ctx.rect(
            Rect::from_xywh(center.x - 1.0, center.y - 1.0, 2.0, 2.0),
            BoxStyle::fill(self.color),
        );
    }
}

fn panel_style(alpha: u8) -> BoxStyle
{
    BoxStyle::fill(Color::rgba_u8(7, 11, 17, alpha))
        .border(1.0, Color::rgba_u8(255, 255, 255, 28))
}

fn label(
    tree: &mut UiTree,
    parent: vexa_core::WidgetId,
    text: &str,
    size: f32,
    color: Color,
)
{
    let id = tree.add(
        TextBlock::new(text, size)
            .scale(text_scale())
            .weight(Weight::SEMIBOLD)
            .color(color),
    );
    tree.add_child(parent, id);
}

fn progress_skin(track: Color, fill: Color) -> PrimitiveProgressBarSkin
{
    PrimitiveProgressBarSkin {
        track,
        fill,
        radius: 0.0,
    }
}

fn build_hud() -> UiTree
{
    let text_color = Color::hex_rgb(0xE8EDF7);
    let muted = Color::hex_rgb(0xAAB5C8);
    let accent = Color::hex_rgb(0x4DA3FF);
    let good = Color::hex_rgb(0x37D67A);
    let danger = Color::hex_rgb(0xFF5A5F);
    let warn = Color::hex_rgb(0xFFD166);

    let mut tree = UiTree::new();
    let root = tree.add(
        Canvas::new()
            .slot(Anchor::TopLeft, Size::new(360.0, 128.0))
            .slot(Anchor::TopCenter, Size::new(460.0, 56.0))
            .slot(Anchor::TopRight, Size::new(200.0, 190.0))
            .slot(Anchor::BottomLeft, Size::new(300.0, 112.0))
            .slot(Anchor::BottomCenter, Size::new(480.0, 96.0))
            .slot(Anchor::BottomRight, Size::new(280.0, 112.0))
            .slot(Anchor::Center, Size::splat(32.0))
            .slot_at(Anchor::Center, Point::new(-120.0, -80.0), Size::new(80.0, 30.0))
            .slot_at(Anchor::Center, Point::new(80.0, 40.0), Size::new(80.0, 30.0))
            .slot_at(Anchor::Center, Point::new(100.0, -20.0), Size::new(80.0, 30.0)),
    );

    let vitals = tree.add(Panel::new(panel_style(205)).padding(EdgeInsets::all(12.0)));
    tree.add_child(root, vitals);
    let vitals_col = tree.add(Column::new().spacing(5.0).cross(Align::Start));
    tree.add_child(vitals, vitals_col);
    label(&mut tree, vitals_col, "PLAYER VITALS", 12.0, muted);
    label(&mut tree, vitals_col, "320 / 400", 22.0, text_color);
    let hp = tree.add(
        ProgressBar::new(progress_skin(
            Color::rgba_u8(255, 255, 255, 30),
            good,
        ))
        .width(320.0)
        .height(10.0)
        .value(0.80),
    );
    tree.add_child(vitals_col, hp);
    let shield = tree.add(
        ProgressBar::new(progress_skin(
            Color::rgba_u8(255, 255, 255, 30),
            accent,
        ))
        .width(320.0)
        .height(6.0)
        .value(0.52),
    );
    tree.add_child(vitals_col, shield);

    let objective = tree.add(Panel::new(panel_style(185)).padding(EdgeInsets::all(10.0)));
    tree.add_child(root, objective);
    let objective_col = tree.add(Column::new().spacing(2.0).cross(Align::Center));
    tree.add_child(objective, objective_col);
    label(&mut tree, objective_col, "OBJECTIVE", 12.0, muted);
    label(&mut tree, objective_col, "Secure the uplink", 17.0, text_color);

    let minimap = tree.add(Panel::new(panel_style(205)).padding(EdgeInsets::all(12.0)));
    tree.add_child(root, minimap);
    let minimap_col = tree.add(Column::new().spacing(6.0).cross(Align::Start));
    tree.add_child(minimap, minimap_col);
    label(&mut tree, minimap_col, "MINIMAP", 12.0, muted);
    let map = tree.add(
        Panel::new(
            BoxStyle::fill(Color::rgba_u8(4, 8, 13, 235))
                .border(1.0, Color::rgba_u8(255, 255, 255, 22)),
        )
        .padding(EdgeInsets::all(8.0)),
    );
    tree.add_child(minimap_col, map);
    let map_col = tree.add(Column::new().spacing(4.0));
    tree.add_child(map, map_col);
    label(&mut tree, map_col, "N", 12.0, accent);
    label(&mut tree, map_col, "Sector 7", 13.0, text_color);
    label(&mut tree, map_col, "3 contacts", 12.0, warn);

    let ammo = tree.add(Panel::new(panel_style(205)).padding(EdgeInsets::all(12.0)));
    tree.add_child(root, ammo);
    let ammo_col = tree.add(Column::new().spacing(4.0).cross(Align::Start));
    tree.add_child(ammo, ammo_col);
    label(&mut tree, ammo_col, "AMMO", 12.0, muted);
    let ammo_row = tree.add(Row::new().spacing(6.0).cross(Align::Center));
    tree.add_child(ammo_col, ammo_row);
    label(&mut tree, ammo_row, "24", 30.0, text_color);
    label(&mut tree, ammo_row, "/ 120", 14.0, muted);
    let reload = tree.add(
        ProgressBar::new(progress_skin(
            Color::rgba_u8(255, 255, 255, 30),
            warn,
        ))
        .width(250.0)
        .height(5.0)
        .value(0.38),
    );
    tree.add_child(ammo_col, reload);

    let abilities = tree.add(Panel::new(panel_style(205)).padding(EdgeInsets::all(12.0)));
    tree.add_child(root, abilities);
    let abilities_col = tree.add(Column::new().spacing(6.0).cross(Align::Start));
    tree.add_child(abilities, abilities_col);
    label(&mut tree, abilities_col, "ABILITIES", 12.0, muted);
    let ability_row = tree.add(Row::new().spacing(8.0).cross(Align::Center));
    tree.add_child(abilities_col, ability_row);
    for (index, key) in ["Q", "E", "R", "1", "2"].iter().enumerate()
    {
        let holder = tree.add(Sized::new(66.0, 66.0));
        tree.add_child(ability_row, holder);
        let chip = tree.add(Panel::new(panel_style(235)).padding(EdgeInsets::all(7.0)));
        tree.add_child(holder, chip);
        let chip_col = tree.add(Column::new().spacing(4.0).cross(Align::Center));
        tree.add_child(chip, chip_col);
        label(&mut tree, chip_col, key, 14.0, text_color);
        let cooldown = tree.add(
            ProgressBar::new(progress_skin(
                Color::rgba_u8(255, 255, 255, 24),
                if index == 3 { good } else { accent },
            ))
            .width(50.0)
            .height(4.0)
            .value(if index == 0 { 0.85 } else { 0.4 + index as f32 * 0.1 }),
        );
        tree.add_child(chip_col, cooldown);
    }

    let squad = tree.add(Panel::new(panel_style(205)).padding(EdgeInsets::all(12.0)));
    tree.add_child(root, squad);
    let squad_col = tree.add(Column::new().spacing(4.0).cross(Align::Start));
    tree.add_child(squad, squad_col);
    label(&mut tree, squad_col, "SQUAD", 12.0, muted);
    label(&mut tree, squad_col, "Alpha", 13.0, good);
    label(&mut tree, squad_col, "Bravo", 13.0, good);
    label(&mut tree, squad_col, "Charlie", 13.0, danger);

    let crosshair = tree.add(Crosshair {
        color: Color::rgba_u8(255, 255, 255, 230),
    });
    tree.add_child(root, crosshair);

    let hit = tree.add(
        TextBlock::new("128", 24.0)
            .scale(text_scale())
            .weight(Weight::BOLD)
            .color(danger),
    );
    tree.add_child(root, hit);
    let crit = tree.add(
        TextBlock::new("64", 18.0)
            .scale(text_scale())
            .weight(Weight::BOLD)
            .color(warn),
    );
    tree.add_child(root, crit);
    let heal = tree.add(
        TextBlock::new("+25", 18.0)
            .scale(text_scale())
            .weight(Weight::BOLD)
            .color(good),
    );
    tree.add_child(root, heal);

    tree.set_root(root);
    tree
}

fn build_scene() -> DrawList
{
    let mut list = DrawList::new();
    let full = Rect::from_xywh(0.0, 0.0, WIDTH as f32, HEIGHT as f32);
    list.rect(full, BoxStyle::fill(Color::hex_rgb(0x070A10)));
    list.rect(
        Rect::from_xywh(0.0, HEIGHT as f32 * 0.55, WIDTH as f32, HEIGHT as f32 * 0.45),
        BoxStyle::fill(Color::hex_rgb(0x0E1822)),
    );
    list.rect(
        Rect::from_xywh(WIDTH as f32 * 0.64, HEIGHT as f32 * 0.10, 220.0, 220.0),
        BoxStyle::rounded(Color::rgba_u8(255, 190, 120, 22), 110.0),
    );
    list.rect(
        Rect::from_xywh(WIDTH as f32 * 0.17, HEIGHT as f32 * 0.44, 110.0, 150.0),
        BoxStyle::fill(Color::hex_rgb(0x0A1018)),
    );
    list.rect(
        Rect::from_xywh(WIDTH as f32 * 0.58, HEIGHT as f32 * 0.40, 150.0, 210.0),
        BoxStyle::fill(Color::hex_rgb(0x0B121A)),
    );
    list.rect(
        Rect::from_xywh(WIDTH as f32 * 0.82, HEIGHT as f32 * 0.46, 90.0, 120.0),
        BoxStyle::fill(Color::hex_rgb(0x0A1018)),
    );
    list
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

    let mut tree = build_hud();
    tree.layout(Constraints::tight(Size::new(WIDTH as f32, HEIGHT as f32)));
    let hud = tree.paint();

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

    let scene = build_scene();
    let size = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("hud-preview-target"),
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
        label: Some("hud-preview-readback"),
        size: (bytes_per_row * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("hud-preview-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("hud-preview-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.01,
                        g: 0.02,
                        b: 0.04,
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

    let output = std::env::var("NV_GLAYER_HUD_OUT")
        .unwrap_or_else(|_| "artifacts/hud_preview.png".to_string());
    if let Some(parent) = std::path::Path::new(&output).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
        .ok_or("hud preview readback has an unexpected size")?;
    image.save(&output)?;
    println!("HUD preview written to {output}");
    Ok(())
}
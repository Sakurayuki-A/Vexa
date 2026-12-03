use std::error::Error;

use vexa_core::{
    Animatable, Animated, BoxStyle, Color, Column, Constraints, EdgeInsets, Easing, PaintCtx,
    Panel, Point, Rect, Size, Timeline, Transform2D, UiTree, Widget,
};
use vexa_text::{TextBlock, Weight};
use vexa_winit::{run, Options};

const COLOR_START: Color = Color::linear(0.074, 0.366, 1.0, 1.0);
const COLOR_END: Color = Color::linear(1.0, 0.102, 0.253, 1.0);

struct AnimationCanvas
{
    color: Animated<Color>,
    offset: Animated<Point>,
    size: Animated<Size>,
    transform: Animated<Transform2D>,
    path: Timeline<Point>,
    spin: Timeline<Transform2D>,
    cycle: Timeline<Color>,
    radius: Animated<f32>,
    progress: Animated<f32>,
    shear: Animated<Transform2D>,
}

impl AnimationCanvas
{
    fn new() -> Self
    {
        let mut color = Animated::new(COLOR_START);
        color.to(COLOR_END, 2.0, Easing::CubicInOut);
        let mut offset = Animated::new(Point::new(0.0, 0.0));
        offset.to(Point::new(150.0, 70.0), 2.0, Easing::QuadInOut);
        let mut size = Animated::new(Size::new(70.0, 70.0));
        size.to(Size::new(200.0, 140.0), 2.0, Easing::BackOut);
        let mut transform = Animated::new(Transform2D::IDENTITY);
        transform.to(Transform2D::rotate(std::f32::consts::FRAC_PI_2), 2.0, Easing::CubicInOut);
        let mut path = Timeline::new(Point::new(0.0, 0.0), 4.0).looping(true);
        path = path
            .keyframe(1.0, Point::new(110.0, 0.0), Easing::QuadInOut)
            .keyframe(2.0, Point::new(110.0, 60.0), Easing::QuadInOut)
            .keyframe(3.0, Point::new(0.0, 60.0), Easing::QuadInOut)
            .keyframe(4.0, Point::new(0.0, 0.0), Easing::QuadInOut);
        let mut spin = Timeline::new(Transform2D::IDENTITY, 4.0).looping(true);
        spin = spin
            .keyframe(
                2.0,
                Transform2D::rotate(std::f32::consts::PI),
                Easing::CubicInOut,
            )
            .keyframe(
                4.0,
                Transform2D::rotate(std::f32::consts::TAU),
                Easing::CubicInOut,
            );
        let mut cycle = Timeline::new(COLOR_START, 4.0).looping(true);
        cycle = cycle
            .keyframe(2.0, COLOR_END, Easing::CubicInOut)
            .keyframe(4.0, COLOR_START, Easing::CubicInOut);
        let mut radius = Animated::new(8.0);
        radius.to(70.0, 2.0, Easing::BackOut);
        let mut progress = Animated::new(0.0);
        progress.to(1.0, 2.0, Easing::CubicInOut);
        let mut shear = Animated::new(Transform2D::IDENTITY);
        shear.to(Transform2D::shear(0.35, 0.0), 2.0, Easing::CubicInOut);
        Self {
            color,
            offset,
            size,
            transform,
            path,
            spin,
            cycle,
            radius,
            progress,
            shear,
        }
    }

    fn restart<T: Animatable>(animation: &mut Animated<T>, start: T, end: T, easing: Easing)
    {
        animation.set(start);
        animation.to(end, 2.0, easing);
    }
}

impl Widget for AnimationCanvas
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(1100.0, 520.0))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let gap = 16.0;
        let cell_width = (rect.width() - gap * 3.0) * 0.25;
        let cell_height = (rect.height() - gap) * 0.5;
        let cell = |column: usize, row: usize| {
            Rect::from_xywh(
                rect.min.x + column as f32 * (cell_width + gap),
                rect.min.y + row as f32 * (cell_height + gap),
                cell_width,
                cell_height,
            )
        };

        let color_cell = cell(0, 0);
        ctx.rect(color_cell, BoxStyle::rounded(self.color.value(), 20.0));

        let offset_cell = cell(1, 0);
        let offset = self.offset.value();
        ctx.rect(
            Rect::from_xywh(
                offset_cell.min.x + 18.0 + offset.x,
                offset_cell.min.y + 18.0 + offset.y,
                56.0,
                56.0,
            ),
            BoxStyle::rounded(Color::hex_rgb(0xFFD166), 12.0),
        );

        let size_cell = cell(2, 0);
        let size = self.size.value();
        ctx.rect(
            Rect::from_xywh(
                size_cell.center().x - size.width * 0.5,
                size_cell.center().y - size.height * 0.5,
                size.width,
                size.height,
            ),
            BoxStyle::rounded(Color::hex_rgb(0x37D67A), 16.0),
        );

        let transform_cell = cell(3, 0);
        ctx.push_transform(Transform2D::around(
            transform_cell.center(),
            self.transform.value(),
        ));
        ctx.rect(
            Rect::from_xywh(
                transform_cell.center().x - 90.0,
                transform_cell.center().y - 56.0,
                180.0,
                112.0,
            ),
            BoxStyle::rounded(Color::hex_rgb(0x9B5CFF), 16.0),
        );
        ctx.line(
            Point::new(transform_cell.center().x - 140.0, transform_cell.center().y),
            Point::new(transform_cell.center().x + 140.0, transform_cell.center().y),
            2.0,
            Color::rgba_u8(255, 255, 255, 120),
        );
        ctx.pop_transform();

        let combined_cell = cell(0, 1);
        let base_x = combined_cell.min.x + 48.0;
        let base_y = combined_cell.min.y + 48.0;
        let path = self.path.value();
        ctx.push_transform(Transform2D::around(
            Point::new(base_x + path.x + 40.0, base_y + path.y + 40.0),
            self.spin.value(),
        ));
        ctx.rect(
            Rect::from_xywh(base_x + path.x, base_y + path.y, 80.0, 80.0),
            BoxStyle::rounded(self.cycle.value(), 16.0),
        );
        ctx.line(
            Point::new(base_x + path.x - 20.0, base_y + path.y + 40.0),
            Point::new(base_x + path.x + 100.0, base_y + path.y + 40.0),
            2.0,
            Color::rgba_u8(255, 255, 255, 140),
        );
        ctx.pop_transform();

        let radius_cell = cell(1, 1);
        ctx.rect(
            Rect::from_xywh(
                radius_cell.center().x - 90.0,
                radius_cell.center().y - 52.0,
                180.0,
                104.0,
            ),
            BoxStyle::rounded(Color::hex_rgb(0xFF8C42), self.radius.value()),
        );

        let progress_cell = cell(2, 1);
        let track = Rect::from_xywh(
            progress_cell.center().x - 100.0,
            progress_cell.center().y - 8.0,
            200.0,
            16.0,
        );
        ctx.rect(
            track,
            BoxStyle::rounded(Color::rgba_u8(255, 255, 255, 35), 8.0),
        );
        let fill_width = track.width() * self.progress.value();
        if fill_width > 1.0
        {
            ctx.rect(
                Rect::from_xywh(track.min.x, track.min.y, fill_width, track.height()),
                BoxStyle::rounded(Color::hex_rgb(0x37D67A), 8.0),
            );
        }

        let shear_cell = cell(3, 1);
        ctx.push_transform(Transform2D::around(shear_cell.center(), self.shear.value()));
        ctx.rect(
            Rect::from_xywh(
                shear_cell.center().x - 90.0,
                shear_cell.center().y - 52.0,
                180.0,
                104.0,
            ),
            BoxStyle::rounded(Color::hex_rgb(0xFF5A8A), 16.0),
        );
        ctx.line(
            Point::new(shear_cell.center().x - 140.0, shear_cell.center().y),
            Point::new(shear_cell.center().x + 140.0, shear_cell.center().y),
            2.0,
            Color::rgba_u8(255, 255, 255, 120),
        );
        ctx.pop_transform();
    }

    fn tick(&mut self, dt: f32) -> bool
    {
        if !self.color.tick(dt)
        {
            Self::restart(&mut self.color, COLOR_START, COLOR_END, Easing::CubicInOut);
        }
        if !self.offset.tick(dt)
        {
            Self::restart(
                &mut self.offset,
                Point::new(0.0, 0.0),
                Point::new(150.0, 70.0),
                Easing::QuadInOut,
            );
        }
        if !self.size.tick(dt)
        {
            Self::restart(
                &mut self.size,
                Size::new(70.0, 70.0),
                Size::new(200.0, 140.0),
                Easing::BackOut,
            );
        }
        if !self.transform.tick(dt)
        {
            Self::restart(
                &mut self.transform,
                Transform2D::IDENTITY,
                Transform2D::rotate(std::f32::consts::FRAC_PI_2),
                Easing::CubicInOut,
            );
        }
        if !self.path.tick(dt)
        {
            self.path.restart();
        }
        if !self.spin.tick(dt)
        {
            self.spin.restart();
        }
        if !self.cycle.tick(dt)
        {
            self.cycle.restart();
        }
        if !self.radius.tick(dt)
        {
            Self::restart(&mut self.radius, 8.0, 70.0, Easing::BackOut);
        }
        if !self.progress.tick(dt)
        {
            Self::restart(&mut self.progress, 0.0, 1.0, Easing::CubicInOut);
        }
        if !self.shear.tick(dt)
        {
            Self::restart(
                &mut self.shear,
                Transform2D::IDENTITY,
                Transform2D::shear(0.35, 0.0),
                Easing::CubicInOut,
            );
        }
        true
    }
}

fn label(tree: &mut UiTree, parent: vexa_core::WidgetId, text: &str, size: f32, color: Color)
{
    let id = tree.add(
        TextBlock::new(text, size)
            .weight(Weight::SEMIBOLD)
            .color(color),
    );
    tree.add_child(parent, id);
}

fn build_tree() -> UiTree
{
    let mut tree = UiTree::new();
    let root = tree.add(
        Panel::new(BoxStyle::fill(Color::hex_rgb(0x0B0E14))).padding(EdgeInsets::all(32.0)),
    );
    tree.set_root(root);
    let column = tree.add(Column::new().spacing(16.0));
    tree.add_child(root, column);
    label(
        &mut tree,
        column,
        "PROPERTY ANIMATION",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "Animated<T> · color / point / size / transform · 2s loop",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );
    let canvas = tree.add(AnimationCanvas::new());
    tree.add_child(column, canvas);
    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    run(
        build_tree(),
        Options {
            title: "Vexa Animation".to_string(),
            size: (1280.0, 720.0),
            background: Color::hex_rgb(0x0B0E14),
            ..Default::default()
        },
    )
}
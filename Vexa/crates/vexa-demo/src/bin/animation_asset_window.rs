use std::cell::{Cell, RefCell};
use std::error::Error;
use std::rc::Rc;

use vexa_core::{
    AnimationAsset, BoxStyle, Color, Column, Constraints, EdgeInsets, Easing, PaintCtx, Panel,
    Point, Rect, Size, Timeline, Transform2D, UiTree, Widget,
};
use vexa_text::{TextBlock, Weight};
use vexa_winit::{run, Options};

struct AssetCanvas
{
    cards: [Rc<RefCell<Timeline<f32>>>; 3],
    spin: Rc<RefCell<Timeline<Transform2D>>>,
    cycle: Rc<RefCell<Timeline<Color>>>,
    asset: AnimationAsset,
    completed: Rc<Cell<u32>>,
}

impl AssetCanvas
{
    fn new() -> Self
    {
        let mut cards = Vec::new();
        for _ in 0..3
        {
            let timeline = Timeline::new(0.0, 2.0)
                .keyframe(0.8, 1.0, Easing::BackOut)
                .keyframe(2.0, 0.0, Easing::QuadInOut);
            cards.push(Rc::new(RefCell::new(timeline)));
        }
        let cards: [Rc<RefCell<Timeline<f32>>>; 3] = cards.try_into().expect("three cards");

        let spin = Rc::new(RefCell::new(
            Timeline::new(Transform2D::IDENTITY, 2.0)
                .keyframe(
                    2.0,
                    Transform2D::rotate(std::f32::consts::PI),
                    Easing::CubicInOut,
                ),
        ));
        let cycle = Rc::new(RefCell::new(
            Timeline::new(Color::hex_rgb(0x4DA3FF), 2.0)
                .keyframe(1.0, Color::hex_rgb(0xFF5A8A), Easing::CubicInOut)
                .keyframe(2.0, Color::hex_rgb(0x37D67A), Easing::CubicInOut),
        ));
        let completed = Rc::new(Cell::new(0));
        let completed_callback = completed.clone();

        let mut asset = AnimationAsset::new();
        for (index, card) in cards.iter().enumerate()
        {
            asset.add(card.clone(), index as f32 * 0.25);
        }
        asset.add(spin.clone(), 0.0).add(cycle.clone(), 0.0);
        let asset = asset.looping(true).on_complete(move || {
            completed_callback.set(completed_callback.get() + 1);
        });

        Self {
            cards,
            spin,
            cycle,
            asset,
            completed,
        }
    }
}

impl Widget for AssetCanvas
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(1100.0, 430.0))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let base_y = rect.min.y + 250.0;
        let palette = [0xFFD166, 0x37D67A, 0xFF5A8A];
        for (index, card) in self.cards.iter().enumerate()
        {
            let progress = card.borrow().value().clamp(0.0, 1.0);
            let color = Color::hex_rgb(palette[index]).scale_alpha(0.25 + progress * 0.75);
            let x = rect.min.x + 60.0 + index as f32 * 170.0;
            let y = base_y - progress * 130.0;
            ctx.rect(
                Rect::from_xywh(x, y, 120.0, 120.0),
                BoxStyle::rounded(color, 18.0),
            );
        }

        let center = Point::new(rect.center().x + 260.0, rect.center().y + 40.0);
        ctx.push_transform(Transform2D::around(center, self.spin.borrow().value()));
        ctx.rect(
            Rect::from_xywh(center.x - 100.0, center.y - 70.0, 200.0, 140.0),
            BoxStyle::rounded(self.cycle.borrow().value(), 22.0),
        );
        ctx.line(
            Point::new(center.x - 150.0, center.y),
            Point::new(center.x + 150.0, center.y),
            2.0,
            Color::rgba_u8(255, 255, 255, 130),
        );
        ctx.pop_transform();

        let indicator = if self.completed.get() % 2 == 0
        {
            Color::hex_rgb(0x37D67A)
        }
        else
        {
            Color::hex_rgb(0xFFD166)
        };
        ctx.rect(
            Rect::from_xywh(rect.max.x - 42.0, rect.min.y + 18.0, 20.0, 20.0),
            BoxStyle::rounded(indicator, 10.0),
        );
    }

    fn tick(&mut self, dt: f32) -> bool
    {
        self.asset.tick(dt);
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
    let column = tree.add(Column::new().spacing(14.0));
    tree.add_child(root, column);
    label(
        &mut tree,
        column,
        "ANIMATION ASSET",
        22.0,
        Color::hex_rgb(0xE8EDF7),
    );
    label(
        &mut tree,
        column,
        "staggered cards · parallel position / rotation / color tracks · completion callback",
        13.0,
        Color::hex_rgb(0xAAB5C8),
    );
    let canvas = tree.add(AssetCanvas::new());
    tree.add_child(column, canvas);
    tree
}

fn main() -> Result<(), Box<dyn Error>>
{
    run(
        build_tree(),
        Options {
            title: "Vexa Animation Asset".to_string(),
            size: (1280.0, 720.0),
            background: Color::hex_rgb(0x0B0E14),
            ..Default::default()
        },
    )
}
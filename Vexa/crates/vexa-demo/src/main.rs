mod theme;

use std::cell::RefCell;
use std::rc::Rc;

use vexa_core::{
    Align, Anchor, Axis, BoxStyle, Button, Canvas, Checkbox, ChevronDirection, Color, Column, Divider,
    EdgeInsets, Grid, InteractionState, PaintCtx, Panel, Point, PrimitiveButtonSkin, PrimitiveProgressBarSkin,
    PrimitiveRadioSkin, PrimitiveScrollViewSkin, PrimitiveSliderSkin, PrimitiveSpinnerSkin,
    PrimitiveSplitterSkin, PrimitiveSwitchSkin, PrimitiveTextBoxSkin, ProgressBar, RadioButton, RadioGroup,
    Rect, Row, ScrollView, Size, Sized, Slider, Spinner, Splitter, ToggleSwitch, UiTree, Wrap,
};
use vexa_icons::{Icon, IconCheckboxSkin, IconLibrary};
use vexa_text::{
    ComboBox, ComboBoxSkin, Dialog, ListView, MenuButton, MenuItem, PrimitiveDialogSkin,
    PrimitiveListViewSkin, PrimitiveSpinBoxSkin, PrimitiveTabBarSkin, PrimitiveToastSkin,
    PrimitiveTreeViewSkin, SpinBox, TabBar, TextBlock, TextBox, ToastKind, ToastQueue, Tooltip,
    TreeItem, TreeView,
};
use vexa_winit::Options;
use theme::Theme;

fn main()
{
    env_logger::init();

    let theme = Theme::light();
    let icon_library = Rc::new(RefCell::new(IconLibrary::new(512)));
    {
        let mut library = icon_library.borrow_mut();
for (name, svg, size) in [
            ("play", include_str!("../../../assets/icons/play.svg"), 48),
            ("check", include_str!("../../../assets/icons/check.svg"), 32),
            ("plus", include_str!("../../../assets/icons/plus.svg"), 48),
            ("settings", include_str!("../../../assets/icons/settings.svg"), 48),
            ("search", include_str!("../../../assets/icons/search.svg"), 48),
            ("x", include_str!("../../../assets/icons/x.svg"), 48),
        ]
        {
            library.load_svg(name, svg, size).expect(name);
        }
    }
    let play_icon = icon_library.borrow().get("play").expect("play icon");
    let plus_icon = icon_library.borrow().get("plus").expect("plus icon");
    let check_icon = icon_library.borrow().get("check").expect("check icon");
    let mut tree = UiTree::new();

    let root = tree.add(Panel::fill(theme.background));
    let scroll = tree.add(ScrollView::new(PrimitiveScrollViewSkin::basic()));
    tree.add_child(root, scroll);

    let page = tree.add(Panel::fill(theme.background).padding(EdgeInsets::all(28.0)));
    tree.add_child(scroll, page);

    let column = tree.add(Column::new().spacing(theme.spacing_lg).cross(Align::Start));
    tree.add_child(page, column);

    let title = tree.add(TextBlock::new("Default Widgets", theme.font_xl).color(theme.text));
    tree.add_child(column, title);

    let subtitle = tree.add(
        TextBlock::new(
            "Neutral minimal · white / 1px border / black accent · visuals supplied by Skin",
            theme.font_sm,
        )
        .color(theme.text_muted),
    );
    tree.add_child(column, subtitle);

    let button_title = tree.add(TextBlock::new("Buttons", theme.font_lg).color(theme.text));
    tree.add_child(column, button_title);

    let toast_queue = ToastQueue::new();
    let actions = tree.add(Row::new().spacing(theme.spacing_md).cross(Align::Center));
    tree.add_child(column, actions);

    let dialog_queue = toast_queue.clone();
    let primary_skin = PrimitiveButtonSkin::new(
        BoxStyle::fill(Color::BLACK),
        BoxStyle::fill(Color::hex_rgb(0x242424)),
        BoxStyle::fill(Color::BLACK),
        BoxStyle::fill(Color::hex_rgb(0x555555)),
    );
    let primary = tree.add(
        Button::new(primary_skin)
            .min_height(theme.control_height)
            .on_action(move |ctx| {
                let confirm_queue = dialog_queue.clone();
                let cancel_queue = dialog_queue.clone();
                ctx.open_modal(
                    Dialog::new(
                        PrimitiveDialogSkin::basic(),
                        "Confirm",
                        "Start the game now?",
                    )
                    .confirm("Start", move || {
                        confirm_queue.push("Action confirmed", ToastKind::Success);
                    })
                    .cancel("Cancel", move || {
                        cancel_queue.push("Action cancelled", ToastKind::Info);
                    }),
                );
            }),
    );
    let primary_content = tree.add(Row::new().spacing(8.0).cross(Align::Center));
    let primary_icon = tree.add(Icon::new(play_icon).size(16.0, 16.0).tint(Color::WHITE));
    let primary_label = tree.add(TextBlock::new("Start", theme.font_md).color(Color::WHITE));
    tree.add_child(primary_content, primary_icon);
    tree.add_child(primary_content, primary_label);
    tree.add_child(primary, primary_content);
    tree.add_child(actions, primary);

    let disabled = tree.add(
        Button::new(PrimitiveButtonSkin::basic())
            .min_height(theme.control_height)
            .disabled(true),
    );
    let disabled_label = tree.add(TextBlock::new("Disabled", theme.font_md).color(theme.text_muted));
    tree.add_child(disabled, disabled_label);
    tree.add_child(actions, disabled);

    let menu = tree.add(
        MenuButton::new(
            PrimitiveButtonSkin::basic(),
            "Actions",
            vec![
                MenuItem::new("New"),
                MenuItem::new("Open").shortcut("Ctrl+O"),
                MenuItem::new("Delete").disabled(true),
                MenuItem::new("Settings")
                    .separator_before(true)
                    .shortcut("Ctrl+,"),
            ],
        )
        .width(150.0)
        .height(theme.control_height)
        .on_select(|index| println!("[vexa] menu = {index}")),
    );
    tree.add_child(actions, menu);

    let notify_queue = toast_queue.clone();
    let notify = tree.add(
        Button::new(PrimitiveButtonSkin::basic())
            .min_height(theme.control_height)
            .on_action(move |_| {
                notify_queue.push("Hello from toast", ToastKind::Info);
            }),
    );
    let notify_content = tree.add(Row::new().spacing(8.0).cross(Align::Center));
    let notify_label = tree.add(TextBlock::new("Notify", theme.font_md).color(theme.text));
    let notify_icon = tree.add(Icon::new(plus_icon).size(16.0, 16.0).tint(theme.text));
    tree.add_child(notify_content, notify_icon);
    tree.add_child(notify_content, notify_label);
    tree.add_child(notify, notify_content);
    tree.add_child(actions, notify);

    let spinner = tree.add(Spinner::new(PrimitiveSpinnerSkin::basic(), 22.0).speed(4.0));
    tree.add_child(actions, spinner);

    let button_state = tree.add(
        TextBlock::new("button: normal / disabled", theme.font_sm).color(theme.text_muted),
    );
    tree.add_child(column, button_state);

    let toast_host = tree.add(toast_queue.host(PrimitiveToastSkin::basic()));
    tree.add_child(column, toast_host);

    let icons_title = tree.add(TextBlock::new("Icons", theme.font_lg).color(theme.text));
    tree.add_child(column, icons_title);

    let icon_row = tree.add(Wrap::new().spacing(theme.spacing_lg, theme.spacing_md));
    tree.add_child(column, icon_row);
    {
        let library = icon_library.borrow();
        for (name, label) in [
            ("play", "Play"),
            ("check", "Apply"),
            ("plus", "Add"),
            ("settings", "Settings"),
            ("search", "Search"),
            ("x", "Close"),
        ]
        {
            let Some(handle) = library.get(name)
            else
            {
                continue;
            };
            let group = tree.add(Row::new().spacing(theme.spacing_sm).cross(Align::Center));
            tree.add_child(icon_row, group);
            let chip = tree.add(
                Panel::new(
                    BoxStyle::fill(Color::hex_rgb(0xF6F6F6))
                        .border(1.0, theme.border),
                )
                .padding(EdgeInsets::all(7.0)),
            );
            let icon = tree.add(Icon::new(handle).size(22.0, 22.0).tint(theme.text));
            tree.add_child(chip, icon);
            tree.add_child(group, chip);
            let text = tree.add(TextBlock::new(label, theme.font_md).color(theme.text));
            tree.add_child(group, text);
        }
    }

    let slider_title = tree.add(TextBlock::new("Slider", theme.font_lg).color(theme.text));
    tree.add_child(column, slider_title);

    let slider = tree.add(
        Slider::new(PrimitiveSliderSkin::basic())
            .width(320.0)
            .value(0.4)
            .on_change(|value| println!("[vexa] slider = {:.0}", value * 100.0)),
    );
    tree.add_child(column, slider);

    let slider_state =
        tree.add(TextBlock::new("slider: 40 / 100", theme.font_sm).color(theme.text_muted));
    tree.add_child(column, slider_state);

    let choice_title = tree.add(TextBlock::new("Selection", theme.font_lg).color(theme.text));
    tree.add_child(column, choice_title);

    let checkbox_skin = IconCheckboxSkin::new(check_icon);
    let option_a = tree.add(Row::new().spacing(theme.spacing_sm).cross(Align::Center));
    tree.add_child(column, option_a);
    let option_a_box = tree.add(Checkbox::new(checkbox_skin.clone()).on_change(|_| {
        println!("[vexa] Option A changed");
    }));
    tree.add_child(option_a, option_a_box);
    let option_a_label = tree.add(TextBlock::new("Option A", theme.font_md).color(theme.text));
    tree.add_child(option_a, option_a_label);

    let option_b = tree.add(Row::new().spacing(theme.spacing_sm).cross(Align::Center));
    tree.add_child(column, option_b);
    let option_b_box = tree.add(
        Checkbox::new(checkbox_skin)
            .checked(true)
            .on_change(|_| println!("[vexa] Option B changed")),
    );
    tree.add_child(option_b, option_b_box);
    let option_b_label = tree.add(TextBlock::new("Option B", theme.font_md).color(theme.text));
    tree.add_child(option_b, option_b_label);

    let radio_group = RadioGroup::new();
    let choice_1 = tree.add(Row::new().spacing(theme.spacing_sm).cross(Align::Center));
    tree.add_child(column, choice_1);
    let choice_1_radio = tree.add(
        RadioButton::new(PrimitiveRadioSkin::basic())
            .group(&radio_group, 0)
            .checked(true)
            .on_change(|_| println!("[vexa] Choice 1 selected")),
    );
    tree.add_child(choice_1, choice_1_radio);
    let choice_1_label = tree.add(TextBlock::new("Choice 1", theme.font_md).color(theme.text));
    tree.add_child(choice_1, choice_1_label);

    let choice_2 = tree.add(Row::new().spacing(theme.spacing_sm).cross(Align::Center));
    tree.add_child(column, choice_2);
    let choice_2_radio = tree.add(
        RadioButton::new(PrimitiveRadioSkin::basic())
            .group(&radio_group, 1)
            .on_change(|_| {
                println!("[vexa] Choice 2 selected");
            }),
    );
    tree.add_child(choice_2, choice_2_radio);
    let choice_2_label = tree.add(TextBlock::new("Choice 2", theme.font_md).color(theme.text));
    tree.add_child(choice_2, choice_2_label);

    let toggle_row = tree.add(Row::new().spacing(theme.spacing_sm).cross(Align::Center));
    tree.add_child(column, toggle_row);
    let toggle = tree.add(
        ToggleSwitch::new(PrimitiveSwitchSkin::basic())
            .on(true)
            .on_change(|on| println!("[vexa] toggle = {on}")),
    );
    tree.add_child(toggle_row, toggle);
    let toggle_label = tree.add(TextBlock::new("Toggle", theme.font_md).color(theme.text));
    tree.add_child(toggle_row, toggle_label);

    let tooltip = tree.add(Tooltip::new("Tooltip from Vexa"));
    let tooltip_label = tree.add(TextBlock::new("Hover for tooltip", theme.font_md).color(theme.text));
    tree.add_child(tooltip, tooltip_label);
    tree.add_child(column, tooltip);

    let choice_state = tree.add(
        TextBlock::new("A: off   B: on   choice: 1   toggle: on", theme.font_sm)
            .color(theme.text_muted),
    );
    tree.add_child(column, choice_state);

    let input_title = tree.add(TextBlock::new("Text Input", theme.font_lg).color(theme.text));
    tree.add_child(column, input_title);

    let single = tree.add(
        TextBox::new(PrimitiveTextBoxSkin::basic())
            .width(320.0)
            .height(theme.control_height)
            .placeholder("Single-line input...")
            .on_submit(|value| println!("[vexa] submit = {value}")),
    );
    tree.add_child(column, single);

    let password = tree.add(
        TextBox::new(PrimitiveTextBoxSkin::basic())
            .width(320.0)
            .height(theme.control_height)
            .placeholder("Password")
            .password(true),
    );
    tree.add_child(column, password);

    let multiline = tree.add(
        TextBox::new(PrimitiveTextBoxSkin::basic())
            .width(320.0)
            .height(88.0)
            .placeholder("Multi-line...")
            .multiline(true),
    );
    tree.add_child(column, multiline);

    let input_state = tree.add(
        TextBlock::new("Type + Enter to commit", theme.font_sm).color(theme.text_muted),
    );
    tree.add_child(column, input_state);

    let numeric_title = tree.add(TextBlock::new("Numeric", theme.font_lg).color(theme.text));
    tree.add_child(column, numeric_title);

    let numeric_row = tree.add(Row::new().spacing(theme.spacing_md).cross(Align::Center));
    tree.add_child(column, numeric_row);

    let spin = tree.add(
        SpinBox::new(PrimitiveSpinBoxSkin::basic())
            .value(0.0)
            .range(0.0, 100.0)
            .step(1.0)
            .width(150.0)
            .height(theme.control_height)
            .on_change(|value| println!("[vexa] spin = {value:.0}")),
    );
    tree.add_child(numeric_row, spin);

    let combo = tree.add(
ComboBox::new(IconComboSkin {
            button: PrimitiveButtonSkin::basic(),
            text: theme.text,
            placeholder: theme.text_muted,
            arrow_tint: theme.text,
        })
        .items(["Apple", "Banana", "Cherry"])
        .placeholder("Pick a fruit...")
        .width(220.0)
        .height(theme.control_height)
        .on_change(|index| println!("[vexa] combo = {index}")),
    );
    tree.add_child(numeric_row, combo);

    let numeric_state = tree.add(
        TextBlock::new("spin: 0   combo: (none)", theme.font_sm).color(theme.text_muted),
    );
    tree.add_child(column, numeric_state);

    let progress_title = tree.add(TextBlock::new("Progress", theme.font_lg).color(theme.text));
    tree.add_child(column, progress_title);

    let progress = tree.add(
        ProgressBar::new(PrimitiveProgressBarSkin::basic())
            .width(320.0)
            .value(0.62),
    );
    tree.add_child(column, progress);

    let progress_state = tree.add(TextBlock::new("62%", theme.font_sm).color(theme.text_muted));
    tree.add_child(column, progress_state);

    let scroll_title = tree.add(TextBlock::new("Scroll View", theme.font_lg).color(theme.text));
    tree.add_child(column, scroll_title);

    let scroll_holder = tree.add(Sized::new(520.0, 180.0));
    tree.add_child(column, scroll_holder);

    let scroll_demo = tree.add(ScrollView::new(PrimitiveScrollViewSkin::basic()));
    tree.add_child(scroll_holder, scroll_demo);

    let scroll_content = tree.add(Column::new().spacing(6.0));
    tree.add_child(scroll_demo, scroll_content);

    for index in 0..10
    {
        let color = if index % 2 == 0
        {
            Color::hex_rgb(0xF2F2F2)
        }
        else
        {
            Color::hex_rgb(0xE6E6E6)
        };
        let row = tree.add(vexa_core::Solid::new(color).size(500.0, 32.0));
        tree.add_child(scroll_content, row);
    }

    let divider = tree.add(Divider::new(theme.border).thickness(1.0));
    tree.add_child(column, divider);

    let layout_title = tree.add(TextBlock::new("Layout", theme.font_lg).color(theme.text));
    tree.add_child(column, layout_title);

    let wrap_holder = tree.add(Sized::width(420.0));
    tree.add_child(column, wrap_holder);
    let wrap = tree.add(Wrap::new().spacing(8.0, 8.0));
    tree.add_child(wrap_holder, wrap);
    for label in ["One", "Two", "Three", "Four", "Five", "Six"]
    {
        let button = tree.add(
            Button::new(PrimitiveButtonSkin::basic()).min_height(theme.control_height),
        );
        let text = tree.add(TextBlock::new(label, theme.font_md).color(theme.text));
        tree.add_child(button, text);
        tree.add_child(wrap, button);
    }

    let grid = tree.add(Grid::new(3).spacing(8.0, 8.0));
    tree.add_child(column, grid);
    for index in 0..6
    {
        let color = if index % 2 == 0
        {
            theme.border
        }
        else
        {
            theme.text_muted
        };
        let cell = tree.add(vexa_core::Solid::new(color).size(80.0, 48.0));
        tree.add_child(grid, cell);
    }

    let list_title = tree.add(TextBlock::new("List", theme.font_lg).color(theme.text));
    tree.add_child(column, list_title);

    let list = tree.add(
        ListView::new(PrimitiveListViewSkin::basic())
            .items([
                "Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta",
            ])
            .selected(Some(0))
            .width(320.0)
            .height(200.0)
            .on_change(|index| println!("[vexa] list = {index}")),
    );
    tree.add_child(column, list);

    let tree_title = tree.add(TextBlock::new("Tree", theme.font_lg).color(theme.text));
    tree.add_child(column, tree_title);

    let tree_view = tree.add(
        TreeView::new(PrimitiveTreeViewSkin::basic())
            .items(vec![TreeItem::new("Root")
                .expanded(true)
                .child(
                    TreeItem::new("Level 1 A")
                        .expanded(true)
                        .child(TreeItem::new("Leaf A1"))
                        .child(TreeItem::new("Leaf A2")),
                )
                .child(
                    TreeItem::new("Level 1 B")
                        .expanded(true)
                        .child(TreeItem::new("Leaf B1")),
                )])
            .width(320.0)
            .height(220.0)
            .on_select(|path| println!("[vexa] tree = {path:?}")),
    );
    tree.add_child(column, tree_view);

    let tabs_title = tree.add(TextBlock::new("Tabs", theme.font_lg).color(theme.text));
    tree.add_child(column, tabs_title);

    let tabs = tree.add(
        TabBar::new(PrimitiveTabBarSkin::basic())
            .items(["Overview", "Graphics", "Audio"])
            .selected(0)
            .width(360.0)
            .height(40.0)
            .on_change(|index| println!("[vexa] tab = {index}")),
    );
    tree.add_child(column, tabs);

    let tabs_state =
        tree.add(TextBlock::new("tab: Overview", theme.font_sm).color(theme.text_muted));
    tree.add_child(column, tabs_state);

    let splitter_title = tree.add(TextBlock::new("Splitter", theme.font_lg).color(theme.text));
    tree.add_child(column, splitter_title);

    let splitter_holder = tree.add(Sized::new(480.0, 180.0));
    tree.add_child(column, splitter_holder);

    let splitter = tree.add(
        Splitter::new(PrimitiveSplitterSkin::basic())
            .axis(Axis::Horizontal)
            .ratio(0.5)
            .min_sizes(60.0, 60.0),
    );
    tree.add_child(splitter_holder, splitter);

    let left = tree.add(Panel::fill(Color::hex_rgb(0xF4F4F4)).padding(EdgeInsets::all(10.0)));
    let left_label = tree.add(TextBlock::new("Left pane", theme.font_md).color(theme.text));
    tree.add_child(left, left_label);
    tree.add_child(splitter, left);

    let right = tree.add(Panel::fill(Color::hex_rgb(0xEAEAEA)).padding(EdgeInsets::all(10.0)));
    let right_label = tree.add(TextBlock::new("Right pane", theme.font_md).color(theme.text));
    tree.add_child(right, right_label);
    tree.add_child(splitter, right);

    let canvas_title =
        tree.add(TextBlock::new("Canvas / Anchor", theme.font_lg).color(theme.text));
    tree.add_child(column, canvas_title);

    let canvas_holder = tree.add(Sized::new(480.0, 240.0));
    tree.add_child(column, canvas_holder);

    let canvas = tree.add(
        Canvas::new()
            .slot(Anchor::TopLeft, Size::new(104.0, 58.0))
            .slot(Anchor::TopRight, Size::new(104.0, 58.0))
            .slot(Anchor::BottomLeft, Size::new(104.0, 58.0))
            .slot(Anchor::BottomRight, Size::new(104.0, 58.0)),
    );
    tree.add_child(canvas_holder, canvas);

    let corner_specs = [
        ("Top Left", Color::hex_rgb(0xF2F2F2)),
        ("Top Right", Color::hex_rgb(0xE8E8E8)),
        ("Bottom Left", Color::hex_rgb(0xDDDDDD)),
        ("Bottom Right", Color::hex_rgb(0xD2D2D2)),
    ];
    for (label, color) in corner_specs
    {
        let panel = tree.add(Panel::fill(color).padding(EdgeInsets::all(8.0)));
        let text = tree.add(TextBlock::new(label, theme.font_sm).color(theme.text));
        tree.add_child(panel, text);
        tree.add_child(canvas, panel);
    }

    let scroll_state = tree.add(
        TextBlock::new("Scroll to see more rows", theme.font_sm).color(theme.text_muted),
    );
    tree.add_child(column, scroll_state);

    tree.set_root(root);

    let options = Options {
        title: "Vexa Default Widgets".to_string(),
        size: (900.0, 900.0),
        background: theme.background,
        icon_library: Some(icon_library.clone()),
        image_library: None,
    };

    vexa_winit::run(tree, options).expect("failed to run Vexa");
}
struct IconComboSkin
{
    button: PrimitiveButtonSkin,
    text: Color,
    placeholder: Color,
    arrow_tint: Color,
}

impl ComboBoxSkin for IconComboSkin
{
    fn paint(&self, rect: Rect, state: InteractionState, _focused: bool, ctx: &mut PaintCtx<'_>)
    {
        vexa_core::ButtonSkin::paint(&self.button, rect, state, ctx);
    }


    fn text_color(&self) -> Color
    {
        self.text
    }

    fn placeholder_color(&self) -> Color
    {
        self.placeholder
    }

    fn paint_arrow(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let center = Point::new((rect.max.x - 16.0).round(), rect.center().y.round());
        ctx.chevron(center, ChevronDirection::Down, 4.0, 2.0, 1.0, self.arrow_tint);
    }
}

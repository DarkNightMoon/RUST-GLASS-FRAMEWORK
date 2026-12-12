use egui::{Context, RawInput, Vec2};
use glisse::{
    optics::{bevel_pull, outside_sdf, rim_light_intensity, rounded_rect_points, RimLight},
    Button, ButtonVariant, Checkbox, Combobox, ComboboxItem, ContextMenu, CornerShape, Dialog, Glass,
    GlassVariant, GlisseTheme, Input, Menu, MenuEntry, MenuItem, Modal, Orientation, Progress,
    RadioGroup, RadioItem, ScrollArea, SearchField, SegmentedControl, SegmentedControlItem, Select,
    SelectItem, Sheet, SheetSnapPoint, Sidebar, SidebarCollapsible, SidebarState, SidebarTrigger,
    Size, Slider, Spinner, Spring, Stepper, Switch, TabBar, TabBarItem, Toolbar, ToolbarEntry,
    ToolbarItem,
};

#[test]
fn spring_converges_underdamped_overdamped_and_critical() {
    // Underdamped (stiffness=250, damping=11.8 -> discriminant < 0)
    let mut s_under = Spring::new(0.0, 250.0, 11.8);
    s_under.set(1.0, false, None);
    for _ in 0..300 {
        s_under.advance(1.0 / 60.0);
    }
    assert!((s_under.value - 1.0).abs() < 1e-3, "underdamped value={}", s_under.value);
    assert!(!s_under.is_moving());

    // Overdamped (stiffness=100, damping=30 -> half^2 - stiffness = 225 - 100 > 0)
    let mut s_over = Spring::new(0.0, 100.0, 30.0);
    s_over.set(1.0, false, Some(2.0));
    for _ in 0..400 {
        s_over.advance(1.0 / 60.0);
    }
    assert!((s_over.value - 1.0).abs() < 1e-3, "overdamped value={}", s_over.value);

    // Critically damped (stiffness=100, damping=20 -> half^2 - stiffness = 0)
    let mut s_crit = Spring::new(0.0, 100.0, 20.0);
    s_crit.set(1.0, false, None);
    for _ in 0..300 {
        s_crit.advance(1.0 / 60.0);
    }
    assert!((s_crit.value - 1.0).abs() < 1e-3, "critical value={}", s_crit.value);

    // Instant set
    s_crit.set(0.25, true, None);
    assert_eq!(s_crit.value, 0.25);
    assert_eq!(s_crit.velocity, 0.0);
    assert!(!s_crit.is_moving());
}

#[test]
fn optics_sdf_and_bevel_math() {
    // Circle corner SDF
    let on_edge = outside_sdf(Vec2::new(10.0, 0.0), 10.0, 2.0);
    assert!(on_edge.abs() < 1e-4, "expected 0 on edge, got {on_edge}");

    let outside = outside_sdf(Vec2::new(10.0, 10.0), 10.0, 2.0);
    assert!((outside - (10.0 * std::f32::consts::SQRT_2 - 10.0)).abs() < 1e-3);

    // Squircle corner SDF (e = 4.0) should be closer to the corner than a circle
    let sq_outside = outside_sdf(Vec2::new(10.0, 10.0), 10.0, 4.0);
    assert!(sq_outside > 0.0 && sq_outside < outside);

    // Bevel refraction pull: max at x=0 (edge), 0 at x=1 (inner)
    assert!((bevel_pull(0.0, 12.0) - 12.0).abs() < 1e-5);
    assert!(bevel_pull(1.0, 12.0).abs() < 1e-5);

    // Rim light: upper-left key (-0.7071, -0.7071) is brighter than neutral side
    let light = RimLight::default();
    let key = rim_light_intensity(Vec2::new(-0.7071, -0.7071), 0.0, light);
    let fill = rim_light_intensity(Vec2::new(0.7071, 0.7071), 0.0, light);
    let side = rim_light_intensity(Vec2::new(1.0, -1.0).normalized(), 0.0, light);
    assert!(key > fill && fill > side);

    let pts = rounded_rect_points(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(100.0, 40.0)), 12.0, 3.5, 4);
    assert!(pts.len() >= 16);
}

#[test]
fn theme_and_sizes() {
    assert_eq!(Size::Sm.height(), 28.0);
    assert_eq!(Size::Md.height(), 32.0);
    assert_eq!(Size::Lg.height(), 40.0);

    let ctx = Context::default();
    GlisseTheme::set_on_ctx(&ctx, GlisseTheme::DARK);
    assert!(GlisseTheme::from_ctx(&ctx).dark);
    GlisseTheme::set_on_ctx(&ctx, GlisseTheme::LIGHT);
    assert!(!GlisseTheme::from_ctx(&ctx).dark);
}

#[test]
fn headless_render_all_components() {
    let ctx = Context::default();
    let mut checked = true;
    let mut switch_on = true;
    let mut slider_val = 0.5_f32;
    let mut stepper_val = 2.0_f64;
    let mut input_text = String::from("hello");
    let mut search_text = String::new();
    let mut radio_sel = Some("a".to_string());
    let mut select_val = "opt1".to_string();
    let mut seg_sel = Some("one".to_string());
    let mut tab_sel = Some("home".to_string());
    let mut combo_sel = Some("rs".to_string());
    let mut dialog_open = true;
    let mut modal_open = true;
    let mut sheet_open = true;
    let mut sidebar_state = SidebarState::new(true).collapsible(SidebarCollapsible::Icon);

    let radio_items = [RadioItem::new("a", "Alpha"), RadioItem::new("b", "Beta")];
    let select_items = [SelectItem::new("opt1", "Option 1"), SelectItem::new("opt2", "Option 2")];
    let seg_items = [SegmentedControlItem::new("one", "One"), SegmentedControlItem::new("two", "Two")];
    let tab_items = [TabBarItem::new("home", "Home").icon("🏠"), TabBarItem::new("scan", "Scan").icon("📡")];
    let combo_items = [ComboboxItem::new("rs", "Rust"), ComboboxItem::new("ts", "TypeScript")];
    let menu_items = [
        MenuEntry::Label("Actions"),
        MenuEntry::Item(MenuItem::new("Refresh").shortcut("⌘R")),
        MenuEntry::Separator,
        MenuEntry::Item(MenuItem::new("Delete").destructive(true)),
    ];

    for dark in [false, true] {
        GlisseTheme::set_on_ctx(&ctx, if dark { GlisseTheme::DARK } else { GlisseTheme::LIGHT });
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            Glass::new()
                .variant(GlassVariant::Regular)
                .interactive(true)
                .corner_shape(CornerShape::Squircle(4.0))
                .show(ui, |ui| {
                    let b = Button::new("Connect").variant(ButtonVariant::Filled).show(ui);
                    ContextMenu::show(&b, &menu_items);
                    Button::new("Loading").loading(true).size(Size::Sm).show(ui);
                    Checkbox::new(&mut checked).label("Enable").show(ui);
                    RadioGroup::new(&radio_items, &mut radio_sel)
                        .orientation(Orientation::Horizontal)
                        .show(ui);
                    Switch::new(&mut switch_on).show(ui);
                    Slider::new(&mut slider_val, 0.0, 1.0).step(0.1).show(ui);
                    Progress::determinate(0.6, 1.0).show(ui);
                    Progress::indeterminate().show(ui);
                    Spinner::new().size(Size::Md).show(ui);
                    Stepper::new(&mut stepper_val).min(0.0).max(10.0).show(ui);
                    Input::new(&mut input_text).placeholder("SSID").clearable(true).show(ui);
                    SearchField::new(&mut search_text).show(ui);
                    Select::new(&select_items, &mut select_val).show(ui);
                    SegmentedControl::new(&seg_items, &mut seg_sel).show(ui);
                    TabBar::new(&tab_items, &mut tab_sel).show(ui);
                    Combobox::new(&combo_items, &mut combo_sel).show(ui);
                    Menu::new(&menu_items).show(ui);

                    Toolbar::new(vec![
                        ToolbarEntry::Title {
                            title: "WifiAnalyser",
                            subtitle: Some("Scanning"),
                        },
                        ToolbarEntry::Spacer,
                        ToolbarEntry::Group(vec![ToolbarItem::new("Scan").pressed(true)]),
                    ])
                    .show(ui);

                    ScrollArea::new().bar(24.0).foot(20.0).max_height(100.0).show(ui, |ui| {
                        ui.label("Scrollable content");
                    });

                    SidebarTrigger::show(ui, &mut sidebar_state);
                    Sidebar::show(ui, &mut sidebar_state, |ui, icon_mode| {
                        Sidebar::group_label(ui, "Networks", icon_mode);
                        Sidebar::menu_button(ui, "Wi-Fi", Some("📶"), Some("5"), true, icon_mode);
                        Sidebar::separator(ui);
                    });
                });

            Dialog::new(&mut dialog_open)
                .title("Confirm")
                .description("Proceed?")
                .show(ui.ctx(), "dlg", |ui| {
                    Button::new("OK").show(ui);
                });

            Modal::new(&mut modal_open)
                .title("Settings")
                .action_label("Done")
                .show(ui.ctx(), "mdl", |ui| {
                    ui.label("Modal body");
                });

            Sheet::new(&mut sheet_open)
                .snap_points(vec![SheetSnapPoint::Fraction(0.4), SheetSnapPoint::Pixels(420.0)])
                .show(ui.ctx(), "sht", |ui| {
                    ui.label("Sheet body");
                });
        });
        assert!(!out.shapes.is_empty());
        out.textures_delta.clear();
    }
}

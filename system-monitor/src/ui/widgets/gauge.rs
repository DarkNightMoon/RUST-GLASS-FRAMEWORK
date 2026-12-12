use egui::{Color32, FontId, Pos2, Shape, Stroke, Ui};
use glisse::GlisseTheme;

/// A circular Liquid Glass gauge showing a `0.0..=1.0` value with a centered label.
pub struct Gauge;

impl Gauge {
    pub fn show(ui: &mut Ui, theme: &GlisseTheme, rect: egui::Rect, value: f32, text: &str) {
        let value = value.clamp(0.0, 1.0);
        let center = rect.center();
        let radius = rect.width().min(rect.height()) * 0.42;
        let thickness = radius * 0.10;
        let p = ui.painter();

        // Background track (subtle).
        p.add(Shape::circle_stroke(
            center,
            radius,
            Stroke::new(thickness, theme.rail),
        ));

        // Value arc: from -90° sweeping clockwise by `value * 360°`.
        let start_deg = -90.0f32;
        let sweep_deg = 360.0 * value;
        let segments = 64;
        let mut points = Vec::with_capacity(segments + 1);
        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let angle = (start_deg + sweep_deg * t).to_radians();
            points.push(Pos2::new(
                center.x + angle.cos() * radius,
                center.y + angle.sin() * radius,
            ));
        }
        p.add(Shape::line(points, Stroke::new(thickness, theme.fill)));

        // Center value text.
        let font_size = (radius * 0.55).clamp(12.0, 40.0);
        let galley = p.layout_no_wrap(text.to_owned(), FontId::proportional(font_size), theme.foreground);
        p.galley(center - galley.size() * 0.5, galley, Color32::WHITE);
    }
}

use egui::{Color32, Pos2, Shape, Stroke, Ui};

/// A minimal sparkline drawn as a polyline across `rect`.
pub fn show(ui: &mut Ui, rect: egui::Rect, values: &[f32], color: Color32) {
    if values.len() < 2 || rect.is_positive() == false {
        return;
    }
    let p = ui.painter();

    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for &v in values {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    let range = (max - min).max(0.001);

    let step = rect.width() / (values.len() - 1) as f32;
    let mut points = Vec::with_capacity(values.len());
    for (i, &v) in values.iter().enumerate() {
        let t = (v - min) / range;
        let y = rect.bottom() - t * rect.height();
        points.push(Pos2::new(rect.left() + i as f32 * step, y));
    }

    // Subtle fill under the line down to the baseline.
    let mut fill_points = points.clone();
    fill_points.push(Pos2::new(rect.right(), rect.bottom()));
    fill_points.push(Pos2::new(rect.left(), rect.bottom()));
    p.add(Shape::convex_polygon(
        fill_points,
        with_alpha_mul(color, 0.18),
        Stroke::new(0.0, Color32::TRANSPARENT),
    ));

    p.add(Shape::line(points, Stroke::new(1.6, color)));
}

fn with_alpha_mul(c: Color32, mul: f32) -> Color32 {
    c.linear_multiply(mul.clamp(0.0, 1.0))
}

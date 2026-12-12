use egui::{Response, Ui};

use crate::{
    menu::{render_menu_rows, MenuEntry},
    optics::{paint_glass, GlassStyle},
    theme::GlisseTheme,
};

/// Liquid Glass right-click / secondary-click context menu matching `glisse/src/context-menu.tsx`.
pub struct ContextMenu;

impl ContextMenu {
    /// Attach a Liquid Glass context menu to `response`. Returns `Some(index)` if an entry was clicked.
    pub fn show<'a>(response: &Response, items: &[MenuEntry<'a>]) -> Option<usize> {
        let mut selected = None;
        response.context_menu(|ui: &mut Ui| {
            let theme = GlisseTheme::from_ctx(ui.ctx());
            let rect = ui.max_rect();
            paint_glass(ui.painter(), rect.expand(4.0), 14.0, &theme, GlassStyle::default());
            if let Some(idx) = render_menu_rows(ui, items, &theme) {
                selected = Some(idx);
                ui.close();
            }
        });
        selected
    }
}

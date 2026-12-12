use egui::{Response, Ui};

use crate::{input::Input, theme::Size};

/// An `Input` for searching: a magnifier icon, a `"Search"` placeholder, and a clear button,
/// matching `glisse/src/search-field.tsx`.
pub struct SearchField<'a> {
    pub value: &'a mut String,
    pub placeholder: &'a str,
    pub size: Size,
    pub disabled: bool,
    pub width: f32,
}

impl<'a> SearchField<'a> {
    pub fn new(value: &'a mut String) -> Self {
        Self {
            value,
            placeholder: "Search",
            size: Size::Md,
            disabled: false,
            width: 220.0,
        }
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        Input::new(self.value)
            .icon("🔍")
            .placeholder(self.placeholder)
            .clearable(true)
            .size(self.size)
            .disabled(self.disabled)
            .width(self.width)
            .show(ui)
    }
}

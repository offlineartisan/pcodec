//! Minimal GEDK UI view for the `pcodec_gedk` crate.

use gedk::prelude::*;

/// Headless-compatible status view for Pcodec (`pco` v1.1.0) inspection.
#[derive(Debug, Clone)]
pub struct PcodecView {
    pub title: &'static str,
    pub last_dtype: &'static str,
    pub last_mode: &'static str,
    pub last_elements: usize,
    pub last_ratio: f64,
}

impl Default for PcodecView {
    fn default() -> Self {
        Self {
            title: "Pcodec (pco v1.1.0)",
            last_dtype: "f32",
            last_mode: "Auto",
            last_elements: 0,
            last_ratio: 1.0,
        }
    }
}

impl Render for PcodecView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x16181d))
            .text_color(white())
            .child(self.title)
            .child(format!(
                "{} / {} ({} elems, {:.2}x)",
                self.last_dtype, self.last_mode, self.last_elements, self.last_ratio
            ))
    }
}

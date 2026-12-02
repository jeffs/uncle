//! Draws Collatz paths on a canvas.

// Not all u64 can be exactly represented as f64, nor do all f64 values
// necessarily correspond to distinct physical pixels. We even let CSS stretch
// the canvas, which can cause blurriness anyway.
//
// If we needed crisp updates, especially if we were invalidating only parts of
// the canvas (rather than redrawing the entire path on every render), we would
// scale our u64 Collatz values to u32, and only thence render as f64.
#![expect(clippy::cast_precision_loss, reason = "floating point pixel space")]

use leptos::{wasm_bindgen::JsCast, web_sys};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// Maps path coordinates onto canvas pixels.
struct Scale {
    /// Pixels per step.
    x: f64,
    /// Pixels per unit of value.
    y: f64,
    /// The smallest value on the path, drawn at the bottom of the canvas.
    min: u64,
    /// Canvas height in pixels.
    height: f64,
}

impl Scale {
    /// Fits `path` to a canvas of the given dimensions.
    fn new(path: &[u64], width: f64, height: f64) -> Self {
        let min = path.iter().copied().min().unwrap_or_default();
        let max = path.iter().copied().max().unwrap_or_default();
        let steps = path.len().saturating_sub(1).max(1);
        let range = (max - min).max(1);
        Self {
            x: width / steps as f64,
            y: height / range as f64,
            min,
            height,
        }
    }

    /// Returns the canvas coordinates of the value at `step`.
    fn point(&self, step: usize, value: u64) -> (f64, f64) {
        let x = step as f64 * self.x;
        let y = ((value - self.min) as f64).mul_add(-self.y, self.height);
        (x, y)
    }
}

fn context_2d(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    canvas.get_context("2d").ok()??.dyn_into().ok()
}

/// Clears `canvas`, then draws `path` stretched to fill it.
pub fn draw(canvas: &HtmlCanvasElement, path: &[u64]) {
    let Some(ctx) = context_2d(canvas) else {
        log::warn!("plot: canvas has no 2D context");
        return;
    };
    // Fun fact: Modern DOM APIs return f64 directly, but `web-sys` is generated
    // from an ancient Mozilla API pre-dating subpixel rendering.
    let width = f64::from(canvas.width());
    let height = f64::from(canvas.height());
    ctx.clear_rect(0.0, 0.0, width, height);
    let scale = Scale::new(path, width, height);
    ctx.begin_path();
    for (step, &value) in path.iter().enumerate() {
        let (x, y) = scale.point(step, value);
        if step == 0 {
            ctx.move_to(x, y);
        } else {
            ctx.line_to(x, y);
        }
    }
    ctx.set_stroke_style_str("steelblue");
    ctx.stroke();
}

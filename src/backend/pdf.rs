use std::path::Path;

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};

const WIDTH: f32 = 640.0;

pub fn shot(path: &str, out: &Path) -> Option<()> {
    std::panic::catch_unwind(|| render_first(path, out)).ok().flatten()
}

fn render_first(path: &str, out: &Path) -> Option<()> {
    let pdf = Pdf::new(std::fs::read(path).ok()?).ok()?;
    let page = pdf.pages().iter().next()?;
    let scale = WIDTH / page.render_dimensions().0;
    let pixmap = render(page, &RenderCache::new(), &InterpreterSettings::default(), &RenderSettings::default(), &PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE });
    std::fs::write(out, pixmap.into_png().ok()?).ok()
}

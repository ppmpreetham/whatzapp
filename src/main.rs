use blenderui::prelude::*;

mod app;
use app::App;

pub mod components;
pub mod utils;
pub mod pages;

mod fonts;
mod icons;
mod hub;
mod needle;
mod prefs;
mod theme;
mod update;
mod backend;
mod storage;

const IMAGES: usize = 64 * 1024 * 1024;
const THEME: &str = include_str!("../themes/theme.json");

struct Demo {
    ui: blenderui::UiSender,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        rsx! {
            <html class="size-full"><App ui={self.ui.clone()} /></html>
        }
    }
}

fn main() {
    blenderui::set_image_budget(IMAGES);
    unsafe { std::env::set_var("BUI_FONT_DIR", fonts::folder()) };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("whatzapp=info,whatsapp_rust=warn,wacore=warn")).init();
    blenderui::load_theme(THEME).expect("themes/theme.json");
    blenderui::set_theme("WhatsApp Dark");

    Application::new().gpu(true).run(|cx| {
        let ui = cx.ui_sender();
        cx.open_window(WindowOptions { titlebar: Some(TitlebarOptions { title: Some("Whatzapp".into()) }), ..WindowOptions::default() }, |_, cx| cx.new(|_| Demo { ui }))
        .unwrap();
    });
}

use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;

const APP_ID: &str = "com.github.mehmet.typwriter";

pub fn run() {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    app.connect_startup(|_| {
        load_css();
    });

    app.connect_activate(|app| {
        if let Some(window) = app.active_window() {
            window.present();
            return;
        }
        let window = crate::window::build_window(app);
        window.present();
    });

    app.connect_open(|app, files, _| {
        let mut opened_any = false;
        for file in files {
            if let Some(path) = file.path() {
                crate::window::open_window_with_file(app, &path);
                opened_any = true;
            }
        }
        if !opened_any {
            if let Some(window) = app.active_window() {
                window.present();
            } else {
                let window = crate::window::build_window(app);
                window.present();
            }
        }
    });

    app.run();
}

fn load_css() {
    let provider = gtk4::CssProvider::new();
    let css_data = include_str!("../data/style.css");
    provider.load_from_string(css_data);
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

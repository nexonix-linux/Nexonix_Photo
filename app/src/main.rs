mod canvas;
mod folder_view;
mod library;
mod viewer;

use adw::prelude::*;
use gtk::gio;

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("com.nexonix.Photos")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.connect_activate(|app| library::window(app).present());
    app.connect_open(|app, files, _| {
        for file in files {
            viewer::window(app, file).present();
        }
    });
    app.run()
}

mod canvas;
mod viewer;

use adw::prelude::*;
use gtk::gio;

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("com.nexonix.Photos")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.connect_activate(|app| library_placeholder(app).present());
    app.connect_open(|app, files, _| {
        for file in files {
            viewer::window(app, file).present();
        }
    });
    app.run()
}

fn library_placeholder(app: &adw::Application) -> adw::ApplicationWindow {
    let page = adw::StatusPage::builder()
        .icon_name("image-x-generic-symbolic")
        .title("Library")
        .build();
    let content = adw::ToolbarView::new();
    content.add_top_bar(&adw::HeaderBar::new());
    content.set_content(Some(&page));
    adw::ApplicationWindow::builder()
        .application(app)
        .title("Nexonix Photos")
        .default_width(900)
        .default_height(640)
        .content(&content)
        .build()
}

use adw::prelude::*;

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("com.nexonix.Photos")
        .build();
    app.connect_activate(|app| {
        adw::ApplicationWindow::builder()
            .application(app)
            .title("Nexonix Photos")
            .default_width(900)
            .default_height(640)
            .build()
            .present();
    });
    app.run()
}

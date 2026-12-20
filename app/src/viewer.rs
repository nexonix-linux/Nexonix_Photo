use adw::prelude::*;
use gtk::{gdk, gio, glib};

use crate::canvas::Canvas;

pub fn window(app: &adw::Application, file: &gio::File) -> adw::ApplicationWindow {
    let name = file
        .basename()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| file.uri().to_string());

    let mut canvas = None;
    let body: gtk::Widget = match gdk::Texture::from_file(file) {
        Ok(texture) => {
            let widget = Canvas::new(&texture);
            canvas = Some(widget.clone());
            widget.upcast()
        }
        Err(err) => adw::StatusPage::builder()
            .icon_name("image-missing-symbolic")
            .title(&name)
            .description(err.message())
            .build()
            .upcast(),
    };

    let content = adw::ToolbarView::new();
    content.add_top_bar(&adw::HeaderBar::new());
    content.set_content(Some(&body));
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(&name)
        .default_width(900)
        .default_height(640)
        .content(&content)
        .build();
    if let Some(canvas) = canvas {
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, _| {
            match key {
                gdk::Key::plus | gdk::Key::equal | gdk::Key::KP_Add => canvas.zoom_step(true),
                gdk::Key::minus | gdk::Key::KP_Subtract => canvas.zoom_step(false),
                gdk::Key::_0 | gdk::Key::KP_0 => canvas.fit(),
                gdk::Key::_1 | gdk::Key::KP_1 => canvas.actual_size(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        window.add_controller(keys);
    }
    window
}

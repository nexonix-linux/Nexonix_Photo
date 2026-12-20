use adw::prelude::*;
use gtk::{gdk, gio};

pub fn window(app: &adw::Application, file: &gio::File) -> adw::ApplicationWindow {
    let name = file
        .basename()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| file.uri().to_string());

    let body: gtk::Widget = match gdk::Texture::from_file(file) {
        Ok(texture) => gtk::Picture::builder()
            .paintable(&texture)
            .content_fit(gtk::ContentFit::Contain)
            .hexpand(true)
            .vexpand(true)
            .build()
            .upcast(),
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
    adw::ApplicationWindow::builder()
        .application(app)
        .title(&name)
        .default_width(900)
        .default_height(640)
        .content(&content)
        .build()
}

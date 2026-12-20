use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, gio, glib};
use nexonix_photos_core::details;
use nexonix_photos_core::folder::{list_folder, position, step};

use crate::canvas::Canvas;

struct Viewer {
    window: adw::ApplicationWindow,
    title: adw::WindowTitle,
    overlay: gtk::Overlay,
    prev: gtk::Button,
    next: gtk::Button,
    list: Vec<PathBuf>,
    index: usize,
    canvas: Option<Canvas>,
    preloaded: Option<(usize, gdk::Texture)>,
}

pub fn window(app: &adw::Application, file: &gio::File) -> adw::ApplicationWindow {
    let (list, index) = file.path().map_or_else(
        || (Vec::new(), 0),
        |path| {
            let mut list = path.parent().and_then(|dir| list_folder(dir).ok()).unwrap_or_default();
            let index = position(&list, &path).unwrap_or_else(|| {
                list.push(path);
                list.len() - 1
            });
            (list, index)
        },
    );

    let title = adw::WindowTitle::new("", "");
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&title));
    let fullscreen = gtk::Button::from_icon_name("view-fullscreen-symbolic");
    fullscreen.set_tooltip_text(Some("Full screen (F11)"));
    header.pack_end(&fullscreen);
    let info = gtk::MenuButton::new();
    info.set_icon_name("dialog-information-symbolic");
    info.set_tooltip_text(Some("Info (I)"));
    info.set_popover(Some(&gtk::Popover::new()));
    header.pack_end(&info);
    let overlay = gtk::Overlay::new();
    let prev = arrow_button("go-previous-symbolic", gtk::Align::Start);
    let next = arrow_button("go-next-symbolic", gtk::Align::End);
    overlay.add_overlay(&prev);
    overlay.add_overlay(&next);
    let content = adw::ToolbarView::new();
    content.add_top_bar(&header);
    content.set_content(Some(&overlay));
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .default_width(900)
        .default_height(640)
        .content(&content)
        .build();

    let viewer = Rc::new(RefCell::new(Viewer {
        window: window.clone(),
        title,
        overlay,
        prev: prev.clone(),
        next: next.clone(),
        list,
        index,
        canvas: None,
        preloaded: None,
    }));
    show(&viewer, file, true);

    prev.connect_clicked({
        let viewer = viewer.clone();
        move |_| go(&viewer, false)
    });
    next.connect_clicked({
        let viewer = viewer.clone();
        move |_| go(&viewer, true)
    });

    info.set_create_popup_func({
        let viewer = viewer.clone();
        move |button| {
            let path = {
                let v = viewer.borrow();
                v.list.get(v.index).cloned()
            };
            if let (Some(path), Some(popover)) = (path, button.popover()) {
                popover.set_child(Some(&info_panel(&path)));
            }
        }
    });

    fullscreen.connect_clicked({
        let window = window.clone();
        move |_| window.set_fullscreened(!window.is_fullscreen())
    });

    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, state| {
        let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
        let window = viewer.borrow().window.clone();
        match key {
            gdk::Key::F11 => window.set_fullscreened(!window.is_fullscreen()),
            gdk::Key::Escape if window.is_fullscreen() => window.set_fullscreened(false),
            gdk::Key::i | gdk::Key::I if !ctrl => info.popup(),
            gdk::Key::Left => go(&viewer, false),
            gdk::Key::Right => go(&viewer, true),
            _ => {
                let canvas = viewer.borrow().canvas.clone();
                let Some(canvas) = canvas else { return glib::Propagation::Proceed };
                match key {
                    gdk::Key::plus | gdk::Key::equal | gdk::Key::KP_Add => canvas.zoom_step(true),
                    gdk::Key::minus | gdk::Key::KP_Subtract => canvas.zoom_step(false),
                    gdk::Key::r | gdk::Key::R if !ctrl => canvas.rotate(key == gdk::Key::r),
                    gdk::Key::c | gdk::Key::C if ctrl => {
                        if let Some(texture) = canvas.texture() {
                            window.clipboard().set_texture(&texture);
                        }
                    }
                    gdk::Key::_0 | gdk::Key::KP_0 => canvas.fit(),
                    gdk::Key::_1 | gdk::Key::KP_1 => canvas.actual_size(),
                    _ => return glib::Propagation::Proceed,
                }
            }
        }
        glib::Propagation::Stop
    });
    window.add_controller(keys);
    window
}

fn info_panel(path: &Path) -> gtk::Grid {
    let grid = gtk::Grid::builder().row_spacing(6).column_spacing(18).margin_top(12).margin_bottom(12).margin_start(12).margin_end(12).build();
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut rows = vec![("Name", name)];
    if let Ok(details) = details::read(path) {
        rows.extend(details.rows());
    }
    for (i, (label, value)) in rows.into_iter().enumerate() {
        let key = gtk::Label::builder().label(label).xalign(0.0).valign(gtk::Align::Start).build();
        key.add_css_class("dim-label");
        let value = gtk::Label::builder().label(value).xalign(0.0).selectable(true).wrap(true).max_width_chars(40).build();
        grid.attach(&key, 0, i as i32, 1, 1);
        grid.attach(&value, 1, i as i32, 1, 1);
    }
    grid
}

fn arrow_button(icon: &str, align: gtk::Align) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    button.add_css_class("osd");
    button.add_css_class("circular");
    button.set_halign(align);
    button.set_valign(gtk::Align::Center);
    button.set_margin_start(12);
    button.set_margin_end(12);
    button
}

fn go(viewer: &Rc<RefCell<Viewer>>, forward: bool) {
    let target = {
        let v = viewer.borrow();
        step(v.list.len(), v.index, forward)
    };
    let Some(target) = target else { return };
    let file = {
        let mut v = viewer.borrow_mut();
        v.index = target;
        gio::File::for_path(&v.list[target])
    };
    show(viewer, &file, forward);
}

fn show(viewer: &Rc<RefCell<Viewer>>, file: &gio::File, forward: bool) {
    let mut v = viewer.borrow_mut();
    let name = file
        .basename()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| file.uri().to_string());
    let texture = match v.preloaded.take() {
        Some((i, texture)) if i == v.index => Ok(texture),
        _ => gdk::Texture::from_file(file),
    };
    let body: gtk::Widget = match texture {
        Ok(texture) => {
            let canvas = Canvas::new(&texture);
            v.canvas = Some(canvas.clone());
            canvas.upcast()
        }
        Err(err) => {
            v.canvas = None;
            adw::StatusPage::builder()
                .icon_name("image-missing-symbolic")
                .title(&name)
                .description(err.message())
                .build()
                .upcast()
        }
    };
    v.overlay.set_child(Some(&body));
    v.window.set_title(Some(&name));
    v.title.set_title(&name);
    let len = v.list.len();
    v.title.set_subtitle(&if len > 1 { format!("{} / {len}", v.index + 1) } else { String::new() });
    v.prev.set_sensitive(step(len, v.index, false).is_some());
    v.next.set_sensitive(step(len, v.index, true).is_some());
    v.prev.set_visible(len > 1);
    v.next.set_visible(len > 1);

    if let Some(ahead) = step(len, v.index, forward) {
        let path = v.list[ahead].clone();
        drop(v);
        let viewer = viewer.clone();
        glib::idle_add_local_once(move || {
            let mut v = viewer.borrow_mut();
            if v.preloaded.as_ref().is_some_and(|(i, _)| *i == ahead) {
                return;
            }
            if let Ok(texture) = gdk::Texture::from_filename(&path) {
                v.preloaded = Some((ahead, texture));
            }
        });
    }
}

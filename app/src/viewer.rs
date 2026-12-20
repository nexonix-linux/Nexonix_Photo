use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, gio, glib};
use nexonix_photos_core::details;
use nexonix_photos_core::folder::{list_folder, position, step};

use crate::canvas::Canvas;
use crate::{folder_view, library};

struct Viewer {
    window: adw::ApplicationWindow,
    title: adw::WindowTitle,
    overlay: gtk::Overlay,
    toasts: adw::ToastOverlay,
    prev: gtk::Button,
    next: gtk::Button,
    nav: adw::NavigationView,
    list: Vec<PathBuf>,
    index: usize,
    canvas: Option<Canvas>,
    preloaded: Option<(usize, gdk::Texture)>,
}

pub fn window(app: &adw::Application, file: &gio::File) -> adw::ApplicationWindow {
    let (list, index) = file.path().map_or_else(
        || (Vec::new(), 0),
        |path| {
            let mut list = path
                .parent()
                .and_then(|dir| list_folder(dir).ok())
                .unwrap_or_default();
            let index = position(&list, &path).unwrap_or_else(|| {
                list.push(path);
                list.len() - 1
            });
            (list, index)
        },
    );

    let nav = adw::NavigationView::new();
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .default_width(900)
        .default_height(640)
        .content(&nav)
        .build();
    nav.add(&adw::NavigationPage::new(
        &page(&window, list, index, &nav),
        "Photo",
    ));
    window
}

pub fn page(
    window: &adw::ApplicationWindow,
    list: Vec<PathBuf>,
    index: usize,
    nav: &adw::NavigationView,
) -> adw::ToolbarView {
    let title = adw::WindowTitle::new("", "");
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&title));
    let fullscreen = gtk::Button::from_icon_name("view-fullscreen-symbolic");
    fullscreen.set_tooltip_text(Some("Full screen (F11)"));
    let folder = gtk::Button::from_icon_name("view-grid-symbolic");
    folder.set_tooltip_text(Some("Folder"));
    header.pack_start(&folder);
    let library = gtk::Button::from_icon_name("image-x-generic-symbolic");
    library.set_tooltip_text(Some("Library"));
    header.pack_start(&library);
    header.pack_end(&fullscreen);
    let info = gtk::MenuButton::new();
    info.set_icon_name("dialog-information-symbolic");
    info.set_tooltip_text(Some("Info (I)"));
    info.set_popover(Some(&gtk::Popover::new()));
    header.pack_end(&info);
    let delete = gtk::Button::from_icon_name("user-trash-symbolic");
    delete.set_tooltip_text(Some("Move to Trash (Delete)"));
    header.pack_end(&delete);
    let overlay = gtk::Overlay::new();
    let prev = arrow_button("go-previous-symbolic", gtk::Align::Start);
    let next = arrow_button("go-next-symbolic", gtk::Align::End);
    overlay.add_overlay(&prev);
    overlay.add_overlay(&next);
    let content = adw::ToolbarView::new();
    content.add_top_bar(&header);
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&overlay));
    content.set_content(Some(&toasts));

    let viewer = Rc::new(RefCell::new(Viewer {
        window: window.clone(),
        nav: nav.clone(),
        title,
        overlay,
        toasts,
        prev: prev.clone(),
        next: next.clone(),
        list,
        index,
        canvas: None,
        preloaded: None,
    }));
    let first = viewer.borrow().list.get(index).cloned();
    if let Some(path) = first {
        show(&viewer, &gio::File::for_path(path), true);
    }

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

    folder.connect_clicked({
        let viewer = viewer.clone();
        move |_| {
            let (window, nav, path) = {
                let v = viewer.borrow();
                (
                    v.window.clone(),
                    v.nav.clone(),
                    v.list.get(v.index).cloned(),
                )
            };
            if let Some(dir) = path.as_deref().and_then(Path::parent) {
                nav.push(&folder_view::page(&window, &nav, dir));
            }
        }
    });

    library.connect_clicked({
        let viewer = viewer.clone();
        move |_| {
            let (window, nav) = {
                let v = viewer.borrow();
                (v.window.clone(), v.nav.clone())
            };
            if nav.find_page("library").is_some() {
                nav.pop_to_tag("library");
            } else {
                nav.push(&library::nav_page(&window, &nav));
            }
        }
    });

    delete.connect_clicked({
        let viewer = viewer.clone();
        move |_| confirm_trash(&viewer)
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
            gdk::Key::Escape => {
                let nav = viewer.borrow().nav.clone();
                if !nav.pop() {
                    return glib::Propagation::Proceed;
                }
            }
            gdk::Key::i | gdk::Key::I if !ctrl => info.popup(),
            gdk::Key::Delete | gdk::Key::KP_Delete => confirm_trash(&viewer),
            gdk::Key::Left => go(&viewer, false),
            gdk::Key::Right => go(&viewer, true),
            _ => {
                let canvas = viewer.borrow().canvas.clone();
                let Some(canvas) = canvas else {
                    return glib::Propagation::Proceed;
                };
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
    content.connect_map({
        let (window, keys) = (window.clone(), keys.clone());
        move |_| window.add_controller(keys.clone())
    });
    content.connect_unmap({
        let window = window.clone();
        move |_| window.remove_controller(&keys)
    });
    content
}

fn info_panel(path: &Path) -> gtk::Grid {
    let grid = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(18)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut rows = vec![("Name", name)];
    if let Ok(details) = details::read(path) {
        rows.extend(details.rows());
    }
    for (i, (label, value)) in rows.into_iter().enumerate() {
        let key = gtk::Label::builder()
            .label(label)
            .xalign(0.0)
            .valign(gtk::Align::Start)
            .build();
        key.add_css_class("dim-label");
        let value = gtk::Label::builder()
            .label(value)
            .xalign(0.0)
            .selectable(true)
            .wrap(true)
            .max_width_chars(40)
            .build();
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

fn confirm_trash(viewer: &Rc<RefCell<Viewer>>) {
    let window = viewer.borrow().window.clone();
    let dialog = adw::AlertDialog::new(Some("Move to trash?"), None);
    dialog.add_responses(&[("cancel", "Cancel"), ("trash", "Move to Trash")]);
    dialog.set_response_appearance("trash", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    let viewer = viewer.clone();
    dialog.choose(Some(&window), gio::Cancellable::NONE, move |response| {
        if response == "trash" {
            trash_current(&viewer);
        }
    });
}

fn trash_current(viewer: &Rc<RefCell<Viewer>>) {
    let (path, window, toasts) = {
        let v = viewer.borrow();
        let Some(path) = v.list.get(v.index).cloned() else {
            return;
        };
        (path, v.window.clone(), v.toasts.clone())
    };
    if let Err(err) = gio::File::for_path(&path).trash(gio::Cancellable::NONE) {
        toasts.add_toast(adw::Toast::new(&format!(
            "Could not move to trash: {}",
            err.message()
        )));
        return;
    }
    let file = {
        let mut v = viewer.borrow_mut();
        let index = v.index;
        v.list.remove(index);
        v.preloaded = None;
        if v.list.is_empty() {
            None
        } else {
            v.index = index.min(v.list.len() - 1);
            Some(gio::File::for_path(&v.list[v.index]))
        }
    };
    match file {
        Some(file) => show(viewer, &file, true),
        None => {
            let nav = viewer.borrow().nav.clone();
            if !nav.pop() {
                window.close();
            }
        }
    }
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
    v.title.set_subtitle(&if len > 1 {
        format!("{} / {len}", v.index + 1)
    } else {
        String::new()
    });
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

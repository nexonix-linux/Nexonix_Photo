use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::{settings_page, viewer};
use adw::prelude::*;
use chrono::{Datelike, Local, NaiveDate};
use gtk::{gio, glib};
use nexonix_photos_core::format::Format;
use nexonix_photos_core::group::group_by_day;
use nexonix_photos_core::index::{Index, Photo};
use nexonix_photos_core::thumbs::thumbnail;

const CELL: i32 = 160;
const GAP: i32 = 4;
const MARGIN: i32 = 12;

enum Row {
    Header(NaiveDate),
    Cells(Vec<PathBuf>),
}

struct State {
    store: gio::ListStore,
    photos: Vec<Photo>,
    columns: usize,
    stack: gtk::Stack,
    spinner: gtk::Spinner,
    refresh: gtk::Button,
    scanning: bool,
    rescan: bool,
}

fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("nexonix")
        .join("photos")
}

fn day_label(date: NaiveDate) -> String {
    let today = Local::now().date_naive();
    if date == today {
        "Today".into()
    } else if today.pred_opt() == Some(date) {
        "Yesterday".into()
    } else {
        glib::DateTime::from_local(
            date.year(),
            date.month() as i32,
            date.day() as i32,
            0,
            0,
            0.0,
        )
        .and_then(|d| d.format("%x"))
        .map_or_else(|_| date.to_string(), |s| s.to_string())
    }
}

fn rebuild(state: &State) {
    let mut rows = Vec::new();
    for group in group_by_day(&state.photos) {
        rows.push(glib::BoxedAnyObject::new(Row::Header(group.date)));
        for chunk in state.photos[group.range].chunks(state.columns) {
            rows.push(glib::BoxedAnyObject::new(Row::Cells(
                chunk.iter().map(|p| p.path.clone()).collect(),
            )));
        }
    }
    state.store.splice(0, state.store.n_items(), &rows);
    let page = if state.photos.is_empty() && !state.scanning {
        "empty"
    } else {
        "grid"
    };
    state.stack.set_visible_child_name(page);
}

fn load_photos() -> Vec<Photo> {
    let path = cache_dir().join("index.db");
    Index::open(&path)
        .and_then(|index| index.photos())
        .unwrap_or_default()
}

fn scan() -> Vec<Photo> {
    let settings = settings_page::load();
    let Ok(mut index) = Index::open(&cache_dir().join("index.db")) else {
        return Vec::new();
    };
    if let Err(e) = index.scan(&settings, |_| {}) {
        eprintln!("scan failed: {e}");
    }
    index.photos().unwrap_or_default()
}

fn start_scan(state: &Rc<RefCell<State>>) {
    {
        let mut s = state.borrow_mut();
        if s.scanning {
            s.rescan = true;
            return;
        }
        s.scanning = true;
        s.rescan = false;
        s.spinner.set_visible(true);
        s.spinner.start();
        s.refresh.set_sensitive(false);
    }
    let state = state.clone();
    glib::spawn_future_local(async move {
        let photos = gio::spawn_blocking(scan).await.unwrap_or_default();
        let rescan = {
            let mut s = state.borrow_mut();
            s.scanning = false;
            s.spinner.stop();
            s.spinner.set_visible(false);
            s.refresh.set_sensitive(true);
            s.photos = photos;
            rebuild(&s);
            s.rescan
        };
        if rescan {
            start_scan(&state);
        }
    });
}

type Open = Rc<dyn Fn(&Path)>;

pub fn thumb_cell(path: &Path, alive: &Arc<AtomicBool>) -> gtk::Overlay {
    let picture = gtk::Picture::new();
    picture.set_content_fit(gtk::ContentFit::Cover);
    let cell = gtk::Overlay::new();
    cell.set_child(Some(&picture));
    cell.set_size_request(CELL, CELL);
    cell.set_overflow(gtk::Overflow::Hidden);
    cell.add_css_class("card");
    if !Format::from_path(path).is_some_and(Format::is_library_format) {
        let icon = gtk::Image::from_icon_name("image-x-generic-symbolic");
        icon.set_pixel_size(48);
        icon.add_css_class("dim-label");
        cell.add_overlay(&icon);
        return cell;
    }
    let (path, alive) = (path.to_path_buf(), alive.clone());
    glib::spawn_future_local(async move {
        let thumb = gio::spawn_blocking(move || {
            alive
                .load(Ordering::Relaxed)
                .then(|| thumbnail(&cache_dir().join("thumbs"), &path).ok())
                .flatten()
        })
        .await;
        if let Ok(Some(file)) = thumb {
            picture.set_filename(Some(file));
        }
    });
    cell
}

fn fill_row(row: &gtk::Box, data: &Row, alive: &Arc<AtomicBool>, open: &Rc<OnceCell<Open>>) {
    while let Some(child) = row.first_child() {
        row.remove(&child);
    }
    match data {
        Row::Header(date) => {
            let label = gtk::Label::new(Some(&day_label(*date)));
            label.add_css_class("heading");
            label.set_xalign(0.0);
            label.set_margin_top(12);
            label.set_margin_bottom(4);
            row.append(&label);
        }
        Row::Cells(paths) => {
            let line = gtk::Box::new(gtk::Orientation::Horizontal, GAP);
            for path in paths {
                let cell = thumb_cell(path, alive);
                line.append(&cell);
                let click = gtk::GestureClick::new();
                click.connect_released({
                    let (path, open) = (path.clone(), open.clone());
                    move |_, _, _, _| {
                        if let Some(open) = open.get() {
                            open(&path);
                        }
                    }
                });
                cell.add_controller(click);
            }
            row.append(&line);
        }
    }
}

pub fn nav_page(window: &adw::ApplicationWindow, nav: &adw::NavigationView) -> adw::NavigationPage {
    let store = gio::ListStore::new::<glib::BoxedAnyObject>();
    let alive: Rc<RefCell<HashMap<gtk::ListItem, Arc<AtomicBool>>>> = Rc::default();
    let open: Rc<OnceCell<Open>> = Rc::default();

    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().expect("list item");
        let row = gtk::Box::new(gtk::Orientation::Vertical, 0);
        row.set_margin_start(MARGIN);
        row.set_margin_end(MARGIN);
        item.set_child(Some(&row));
    });
    factory.connect_bind({
        let (alive, open) = (alive.clone(), open.clone());
        move |_, item| {
            let item = item.downcast_ref::<gtk::ListItem>().expect("list item");
            let row = item.child().and_downcast::<gtk::Box>().expect("row box");
            let object = item
                .item()
                .and_downcast::<glib::BoxedAnyObject>()
                .expect("row object");
            let flag = Arc::new(AtomicBool::new(true));
            alive.borrow_mut().insert(item.clone(), flag.clone());
            fill_row(&row, &object.borrow::<Row>(), &flag, &open);
        }
    });
    factory.connect_unbind(move |_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().expect("list item");
        if let Some(flag) = alive.borrow_mut().remove(item) {
            flag.store(false, Ordering::Relaxed);
        }
        if let Some(row) = item.child().and_downcast::<gtk::Box>() {
            while let Some(child) = row.first_child() {
                row.remove(&child);
            }
        }
    });

    let list = gtk::ListView::new(
        Some(gtk::NoSelection::new(Some(store.clone()))),
        Some(factory),
    );
    let scroller = gtk::ScrolledWindow::builder()
        .child(&list)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();

    let add_folder = gtk::Button::builder()
        .label("Add folder")
        .halign(gtk::Align::Center)
        .css_classes(["suggested-action", "pill"])
        .build();
    let empty = adw::StatusPage::builder()
        .icon_name("image-x-generic-symbolic")
        .title("No photos yet")
        .description("Add a folder with photos to see them here.")
        .child(&add_folder)
        .build();
    let stack = gtk::Stack::new();
    stack.add_named(&scroller, Some("grid"));
    stack.add_named(&empty, Some("empty"));

    let spinner = gtk::Spinner::new();
    spinner.set_visible(false);
    spinner.set_tooltip_text(Some("Looking for new photos"));
    let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh.set_tooltip_text(Some("Refresh"));
    let menu = gio::Menu::new();
    menu.append(Some("Settings"), Some("win.settings"));
    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .primary(true)
        .build();
    let header = adw::HeaderBar::new();
    header.pack_end(&menu_button);
    header.pack_end(&refresh);
    header.pack_end(&spinner);
    let content = adw::ToolbarView::new();
    content.add_top_bar(&header);
    content.set_content(Some(&stack));

    let state = Rc::new(RefCell::new(State {
        store,
        photos: Vec::new(),
        columns: 4,
        stack,
        spinner,
        refresh: refresh.clone(),
        scanning: true,
        rescan: false,
    }));

    scroller.hadjustment().connect_page_size_notify({
        let state = state.clone();
        move |adj| {
            let columns =
                (((adj.page_size() as i32 - 2 * MARGIN + GAP) / (CELL + GAP)).max(1)) as usize;
            let Ok(mut s) = state.try_borrow_mut() else {
                return;
            };
            if s.columns != columns {
                s.columns = columns;
                rebuild(&s);
            }
        }
    });
    refresh.connect_clicked({
        let state = state.clone();
        move |_| start_scan(&state)
    });

    let changed: Rc<dyn Fn()> = Rc::new({
        let state = state.clone();
        move || start_scan(&state)
    });
    add_folder.connect_clicked({
        let (window, changed) = (window.clone(), changed.clone());
        move |_| settings_page::add_source(&window, changed.clone())
    });
    let settings = gio::SimpleAction::new("settings", None);
    settings.connect_activate({
        let (window, nav) = (window.clone(), nav.clone());
        move |_, _| {
            if nav.visible_page_tag().as_deref() != Some("settings") {
                nav.push(&settings_page::page(&window, changed.clone()));
            }
        }
    });
    window.add_action(&settings);

    glib::spawn_future_local({
        let state = state.clone();
        async move {
            let photos = gio::spawn_blocking(load_photos).await.unwrap_or_default();
            {
                let mut s = state.borrow_mut();
                s.scanning = false;
                s.photos = photos;
                rebuild(&s);
            }
            start_scan(&state);
        }
    });

    let _ = open.set(Rc::new({
        let (window, nav) = (window.clone(), nav.clone());
        move |path| {
            let list: Vec<PathBuf> = state
                .borrow()
                .photos
                .iter()
                .map(|p| p.path.clone())
                .collect();
            let Some(index) = list.iter().position(|p| p == path) else {
                return;
            };
            let page = viewer::page(&window, list, index, &nav);
            nav.push(&adw::NavigationPage::new(&page, "Photo"));
        }
    }));
    adw::NavigationPage::with_tag(&content, "Nexonix Photos", "library")
}

pub fn window(app: &adw::Application) -> adw::ApplicationWindow {
    let nav = adw::NavigationView::new();
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Nexonix Photos")
        .default_width(900)
        .default_height(640)
        .content(&nav)
        .build();
    nav.add(&nav_page(&window, &nav));
    window
}

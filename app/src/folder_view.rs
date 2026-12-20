use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use adw::prelude::*;
use gtk::{gio, glib};
use nexonix_photos_core::folder::list_folder;

use crate::{library, viewer};

pub fn page(
    window: &adw::ApplicationWindow,
    nav: &adw::NavigationView,
    dir: &Path,
) -> adw::NavigationPage {
    let list = list_folder(dir).unwrap_or_default();
    let store = gio::ListStore::new::<glib::BoxedAnyObject>();
    store.extend_from_slice(
        &list
            .iter()
            .cloned()
            .map(glib::BoxedAnyObject::new)
            .collect::<Vec<_>>(),
    );

    let alive: Rc<RefCell<HashMap<gtk::ListItem, Arc<AtomicBool>>>> = Rc::default();
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_bind({
        let alive = alive.clone();
        move |_, item| {
            let item = item.downcast_ref::<gtk::ListItem>().expect("list item");
            let object = item
                .item()
                .and_downcast::<glib::BoxedAnyObject>()
                .expect("path object");
            let flag = Arc::new(AtomicBool::new(true));
            alive.borrow_mut().insert(item.clone(), flag.clone());
            let cell = library::thumb_cell(&object.borrow::<PathBuf>(), &flag);
            cell.set_margin_top(2);
            cell.set_margin_bottom(2);
            cell.set_margin_start(2);
            cell.set_margin_end(2);
            item.set_child(Some(&cell));
        }
    });
    factory.connect_unbind(move |_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().expect("list item");
        if let Some(flag) = alive.borrow_mut().remove(item) {
            flag.store(false, Ordering::Relaxed);
        }
        item.set_child(gtk::Widget::NONE);
    });

    let grid = gtk::GridView::new(Some(gtk::NoSelection::new(Some(store))), Some(factory));
    grid.set_single_click_activate(true);
    grid.set_max_columns(64);
    grid.set_margin_start(10);
    grid.set_margin_end(10);
    grid.connect_activate({
        let (window, nav) = (window.clone(), nav.clone());
        move |_, position| {
            let page = viewer::page(&window, list.clone(), position as usize, &nav);
            nav.push(&adw::NavigationPage::new(&page, "Photo"));
        }
    });
    let scroller = gtk::ScrolledWindow::builder()
        .child(&grid)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();

    let content = adw::ToolbarView::new();
    content.add_top_bar(&adw::HeaderBar::new());
    if store_is_empty(&grid) {
        content.set_content(Some(
            &adw::StatusPage::builder()
                .icon_name("folder-symbolic")
                .title("No photos in this folder")
                .build(),
        ));
    } else {
        content.set_content(Some(&scroller));
    }
    let name = dir.file_name().map_or_else(
        || dir.to_string_lossy().into_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    adw::NavigationPage::new(&content, &name)
}

fn store_is_empty(grid: &gtk::GridView) -> bool {
    grid.model().is_none_or(|m| m.n_items() == 0)
}

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;
use nexonix_photos_core::settings::Settings;

type Field = fn(&mut Settings) -> &mut Vec<PathBuf>;

fn config_base() -> PathBuf {
    dirs::config_dir().unwrap_or_default()
}

pub fn load() -> Settings {
    Settings::load(&config_base())
}

fn update(field: Field, change: impl FnOnce(&mut Vec<PathBuf>)) {
    let mut settings = load();
    change(field(&mut settings));
    if let Err(e) = settings.save(&config_base()) {
        eprintln!("cannot save settings: {e}");
    }
}

fn add(field: Field, path: PathBuf) {
    update(field, |list| {
        if !list.contains(&path) {
            list.push(path);
        }
    });
}

fn sources(settings: &mut Settings) -> &mut Vec<PathBuf> {
    &mut settings.sources
}

fn exclusions(settings: &mut Settings) -> &mut Vec<PathBuf> {
    &mut settings.exclusions
}

pub fn pick_folder(window: &adw::ApplicationWindow, picked: impl Fn(PathBuf) + 'static) {
    let window = window.clone();
    glib::spawn_future_local(async move {
        let dialog = gtk::FileDialog::builder().title("Choose a folder").build();
        if let Ok(file) = dialog.select_folder_future(Some(&window)).await {
            if let Some(path) = file.path() {
                picked(path);
            }
        }
    });
}

pub fn add_source(window: &adw::ApplicationWindow, changed: Rc<dyn Fn()>) {
    pick_folder(window, move |path| {
        add(sources, path);
        changed();
    });
}

struct Group {
    group: adw::PreferencesGroup,
    rows: RefCell<Vec<adw::ActionRow>>,
    field: Field,
}

impl Group {
    fn new(title: &str, description: &str, field: Field) -> Rc<Group> {
        let group = adw::PreferencesGroup::builder()
            .title(title)
            .description(description)
            .build();
        Rc::new(Group {
            group,
            rows: RefCell::default(),
            field,
        })
    }

    fn refill(self: &Rc<Self>, changed: &Rc<dyn Fn()>) {
        for row in self.rows.borrow_mut().drain(..) {
            self.group.remove(&row);
        }
        let mut settings = load();
        for path in (self.field)(&mut settings).clone() {
            let row = adw::ActionRow::builder()
                .title(path.to_string_lossy())
                .title_lines(1)
                .build();
            let remove = gtk::Button::from_icon_name("list-remove-symbolic");
            remove.set_valign(gtk::Align::Center);
            remove.set_tooltip_text(Some("Remove"));
            remove.add_css_class("flat");
            remove.connect_clicked({
                let (this, changed) = (self.clone(), changed.clone());
                move |_| {
                    update(this.field, |list| list.retain(|p| p != &path));
                    this.refill(&changed);
                    changed();
                }
            });
            row.add_suffix(&remove);
            self.group.add(&row);
            self.rows.borrow_mut().push(row);
        }
    }
}

pub fn page(window: &adw::ApplicationWindow, changed: Rc<dyn Fn()>) -> adw::NavigationPage {
    let page = adw::PreferencesPage::new();
    for (group, label) in [
        (
            Group::new(
                "Photo folders",
                "The Library shows photos from these folders and their subfolders.",
                sources,
            ),
            "Add photo folder",
        ),
        (
            Group::new(
                "Skipped folders",
                "Photos in these folders are left out of the Library.",
                exclusions,
            ),
            "Add skipped folder",
        ),
    ] {
        let add_button = gtk::Button::from_icon_name("list-add-symbolic");
        add_button.set_tooltip_text(Some(label));
        add_button.set_valign(gtk::Align::Center);
        add_button.add_css_class("flat");
        group.group.set_header_suffix(Some(&add_button));
        group.refill(&changed);
        add_button.connect_clicked({
            let (group, window, changed) = (group.clone(), window.clone(), changed.clone());
            move |_| {
                let (group, changed) = (group.clone(), changed.clone());
                pick_folder(&window, move |path| {
                    add(group.field, path);
                    group.refill(&changed);
                    changed();
                });
            }
        });
        page.add(&group.group);
    }
    let content = adw::ToolbarView::new();
    content.add_top_bar(&adw::HeaderBar::new());
    content.set_content(Some(&page));
    adw::NavigationPage::with_tag(&content, "Settings", "settings")
}

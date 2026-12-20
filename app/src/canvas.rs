use std::cell::Cell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, graphene, gsk};
use nexonix_photos_core::zoom::View;

const WHEEL_STEP: f64 = 1.1;

mod imp {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    pub struct Canvas {
        pub texture: RefCell<Option<gdk::Texture>>,
        pub view: Cell<Option<View>>,
        pub quarters: Cell<u8>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Canvas {
        const NAME: &'static str = "NexonixPhotosCanvas";
        type Type = super::Canvas;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Canvas {}

    impl WidgetImpl for Canvas {
        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            self.obj()
                .update((width as f64, height as f64), |view, viewport| {
                    view.resize(viewport)
                });
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let (Some(texture), Some(view)) = (self.texture.borrow().clone(), self.view.get())
            else {
                return;
            };
            let (width, height) = (obj.width() as f64, obj.height() as f64);
            let (scale, offset) = (view.scale(), view.offset());
            let (iw, ih) = (
                texture.width() as f64 * scale,
                texture.height() as f64 * scale,
            );
            let filter = if scale < 1.0 {
                gsk::ScalingFilter::Trilinear
            } else {
                gsk::ScalingFilter::Linear
            };
            snapshot.translate(&graphene::Point::new(
                (width / 2.0 + offset.0) as f32,
                (height / 2.0 + offset.1) as f32,
            ));
            snapshot.rotate(self.quarters.get() as f32 * 90.0);
            snapshot.append_scaled_texture(
                &texture,
                filter,
                &graphene::Rect::new((-iw / 2.0) as f32, (-ih / 2.0) as f32, iw as f32, ih as f32),
            );
        }
    }
}

glib::wrapper! {
    pub struct Canvas(ObjectSubclass<imp::Canvas>) @extends gtk::Widget, @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Canvas {
    pub fn new(texture: &gdk::Texture) -> Self {
        let canvas: Self = glib::Object::new();
        *canvas.imp().texture.borrow_mut() = Some(texture.clone());
        canvas.set_hexpand(true);
        canvas.set_vexpand(true);
        canvas.set_overflow(gtk::Overflow::Hidden);
        canvas.connect_gestures();
        canvas
    }

    pub fn texture(&self) -> Option<gdk::Texture> {
        self.imp().texture.borrow().clone()
    }

    pub fn rotate(&self, clockwise: bool) {
        let imp = self.imp();
        imp.quarters
            .set((imp.quarters.get() + if clockwise { 1 } else { 3 }) % 4);
        imp.view.set(None);
        self.fit();
    }

    pub fn fit(&self) {
        self.update(self.viewport(), |view, viewport| view.fit(viewport));
    }

    pub fn actual_size(&self) {
        self.update(self.viewport(), |view, viewport| {
            view.zoom_to(viewport, (0.0, 0.0), 1.0)
        });
    }

    pub fn zoom_step(&self, zoom_in: bool) {
        self.update(self.viewport(), |view, viewport| {
            view.zoom_step(viewport, (0.0, 0.0), zoom_in)
        });
    }

    fn viewport(&self) -> (f64, f64) {
        (self.width() as f64, self.height() as f64)
    }

    fn update(&self, viewport: (f64, f64), change: impl FnOnce(&mut View, (f64, f64))) {
        let imp = self.imp();
        let Some(texture) = imp.texture.borrow().clone() else {
            return;
        };
        if viewport.0 < 1.0 || viewport.1 < 1.0 {
            return;
        }
        let image = (texture.width() as f64, texture.height() as f64);
        let image = if imp.quarters.get() % 2 == 1 {
            (image.1, image.0)
        } else {
            image
        };
        let mut view = imp.view.get().unwrap_or_else(|| View::new(image, viewport));
        change(&mut view, viewport);
        imp.view.set(Some(view));
        self.queue_draw();
    }

    fn relative_to_center(&self, x: f64, y: f64) -> (f64, f64) {
        (
            x - self.width() as f64 / 2.0,
            y - self.height() as f64 / 2.0,
        )
    }

    fn connect_gestures(&self) {
        let pointer = Rc::new(Cell::new((0.0, 0.0)));
        let motion = gtk::EventControllerMotion::new();
        motion.connect_motion({
            let pointer = pointer.clone();
            move |_, x, y| pointer.set((x, y))
        });
        self.add_controller(motion);

        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        scroll.connect_scroll({
            let canvas = self.clone();
            move |_, _, dy| {
                let at = pointer.get();
                let at = canvas.relative_to_center(at.0, at.1);
                canvas.update(canvas.viewport(), |view, viewport| {
                    view.zoom_by(viewport, at, WHEEL_STEP.powf(-dy));
                });
                glib::Propagation::Stop
            }
        });
        self.add_controller(scroll);

        let pinch = gtk::GestureZoom::new();
        let pinch_start = Rc::new(Cell::new(1.0));
        pinch.connect_begin({
            let (canvas, pinch_start) = (self.clone(), pinch_start.clone());
            move |_, _| pinch_start.set(canvas.imp().view.get().map_or(1.0, |view| view.scale()))
        });
        pinch.connect_scale_changed({
            let canvas = self.clone();
            move |gesture, factor| {
                let (x, y) = gesture.bounding_box_center().unwrap_or((0.0, 0.0));
                let at = canvas.relative_to_center(x, y);
                canvas.update(canvas.viewport(), |view, viewport| {
                    view.zoom_to(viewport, at, pinch_start.get() * factor);
                });
            }
        });
        self.add_controller(pinch);

        let drag = gtk::GestureDrag::new();
        let last = Rc::new(Cell::new((0.0, 0.0)));
        drag.connect_drag_begin({
            let last = last.clone();
            move |_, _, _| last.set((0.0, 0.0))
        });
        drag.connect_drag_update({
            let canvas = self.clone();
            move |_, dx, dy| {
                let prev = last.replace((dx, dy));
                canvas.update(canvas.viewport(), |view, viewport| {
                    view.pan(viewport, dx - prev.0, dy - prev.1)
                });
            }
        });
        self.add_controller(drag);

        let click = gtk::GestureClick::new();
        click.connect_pressed({
            let canvas = self.clone();
            move |_, presses, x, y| {
                if presses == 2 {
                    let at = canvas.relative_to_center(x, y);
                    canvas.update(canvas.viewport(), |view, viewport| {
                        view.toggle(viewport, at)
                    });
                }
            }
        });
        self.add_controller(click);
    }
}

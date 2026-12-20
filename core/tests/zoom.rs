use nexonix_photos_core::zoom::View;

const VP: (f64, f64) = (800.0, 600.0);

fn point_under(view: &View, pointer: (f64, f64)) -> (f64, f64) {
    let (o, s) = (view.offset(), view.scale());
    ((pointer.0 - o.0) / s, (pointer.1 - o.1) / s)
}

#[test]
fn large_image_fits_down_small_image_fits_up() {
    assert_eq!(View::new((4000.0, 3000.0), VP).scale(), 0.2);
    assert_eq!(View::new((400.0, 300.0), VP).scale(), 2.0);
}

#[test]
fn zoom_keeps_the_point_under_the_pointer() {
    let mut view = View::new((4000.0, 3000.0), VP);
    view.zoom_to(VP, (0.0, 0.0), 1.0);
    view.pan(VP, 500.0, 300.0);
    let pointer = (120.0, -80.0);
    let before = point_under(&view, pointer);
    view.zoom_by(VP, pointer, 2.0);
    let after = point_under(&view, pointer);
    assert!((before.0 - after.0).abs() < 1e-9 && (before.1 - after.1).abs() < 1e-9);
}

#[test]
fn pan_stops_at_the_image_edge() {
    let mut view = View::new((4000.0, 3000.0), VP);
    view.zoom_to(VP, (0.0, 0.0), 1.0);
    view.pan(VP, 1e9, -1e9);
    assert_eq!(view.offset(), (1600.0, -1200.0));
}

#[test]
fn image_smaller_than_viewport_stays_centred() {
    let mut view = View::new((400.0, 300.0), VP);
    view.zoom_to(VP, (0.0, 0.0), 1.0);
    view.pan(VP, 300.0, 300.0);
    assert_eq!(view.offset(), (0.0, 0.0));
}

#[test]
fn scale_is_limited() {
    let mut view = View::new((4000.0, 3000.0), VP);
    view.zoom_by(VP, (0.0, 0.0), 1e6);
    assert_eq!(view.scale(), 32.0);
    view.zoom_by(VP, (0.0, 0.0), 1e-9);
    assert_eq!(view.scale(), 0.2);
    let mut small = View::new((400.0, 300.0), VP);
    small.zoom_by(VP, (0.0, 0.0), 1e-9);
    assert_eq!(small.scale(), 1.0);
}

#[test]
fn toggle_switches_between_fit_and_actual_size() {
    let mut view = View::new((4000.0, 3000.0), VP);
    view.toggle(VP, (0.0, 0.0));
    assert_eq!(view.scale(), 1.0);
    view.toggle(VP, (0.0, 0.0));
    assert!(view.is_fitted());
    let mut small = View::new((400.0, 300.0), VP);
    small.toggle(VP, (0.0, 0.0));
    assert_eq!(small.scale(), 1.0);
    small.toggle(VP, (0.0, 0.0));
    assert!(small.is_fitted() && small.scale() == 2.0);
}

#[test]
fn resize_refits_only_while_fitted() {
    let mut view = View::new((4000.0, 3000.0), VP);
    view.resize((400.0, 300.0));
    assert_eq!(view.scale(), 0.1);
    view.zoom_to((400.0, 300.0), (0.0, 0.0), 1.0);
    view.resize((800.0, 600.0));
    assert_eq!(view.scale(), 1.0);
}

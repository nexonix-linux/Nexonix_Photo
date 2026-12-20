const STEP: f64 = 1.25;
const MAX_SCALE: f64 = 32.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    image: (f64, f64),
    scale: f64,
    offset: (f64, f64),
    fitted: bool,
}

impl View {
    pub fn new(image: (f64, f64), viewport: (f64, f64)) -> Self {
        let mut view = View {
            image,
            scale: 1.0,
            offset: (0.0, 0.0),
            fitted: true,
        };
        view.fit(viewport);
        view
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn offset(&self) -> (f64, f64) {
        self.offset
    }

    pub fn is_fitted(&self) -> bool {
        self.fitted
    }

    pub fn fit(&mut self, viewport: (f64, f64)) {
        self.fitted = true;
        self.scale = self.fit_scale(viewport);
        self.offset = (0.0, 0.0);
    }

    pub fn resize(&mut self, viewport: (f64, f64)) {
        if self.fitted {
            self.fit(viewport);
        } else {
            self.clamp(viewport);
        }
    }

    /// `pointer` is relative to the centre of the viewport.
    pub fn zoom_to(&mut self, viewport: (f64, f64), pointer: (f64, f64), scale: f64) {
        let fit = self.fit_scale(viewport);
        let scale = scale.clamp(fit.min(1.0), MAX_SCALE.max(fit));
        let ratio = scale / self.scale;
        self.offset = (
            pointer.0 - (pointer.0 - self.offset.0) * ratio,
            pointer.1 - (pointer.1 - self.offset.1) * ratio,
        );
        self.scale = scale;
        self.fitted = false;
        self.clamp(viewport);
    }

    pub fn zoom_by(&mut self, viewport: (f64, f64), pointer: (f64, f64), factor: f64) {
        self.zoom_to(viewport, pointer, self.scale * factor);
    }

    pub fn zoom_step(&mut self, viewport: (f64, f64), pointer: (f64, f64), zoom_in: bool) {
        self.zoom_by(viewport, pointer, if zoom_in { STEP } else { 1.0 / STEP });
    }

    pub fn toggle(&mut self, viewport: (f64, f64), pointer: (f64, f64)) {
        if (self.scale - 1.0).abs() < 1e-9 {
            self.fit(viewport);
        } else {
            self.zoom_to(viewport, pointer, 1.0);
        }
    }

    pub fn pan(&mut self, viewport: (f64, f64), dx: f64, dy: f64) {
        self.offset = (self.offset.0 + dx, self.offset.1 + dy);
        self.clamp(viewport);
    }

    fn fit_scale(&self, viewport: (f64, f64)) -> f64 {
        (viewport.0 / self.image.0)
            .min(viewport.1 / self.image.1)
            .max(f64::MIN_POSITIVE)
    }

    fn clamp(&mut self, viewport: (f64, f64)) {
        let axis = |offset: f64, image: f64, view: f64| {
            let reach = ((image * self.scale) - view).max(0.0) / 2.0;
            offset.clamp(-reach, reach)
        };
        self.offset = (
            axis(self.offset.0, self.image.0, viewport.0),
            axis(self.offset.1, self.image.1, viewport.1),
        );
    }
}

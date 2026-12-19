//! Map a point in the window to the tilted bottle, then to the curved print.
//! The cap belongs to the bottle itself, so hit-test it before bending the label.

pub const SIZE: [f32; 2] = [600., 920.];
pub const ROTATION: [f32; 2] = [0.99939, 0.0349];

pub fn scale(width: f32, height: f32) -> f32 {
    (width / SIZE[0]).min(height / SIZE[1])
}

pub struct Point {
    x: f32,
    y: f32,
}

impl Point {
    pub fn from_window(width: f32, height: f32, x: f32, y: f32) -> Self {
        let scale = scale(width, height);
        let u = (x - width * 0.5) / scale;
        let v = (y - height * 0.5) / scale;
        let [cos, sin] = ROTATION;
        Self {
            x: cos * u - sin * v,
            y: sin * u + cos * v + SIZE[1] * 0.5,
        }
    }

    pub fn label(&self) -> [f32; 2] {
        let Self { x, y } = *self;
        [
            x * (1. + 0.045 * (x / 270.).powi(2)),
            y - (260. - y) * 0.038 * (x / 245.).powi(2),
        ]
    }

    pub fn on_cap(&self) -> bool {
        let seam = self.y - 813. + 13. * (self.x / 263.).powi(2);
        // Distance to the inner rectangle of the cap in bottle.wgsl.
        let dx = (self.x.abs() - 243.).max(0.);
        let dy = ((seam - 68.).abs() - 52.).max(0.);
        dx.hypot(dy) <= 16.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_testing_tracks_the_bottle_across_aspect_ratios_and_display_scales() {
        for (w, h, s) in [
            (760., 920., 1.0_f32),
            (1520., 1840., 2.),
            (350., 690., 350. / 600.),
            (1200., 460., 0.5),
        ] {
            let at = |x: f32, y: f32| Point::from_window(w, h, w * 0.5 + x * s, h * 0.5 + y * s);
            assert!(at(0., 400.).on_cap());
            assert!(!at(0., 340.).on_cap());
            assert!(!at(290., 400.).on_cap());
            let [x, y] = at(100., -200.).label();
            assert!((x - 107.68).abs() < 0.1);
            assert!((y - 263.64).abs() < 0.1);
        }
    }
}

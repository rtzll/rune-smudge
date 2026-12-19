//! Direct manipulation, friction and spring return in label coordinates.
use crate::label::Letter;

const RUB_RADIUS: f32 = 56.;
const MEND_RADIUS: f32 = 60.;
const SAMPLE_SPACING: f32 = 5.;

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Rub,
    Mend,
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Letter {
    fn contain(&mut self) {
        let inset = self.size[0].hypot(self.size[1]) * 0.5;
        let edge = 268. - inset;
        self.pos[0] = self.pos[0].clamp(-edge, edge);
        let bevel = ((self.pos[0].abs() - 178.).max(0.) / 90.).powi(3);
        self.pos[1] = self.pos[1].clamp(54. + inset + 62. * bevel, 796. - inset - 24. * bevel);
    }

    pub fn clean(&mut self) {
        if self.fixed {
            return;
        }
        self.pos = self.home;
        self.wear = 0.;
        self.angle = 0.;
        self.velocity = [0.; 3];
        self.mending = false;
    }

    pub fn weather(&mut self) {
        if self.fixed {
            return;
        }
        self.clean();
        let [x, y] = self.home;
        let band = (y - 404. + x * 0.36 + 30. * (x * 0.02).sin()) / 136.;
        let damage =
            0.042 + 0.91 * (-band * band).exp() + 0.18 * (-((y - 573.) / 68.).powi(2)).exp();
        // Keep the printed gestures and sample information legible on first launch.
        if !(148.0..=608.0).contains(&y) || self.seed > damage {
            return;
        }
        let noise = |k: f32| ((self.seed * 14543. + k) * k).sin();
        let amount = (1. - self.seed / damage).powf(1.6);
        self.wear = 1.;
        self.pos[0] += amount * (noise(13.) * 68. + 20.);
        self.pos[1] = (y + amount * noise(31.) * 65.).clamp(150., 609.);
        self.angle = amount * noise(23.) * 2.9;
        self.contain();
    }

    pub fn step(&mut self, dt: f32, reduced: bool) -> bool {
        if self.fixed {
            return false;
        }
        if self.mending {
            if reduced || (distance(self.pos, self.home) < 0.08 && self.angle.abs() < 0.005) {
                self.clean();
                return false;
            }
            // Exact critically damped return, with a little variation between letters.
            let k = 17. + self.seed * 12.;
            let decay = (-k * dt).exp();
            for ((p, v), target) in self
                .pos
                .iter_mut()
                .chain([&mut self.angle])
                .zip(&mut self.velocity)
                .zip([self.home[0], self.home[1], 0.])
            {
                let x = *p - target;
                let b = *v + k * x;
                *p = target + (x + b * dt) * decay;
                *v = (*v - k * b * dt) * decay;
            }
            return true;
        }
        let [vx, vy, spin] = self.velocity;
        if reduced || vx.abs() + vy.abs() + spin.abs() < 0.5 {
            self.velocity = [0.; 3];
            return false;
        }
        let drag = 12. + self.seed * 11.;
        let decay = (-drag * dt).exp();
        let travel = (1. - decay) / drag;
        self.pos[0] += vx * travel;
        self.pos[1] += vy * travel;
        self.angle += spin * travel;
        self.velocity = self.velocity.map(|v| v * decay);
        self.contain();
        true
    }
}

// Subdivide long events so even a fast swipe has a continuous footprint.
pub fn stroke(letters: &mut [Letter], tool: Tool, from: [f32; 2], to: [f32; 2], tap: bool) {
    let count = (distance(from, to) / SAMPLE_SPACING).ceil().clamp(1., 300.);
    let dx = (to[0] - from[0]) / count;
    let dy = (to[1] - from[1]) / count;
    let length = dx.hypot(dy);
    if !tap && length == 0. {
        return;
    }
    for i in 1..=count as usize {
        let p = [from[0] + dx * i as f32, from[1] + dy * i as f32];
        for l in letters.iter_mut().filter(|l| !l.fixed) {
            match tool {
                Tool::Mend => {
                    // A missing letter can be found by touching its old space, too.
                    if distance(l.pos, p) < MEND_RADIUS || distance(l.home, p) < MEND_RADIUS {
                        l.mending = true;
                    }
                }
                Tool::Rub => l.rub(p, [dx, dy], length, tap),
            }
        }
    }
}

impl Letter {
    fn rub(&mut self, p: [f32; 2], [dx, dy]: [f32; 2], length: f32, tap: bool) {
        let ox = self.pos[0] - p[0];
        let oy = self.pos[1] - p[1];
        // Reject distant type before doing any trigonometry.
        if ox * ox + oy * oy >= RUB_RADIUS * RUB_RADIUS {
            return;
        }
        let r = ox.hypot(oy);
        let edge = 1. - (r / RUB_RADIUS).powi(2);
        let pressure = edge * edge;
        let grip = (self.seed * 1743.).sin();
        self.wear += pressure * if tap { 18. } else { length };
        if self.wear < 2. + self.seed.powi(3) * 72. {
            return;
        }
        if self.mending {
            self.velocity = [0.; 3];
            self.mending = false;
        }
        let forward = 0.51 + 0.26 * grip;
        let push = if tap { 7. } else { length * 0.23 };
        let side = (self.seed * 823.).cos() * 0.32;
        let mx = pressure * (dx * forward - dy * side + ox * push / (r + 3.));
        let my = pressure * (dy * forward + dx * side + oy * push / (r + 3.));
        let spin = pressure
            * ((oy * dx - ox * dy) * 0.00084
                + grip * (length * 0.026 + if tap { 0.33 } else { 0. }));
        self.pos[0] += mx;
        self.pos[1] += my;
        self.angle = (self.angle + spin) % std::f32::consts::TAU;
        for (v, d) in self.velocity.iter_mut().zip([mx, my, spin]) {
            *v = (*v * 0.75 + d * 15.).clamp(-350., 350.);
        }
        self.contain();
    }
}

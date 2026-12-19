//! Smudge the lettering on a sun milk bottle.
#![forbid(unsafe_code)]
mod geometry;
mod ink;
mod label;
mod render;

use geometry::Point;
use ink::{Tool, stroke};
use label::{Letter, Print};
use rune::{App, AppSpec, Cursor, Cx, Drag, El, Key, KeyEvent, Phase, Tx, el};

#[derive(Clone, Copy, PartialEq)]
enum Gesture {
    Idle,
    Cap,
    Brush { tool: Tool, last: [f32; 2] },
}

struct Bottle {
    print: Print,
    gesture: Gesture,
}

impl Bottle {
    fn new() -> Self {
        let mut print = Print::new();
        print.letters.iter_mut().for_each(Letter::weather);
        Self {
            print,
            gesture: Gesture::Idle,
        }
    }

    fn restore(&mut self) {
        for l in &mut self.print.letters {
            l.mending = !l.fixed;
        }
    }
}

// A gesture keeps the tool and surface it started on. Crossing the cap
// during a rub can never turn that stroke into a reset.
fn drag(s: &mut Bottle, d: &mut Drag, tx: &mut Tx) {
    let point = Point::from_window(d.w, d.h, d.x, d.y);
    if d.cancelled() {
        s.gesture = Gesture::Idle;
        return;
    }
    if d.phase == Phase::Down {
        if point.on_cap() {
            s.gesture = Gesture::Cap;
        } else {
            let tool = if tx.mods().shift {
                Tool::Mend
            } else {
                Tool::Rub
            };
            let last = point.label();
            stroke(&mut s.print.letters, tool, last, last, true);
            s.gesture = Gesture::Brush { tool, last };
        }
        return;
    }
    match s.gesture {
        Gesture::Idle => {}
        Gesture::Cap => {
            if d.dx.hypot(d.dy) > 6. || !point.on_cap() {
                s.gesture = Gesture::Idle;
            } else if d.phase == Phase::Up {
                s.restore();
            }
        }
        Gesture::Brush { tool, last } => {
            let pos = point.label();
            stroke(&mut s.print.letters, tool, last, pos, false);
            s.gesture = Gesture::Brush { tool, last: pos };
        }
    }
    if d.phase == Phase::Up {
        s.gesture = Gesture::Idle;
    }
}

fn view(s: &Bottle, _: &mut Cx<Bottle>) -> El {
    el().key("bottle")
        .w_full()
        .h_full()
        .label("Drag to rub letters. Shift-drag to mend. Click the cap or press R to restore.")
        .cursor(if s.gesture != Gesture::Idle {
            Cursor::Grabbing
        } else {
            Cursor::Grab
        })
        .on_drag(drag)
}

fn keys(s: &mut Bottle, e: &KeyEvent, _: &mut Tx) -> bool {
    let Key::Text(t) = &e.key else { return false };
    match t.to_ascii_lowercase().as_str() {
        "r" => s.restore(),
        "w" => s.print.letters.iter_mut().for_each(Letter::weather),
        _ => return false,
    }
    true
}

fn app() -> App<Bottle> {
    let spec = AppSpec {
        min_size: Some((350., 510.)),
        scenes: &[("fresh", |s: &mut Bottle| {
            s.print.letters.iter_mut().for_each(Letter::clean)
        })],
        ..AppSpec::new("Smudge", (760., 920.), Bottle::new, view)
    };
    App::new(spec)
        .srgb_blend(false)
        .on_key_capture(keys)
        .compositor(render::Scene::default())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run() {
    app().run();
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() -> Result<(), wasm_bindgen::JsValue> {
    app().canvas_id("display").try_run().map_err(Into::into)
}

#[cfg(test)]
mod tests;

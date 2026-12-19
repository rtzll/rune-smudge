//! Artwork in bottle coordinates. The original baseline of every letter is permanent.
use ab_glyph::{Font, FontArc, ScaleFont};
use std::collections::HashMap;
use std::f32::consts::TAU;

pub const ATLAS: usize = 1024;
const EM: f32 = 96.0;

#[derive(Clone, Copy, Default)]
struct Tile {
    uv: [f32; 4],
    center: [f32; 2],
    advance: f32,
}

pub struct Print {
    pub pixels: Vec<u8>,
    pub letters: Vec<Letter>,
}

// Fonts and packing state can be dropped as soon as the print is laid out.
struct Typesetter {
    print: Print,
    tiles: HashMap<(usize, char), Tile>,
    fonts: [FontArc; 2],
    pen: [usize; 3],
}

#[derive(Clone, Copy)]
pub struct Letter {
    pub home: [f32; 2],
    pub pos: [f32; 2],
    pub angle: f32,
    pub size: [f32; 2],
    pub uv: [f32; 4],
    pub seed: f32,
    pub fixed: bool,
    pub wear: f32,
    pub velocity: [f32; 3],
    pub mending: bool,
}

fn fallback() -> FontArc {
    FontArc::try_from_slice(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"))
        .expect("bundled Inter font must be readable")
}

fn face(paths: &[&str]) -> FontArc {
    paths
        .iter()
        .find_map(|path| FontArc::try_from_vec(std::fs::read(path).ok()?).ok())
        .unwrap_or_else(fallback)
}

impl Print {
    pub fn new() -> Self {
        let sans = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf";
        Self::with_fonts([
            face(&[
                "/System/Library/Fonts/Supplemental/DIN Alternate Bold.ttf",
                sans,
                "C:/Windows/Fonts/arialbd.ttf",
            ]),
            face(&[
                "/System/Library/Fonts/Supplemental/Arial Black.ttf",
                sans,
                "C:/Windows/Fonts/ariblk.ttf",
            ]),
        ])
    }

    fn with_fonts(fonts: [FontArc; 2]) -> Self {
        let mut pixels = vec![0; ATLAS * ATLAS];
        // Reserve a single opaque texel for the sun rays and barcode bars.
        pixels[ATLAS + 1] = 255;
        let mut press = Typesetter {
            print: Print {
                pixels,
                letters: Vec::new(),
            },
            tiles: HashMap::new(),
            fonts,
            pen: [8, 2, 0],
        };
        press.artwork();
        press.print
    }
}

impl Typesetter {
    fn tile(&mut self, font: usize, ch: char) -> Tile {
        if let Some(t) = self.tiles.get(&(font, ch)) {
            return *t;
        }
        let scaled = self.fonts[font].as_scaled(EM);
        let glyph = scaled.scaled_glyph(ch);
        let mut tile = Tile {
            advance: scaled.h_advance(glyph.id),
            ..Default::default()
        };
        if let Some(outline) = scaled.outline_glyph(glyph) {
            let b = outline.px_bounds();
            let (w, h) = (b.width() as usize, b.height() as usize);
            let [x, y, row] = &mut self.pen;
            if *x + w + 4 >= ATLAS {
                *x = 2;
                *y += *row + 4;
                *row = 0;
            }
            assert!(
                *y + h + 2 < ATLAS,
                "label exceeds the {ATLAS}px glyph atlas"
            );
            tile.uv = [*x as f32, *y as f32, w as f32, h as f32];
            tile.center = [(b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5];
            outline.draw(|i, j, v| {
                self.print.pixels[(*y + j as usize) * ATLAS + *x + i as usize] = (255.0 * v) as u8
            });
            *x += w + 4;
            *row = (*row).max(h);
        }
        self.tiles.insert((font, ch), tile);
        tile
    }

    fn stamp(&mut self, home: [f32; 2], size: [f32; 2], uv: [f32; 4], rotation: f32, fixed: bool) {
        // Hash the print order so the worn pattern is repeatable across launches.
        let seed = ((self.print.letters.len() as u32 + 11)
            .wrapping_mul(2654435761)
            .rotate_left(9)
            .wrapping_mul(2246822519)
            >> 8) as f32
            / 16777216.0;
        self.print.letters.push(Letter {
            home,
            pos: home,
            angle: rotation,
            size,
            uv,
            seed,
            fixed,
            velocity: [0.; 3],
            wear: 0.,
            mending: false,
        });
    }

    // Fit each line to the label. An asterisk switches between the two print weights.
    fn line(&mut self, x: f32, base: f32, width: f32, height: f32, copy: &str) {
        let mut font = 0;
        let mut run = Vec::new();
        let mut total = 0.;
        for c in copy.chars() {
            if c == '*' {
                font ^= 1;
                continue;
            }
            let tile = self.tile(font, c);
            let cap_height = -2.0 * self.tile(font, 'H').center[1];
            let sy = height / cap_height;
            run.push((tile, total, sy));
            total += (tile.advance + 0.65) * sy;
        }
        let stretch = width / total;
        for (t, offset, sy) in run {
            if t.uv[2] == 0. {
                continue;
            }
            let sx = sy * stretch;
            self.stamp(
                [
                    x + offset * stretch + t.center[0] * sx,
                    base + t.center[1] * sy,
                ],
                [t.uv[2] * sx, t.uv[3] * sy],
                t.uv,
                0.,
                false,
            );
        }
    }

    fn bar(&mut self, x: f32, y: f32, width: f32, height: f32, angle: f32) {
        self.stamp([x, y], [width, height], [1.5, 1.5, 0., 0.], angle, true);
    }

    fn artwork(&mut self) {
        let lines = [
            "*DIRECTIONS FOR USE:* Drag a fingertip across the",
            "label. Shift-drag to mend. Tap the cap to reset.",
            "Spread the letters evenly over the entire surface.",
            "Rub gently in small circles. A little pressure will loosen",
            "the print. Repeated strokes may cause individual",
            "letters to come away from the surface. Reapply after",
            "swimming, perspiring or towelling. Avoid direct contact",
            "with fabrics and hard surfaces. Allow to absorb before",
            "dressing. Keep out of reach of curious hands. Store in",
            "a cool, dry place away from direct sunlight. Exposure",
            "to salt water, warm skin and long afternoons by the",
            "sea may cause the lettering to shift. Small variations",
            "in spacing are normal. Allow the print to settle in",
            "the shade before packing away the bottle.",
        ];
        for (i, line) in lines.iter().enumerate() {
            self.line(
                -218.,
                114. + i as f32 * 22.2,
                if i == lines.len() - 1 { 350. } else { 436. },
                16.8,
                line,
            );
        }
        let contents = [
            "*INGREDIENTS:* Aqua, Glycerin, Alcohol Denat., C12-15 Alkyl",
            "Benzoate, Sodium Stearoyl Glutamate, Coco-Caprylate,",
            "Maris Sal, Tocopherol, Butyrospermum Parkii Butter,",
            "Helianthus Annuus Seed Oil, Cetyl Alcohol, Panthenol,",
            "Sodium Hyaluronate, Aloe Barbadensis Leaf Juice, Silica,",
            "Caprylyl Glycol, Xanthan Gum, Sodium Chloride, Cellulose,",
            "Sodium Citrate, Hydrogenated Rapeseed Oil, Citric Acid,",
            "Maltodextrin, Sodium Hydroxide, Phenoxyethanol,",
            "Limonene, Linalool, Parfum.",
        ];
        for (i, line) in contents.iter().enumerate() {
            self.line(
                -218.,
                445. + i as f32 * 19.5,
                match contents.len() - i {
                    1 => 204.,
                    2 => 380.,
                    _ => 436.,
                },
                14.8,
                line,
            );
        }

        // Silkscreened sun emblem and a separate, abrasion-resistant barcode sticker.
        self.line(4., 655., 208., 46., "200 ml*℮*");
        self.line(51., 708., 166., 33., "*Sun milk*");
        for i in 0..22 {
            let a = TAU * i as f32 / 22.;
            self.bar(23. + a.cos() * 13.7, 692. + a.sin() * 13.7, 16., 2.8, a);
        }
        self.line(4., 735., 208., 13., "Fictional formula  /  No. 001");
        self.line(4., 754., 208., 13., "Sample only  /  Not for sale");
        let mut left = -208.;
        let mut black = true;
        for n in "11132112122212214111132212311111114111312111322311122212221111".bytes() {
            let width = (n - b'0') as f32 * 1.89;
            if black {
                self.bar(left + width * 0.5, 678., width, 80., 0.);
            }
            black = !black;
            left += width;
        }
        self.line(-207., 743., left + 207., 16., "0  0 0 0 0 0 0  0 0 0 0 0 1");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_can_print_the_entire_label_without_system_fonts() {
        let font = face(&[]);
        assert_ne!(font.glyph_id('℮').0, 0);
        let print = Print::with_fonts([font.clone(), font]);
        assert!(print.letters.len() > 1000);
        for letter in print.letters {
            let [x, y, w, h] = letter.uv;
            assert!(x >= 0. && y >= 0. && x + w <= ATLAS as f32 && y + h <= ATLAS as f32);
            assert!(letter.size.iter().all(|n| n.is_finite() && *n > 0.));
            assert!(letter.pos.iter().all(|n| n.is_finite()));
        }
    }
}

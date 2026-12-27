//! The short start animation: the last piece of the icon drops into its gap,
//! the board evaporates in a wave, and its sparks gather into the logo right
//! where the home screen shows it.
//! The layout mirrors `BOARD` and `GAP` in tools/make_icon.py.

use crate::draw::{alpha, Painter, W};
use macroquad::prelude::*;

pub const LENGTH: f32 = 1.85;
/// When the piece touches the board.
pub const LANDING: f32 = 0.68;

const CELL: f32 = 46.0;
const BOARD: [&str; 4] = ["vv.c", "v..c", "v.cc", "vvcc"];
const GAP: [(f32, f32); 4] = [(2.0, 0.0), (1.0, 1.0), (2.0, 1.0), (1.0, 2.0)];
/// Where the letters of the logo are born, in cells.
const BIRTH: [(f32, f32); 6] = [(-0.4, 0.2), (0.4, 1.8), (1.1, 0.8), (1.9, 1.6), (2.6, 0.4), (3.4, 1.4)];
const NAME: &str = "KUBIKO";

/// One letter of the logo.
pub fn letter(p: &Painter, i: usize, at: Vec2, scale: f32) {
    let text = NAME.get(i..i + 1).unwrap_or("");
    p.tile(at.x, at.y, 52.0 * scale, p.theme.blocks[i % 6], 0.0);
    p.text(text, at.x, at.y - 2.0 * scale, 32.0, WHITE, scale, 50.0);
}

/// Where a letter rests on the home screen, gently bobbing.
pub fn home(i: usize, h: f32, age: f32) -> Vec2 {
    let bob = (age * 2.2 + i as f32 * 0.7).sin() * 3.0;
    vec2(W / 2.0 + (i as f32 - 2.5) * 54.0, h * 0.14 + bob)
}

fn part(t: f32, from: f32, length: f32) -> f32 {
    ((t - from) / length).clamp(0.0, 1.0)
}

pub fn draw(p: &Painter, t: f32, age: f32) {
    let h = p.view.h;
    let [left, right, piece] = p.theme.icon;
    // The board gives way a little under the piece.
    let hit = part(t, LANDING, 0.16);
    let nudge = if hit < 1.0 { (hit * std::f32::consts::PI).sin() * 7.0 } else { 0.0 };
    let at = |x: f32, y: f32| vec2(W / 2.0 + (x - 2.0) * CELL, h * 0.42 + (y - 2.0) * CELL + nudge);
    let pop = |delay: f32| {
        let k = part(t, delay, 0.28) - 1.0;
        1.0 + 2.7 * k * k * k + 1.7 * k * k
    };
    // A cell goes when the wave from the middle of the piece reaches it.
    let gone = |x: f32, y: f32| part(t, LANDING + 0.1 + 0.07 * (x - 1.5).hypot(y - 1.0), 0.34);

    let shown = part(t, 0.0, 0.2) * (1.0 - part(t, LANDING + 0.16, 0.3));
    let c = at(0.0, 0.0);
    let (edge, side) = (6.0, 4.0 * CELL);
    p.rrect(Rect::new(c.x - edge, c.y - edge, side + 2.0 * edge, side + 2.0 * edge), 16.0, alpha(p.theme.well, shown));

    // Whitens, floats up and shrinks to nothing.
    let block = |x: f32, y: f32, scale: f32, color: Color, k: f32| {
        let c = at(x + 0.5, y + 0.5) - vec2(0.0, 34.0 * k * k);
        let glow = (k * 1.6).min(1.0);
        let light = |v: f32| v + (1.0 - v) * glow;
        let color = Color::new(light(color.r), light(color.g), light(color.b), 1.0 - k * k);
        p.tile(c.x, c.y, CELL * 0.95 * scale * (1.0 - k * k), color, k * 0.7 * (x - 1.5).signum());
    };
    let cells = BOARD.iter().enumerate().flat_map(|(y, row)| {
        row.bytes().enumerate().filter(|c| c.1 != b'.').map(move |(x, c)| (x as f32, y as f32, c))
    });
    for (x, y, c) in cells.clone() {
        let k = gone(x, y);
        if k < 1.0 {
            block(x, y, pop(0.03 * (x + y)), if c == b'v' { left } else { right }, k);
        }
    }
    // The piece hovers over its gap, then drops into it.
    let fall = part(t, LANDING - 0.2, 0.2);
    let sway = 0.04 * (t * 9.0).sin() * (1.0 - fall);
    let lift = (0.36 + sway) * (1.0 - fall * fall);
    for (x, y) in GAP {
        let k = gone(x, y);
        if k < 1.0 {
            block(x + lift, y + lift, pop(0.22) * (1.0 + lift * 0.28), piece, k);
        }
    }

    // The shock of the landing.
    let ring = part(t, LANDING, 0.5);
    if ring > 0.0 && ring < 1.0 {
        let (mid, r) = (at(2.0, 1.5), 40.0 + 190.0 * (1.0 - (1.0 - ring).powi(3)));
        let spot = |i: usize| {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            mid + vec2(a.cos(), a.sin()) * r
        };
        for i in 0..48 {
            p.line(spot(i), spot(i + 1), 8.0 * (1.0 - ring), alpha(piece, 0.8 * (1.0 - ring)));
        }
    }

    // Sparks: thrown out by every cell, carried up like smoke.
    let sources = cells.map(|(x, y, c)| (x, y, if c == b'v' { left } else { right }));
    for (n, (x, y, color)) in sources.chain(GAP.map(|(x, y)| (x, y, piece))).enumerate() {
        let start = LANDING + 0.18 + 0.07 * (x - 1.5).hypot(y - 1.0);
        for i in 0..5 {
            let k = part(t, start, 0.55 + 0.05 * i as f32);
            if k <= 0.0 || k >= 1.0 {
                continue;
            }
            let a = (n * 5 + i) as f32 * 2.4;
            let far = 22.0 + (n * 37 + i * 53) as f32 % 58.0;
            let way = 1.0 - (1.0 - k) * (1.0 - k);
            let c = at(x + 0.5, y + 0.5) + vec2(a.cos(), a.sin()) * far * way - vec2(0.0, 80.0 * k * k);
            p.tile(c.x, c.y, (6.0 + (n + i) as f32 % 3.0 * 2.5) * (1.0 - k), alpha(color, 1.0 - k * 0.6), a + k * 5.0);
        }
    }

    // The letters are born in the cloud and fly to their places in an arc.
    for (i, (x, y)) in BIRTH.into_iter().enumerate() {
        let k = part(t, LANDING + 0.26 + 0.045 * i as f32, 0.6);
        if k <= 0.0 {
            continue;
        }
        let way = k * k * (3.0 - 2.0 * k);
        let bow = (k * std::f32::consts::PI).sin();
        let c = at(x + 0.5, y + 0.5).lerp(home(i, h, age), way) + vec2((i as f32 - 2.5) * 14.0 * bow, 18.0 * bow);
        letter(p, i, c, (k * 3.0).min(1.0) * (1.0 + 0.16 * bow));
    }
}

//! The little town on the home screen: every cleared line adds one block.
//! A finished town makes place for the next one, always different.

use crate::draw::{alpha, Painter, W};
use crate::game::Rng;
use macroquad::prelude::*;

/// Side of one block, and how many fit across the screen.
const T: f32 = 8.0;
const ACROSS: usize = (W / T) as usize;

/// Drawn from the top down. `w` wall, `v` second wall color, `r` roof, `o` window,
/// `d` door, `g` leaves, `t` trunk, `p` post, `l` light.
const HOUSES: &[&[&str]] = &[
    &["...r...", "..rrr..", ".rrrrr.", "rrrrrrr", ".wowow.", ".wwwww.", ".wowdw."],
    &["......v..", ".rrrrrrr.", "rrrrrrrrr", ".wwwwwww.", ".wowowow.", ".wwwwwww.", ".wowdwow."],
    &["rrrrr", "wowow", "wwwww", "wowow", "wwwww", "wowow", "wwwww", "wwdww"],
    &["rvrvrvr", "wwwwwww", "wooowdw", "wooowdw"],
    &["..r..", ".rrr.", ".wow.", ".www.", "rrrrr", "wwwww", "wowow", "wwwww", "wwdww"],
];
const GREENS: &[&[&str]] = &[
    &[".ggg.", "ggggg", "ggggg", ".ggg.", "..t..", "..t.."],
    &["..g..", ".ggg.", ".ggg.", "ggggg", "ggggg", "..t.."],
    &["l", "p", "p", "p", "p"],
    &["l", "p", "p", "p", "p"],
    &["ggg", "ggg"],
];

#[derive(Clone, Copy)]
struct Block {
    x: usize,
    /// Rows above the ground.
    y: usize,
    kind: u8,
    color: usize,
    /// Part of the row of towers behind.
    back: bool,
}

fn build(town: usize) -> Vec<Block> {
    let mut rng = Rng(0x70_u64 << 32 | (town as u64 * 7919 + 17));
    for _ in 0..4 {
        rng.next();
    }
    let mut front: Vec<Vec<Block>> = Vec::new();
    let raise = |rows: &[&str], x: usize, back: bool, rng: &mut Rng, to: &mut Vec<Vec<Block>>| {
        let (wall, step) = (rng.below(6) as usize, 1 + rng.below(5) as usize);
        let mut blocks = Vec::new();
        for (y, row) in rows.iter().rev().enumerate() {
            for (dx, kind) in row.bytes().enumerate().filter(|c| c.1 != b'.') {
                let color = if matches!(kind, b'r' | b'v') { (wall + step) % 6 } else { wall };
                blocks.push(Block { x: x + dx, y, kind, color, back });
            }
        }
        to.push(blocks);
    };
    let mut x = rng.below(2) as usize;
    let mut last = usize::MAX;
    let mut green = false;
    loop {
        let i = rng.below(5) as usize;
        let rows = if green { GREENS[i] } else { HOUSES[i] };
        if x + rows[0].len() > ACROSS {
            break;
        }
        if green || i != last {
            raise(rows, x, false, &mut rng, &mut front);
            x += rows[0].len() + 1;
            if !green {
                last = i;
            }
            green = !green;
        }
    }
    // Towers behind: windows in a grid.
    let mut towers = Vec::new();
    let mut x = 1 + rng.below(3) as usize;
    loop {
        let (w, h) = (5 + 2 * rng.below(2) as usize, 9 + rng.below(7) as usize);
        if x + w > ACROSS {
            break;
        }
        let rows: Vec<String> = (0..h)
            .map(|y| (0..w).map(|c| if y == 0 { 'r' } else if y % 2 == 0 && c % 2 == 1 { 'o' } else { 'w' }).collect())
            .collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        raise(&rows, x, true, &mut rng, &mut towers);
        x += w + 1 + rng.below(4) as usize;
    }
    // What the houses hide is never built.
    let taken: Vec<(usize, usize)> = front.iter().flatten().map(|b| (b.x, b.y)).collect();
    for tower in &mut towers {
        tower.retain(|b| !taken.contains(&(b.x, b.y)));
    }
    let mix = |list: &mut Vec<Vec<Block>>, rng: &mut Rng| {
        for i in (1..list.len()).rev() {
            list.swap(i, rng.below(i as u32 + 1) as usize);
        }
    };
    mix(&mut front, &mut rng);
    mix(&mut towers, &mut rng);
    // A tower rises once everything in front of it stands: its hidden part is
    // missing, and must not be seen missing.
    let span = |t: &[Block]| {
        let xs = || t.iter().map(|b| b.x);
        (xs().min().unwrap_or(0), xs().max().unwrap_or(0))
    };
    let mut after: Vec<Vec<Block>> = vec![Vec::new(); front.len()];
    for tower in towers {
        let (left, right) = span(&tower);
        let last = front.iter().rposition(|f| span(f).0 <= right && span(f).1 >= left);
        after[last.unwrap_or(0)].extend(tower);
    }
    let mut order = Vec::new();
    for (thing, towers) in front.into_iter().zip(after) {
        order.extend(thing);
        order.extend(towers);
    }
    order
}

pub struct Town {
    /// Blocks in each town known so far.
    sizes: Vec<usize>,
    loaded: (usize, Vec<Block>),
    /// An earlier town the player looks at.
    view: Option<usize>,
}

impl Town {
    pub fn new() -> Town {
        let first = build(0);
        Town { sizes: vec![first.len()], loaded: (0, first), view: None }
    }

    /// The town under construction and the blocks it already has.
    fn current(&mut self, mut bricks: usize) -> (usize, usize) {
        let mut town = 0;
        loop {
            if town == self.sizes.len() {
                self.sizes.push(build(town).len());
            }
            if bricks < self.sizes[town] {
                return (town, bricks);
            }
            bricks -= self.sizes[town];
            town += 1;
        }
    }

    /// Goes through the finished towns.
    pub fn next(&mut self, bricks: u32) {
        let (last, _) = self.current(bricks as usize);
        let shown = self.view.unwrap_or(last).min(last);
        self.view = Some((shown + 1) % (last + 1)).filter(|&t| t != last);
    }

    pub fn reset_view(&mut self) {
        self.view = None;
    }

    /// `fresh` blocks fall into place as `age` goes by. With `rise` the whole
    /// town grows out of the ground first, from left to right.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, pa: &Painter, ground: f32, bricks: u32, fresh: u32, hour: u32, age: f32, rise: bool) {
        let (last, built) = self.current(bricks as usize);
        let town = self.view.unwrap_or(last).min(last);
        let (built, fresh) = if town == last { (built, (fresh as usize).min(built)) } else { (usize::MAX, 0) };
        if self.loaded.0 != town {
            self.loaded = (town, build(town));
        }
        let th = pa.theme;
        let mix = |a: Color, b: Color, k: f32| {
            Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, 1.0)
        };
        // Share of lit windows, in tenths.
        let lit = match hour {
            17 => 2,
            18 => 5,
            19..=22 => 8,
            23 | 0 => 5,
            1..=5 => 2,
            6 => 3,
            _ => 0,
        };
        let evening = lit > 0;
        let glow = Color::new(1.0, 0.84, 0.42, 1.0);
        let blocks = &self.loaded.1;
        let count = built.min(blocks.len());
        let pace = (1.6 / fresh.max(1) as f32).min(0.09);
        for back in [true, false] {
            for (i, b) in blocks[..count].iter().enumerate().filter(|(_, b)| b.back == back) {
                let late = (i + fresh).saturating_sub(count);
                let k = if i + fresh >= count { ((age - 0.45 - late as f32 * pace) / 0.35).clamp(0.0, 1.0) } else { 1.0 };
                let up = if rise { ((age - 0.012 * b.x as f32 - 0.02 * b.y as f32) / 0.22).clamp(0.0, 1.0) } else { 1.0 };
                let k = k * up;
                if k <= 0.0 {
                    continue;
                }
                let x = (b.x as f32 + 0.5) * T;
                let y = ground - (b.y as f32 + 0.5) * T - if up < 1.0 { 0.0 } else { (1.0 - k) * (1.0 - k) * 90.0 };
                let seed = b.x * 31 + b.y * 17 + town * 7;
                let on = (seed * 2654435761 >> 7) % 10 < lit;
                let color = match b.kind {
                    b'o' if on => glow,
                    b'o' if evening => mix(th.blocks[b.color], th.bg_top, 0.75),
                    b'o' => mix(th.blocks[b.color], WHITE, 0.7),
                    b'd' => mix(th.blocks[b.color], th.bg_top, 0.6),
                    b'g' => th.blocks[2],
                    b't' | b'p' => mix(th.muted, th.bg_top, 0.35),
                    b'l' => if evening { glow } else { mix(th.muted, WHITE, 0.4) },
                    _ => th.blocks[b.color],
                };
                let color = if b.back && !(b.kind == b'o' && on) { mix(color, th.bg_bottom, 0.5) } else { color };
                if b.kind == b'l' && evening {
                    for r in [16.0, 10.0] {
                        pa.circle(x, y, r, alpha(glow, 0.13 * k));
                    }
                }
                pa.tile(x, y, T * 1.02 * up, alpha(color, k), 0.0);
            }
        }
        let road = if rise { (age / 0.4).min(1.0) } else { 1.0 };
        pa.rrect(Rect::new(W / 2.0 * (1.0 - road), ground, W * road, 7.0), 3.5, th.panel);
        if last > 0 {
            // One dot for each town, the shown one brighter.
            let dots = (last + 1).min(12);
            for i in 0..dots {
                let here = i == town.min(dots - 1);
                let x = W / 2.0 + (i as f32 - (dots as f32 - 1.0) / 2.0) * 12.0;
                pa.circle(x, ground + 16.0, 3.0, if here { th.gold } else { th.panel });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn towns_differ_and_grow_block_by_block() {
        let mut town = Town::new();
        for i in 0..30 {
            let blocks = build(i);
            assert!((250..900).contains(&blocks.len()), "{}", blocks.len());
            assert!(blocks.iter().all(|b| b.x < ACROSS && b.y < 17));
            // Nothing hangs in the air: something is below every block.
            for (n, b) in blocks.iter().enumerate().filter(|(_, b)| b.y > 0) {
                let below = blocks[..n].iter().any(|o| o.y + 1 == b.y && o.x.abs_diff(b.x) <= 4);
                assert!(below, "town {i}, block {n}");
                if b.back {
                    assert!(blocks[..n].iter().any(|o| o.y + 1 == b.y && o.x == b.x), "town {i}, tower block {n}");
                }
            }
        }
        let first = town.sizes[0];
        assert_eq!(town.current(first - 1), (0, first - 1));
        assert_eq!(town.current(first), (1, 0));
        assert_eq!(town.current(first + 5), (1, 5));
        println!("first town: {first} blocks");
    }
}

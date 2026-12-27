//! Dealing for the 10×10 board. Here a game can be lost, but never through the
//! deal: every piece fits at once and the three can all be played in some order.

use crate::game::{Rng, FAMILY, SHAPES};
use std::sync::OnceLock;

pub const SIDE: usize = 10;
/// Occupancy: bit `y * 10 + x`.
pub type Wide = u128;
const ROW: Wide = (1 << SIDE) - 1;

/// Trays to choose from: more make the game kinder.
const CHOICE: usize = 5;
const TRIES: usize = 60;
/// Positions looked at before a tray counts as unplayable.
const PATIENCE: u32 = 20_000;

fn column() -> Wide {
    (0..SIDE).fold(0, |m, y| m | 1 << (y * SIDE))
}

fn placements(shape: usize) -> &'static [Wide] {
    static ALL: OnceLock<Vec<Vec<Wide>>> = OnceLock::new();
    &ALL.get_or_init(|| {
        let at = |cells: &[(u8, u8)], x: usize, y: usize| {
            cells.iter().try_fold(0, |m: Wide, &(dx, dy)| {
                let (cx, cy) = (x + dx as usize, y + dy as usize);
                (cx < SIDE && cy < SIDE).then(|| m | 1 << (cy * SIDE + cx))
            })
        };
        SHAPES.iter().map(|s| (0..SIDE * SIDE).filter_map(|i| at(s, i % SIDE, i / SIDE)).collect()).collect()
    })[shape]
}

/// The board without its full lines, and how many there were.
fn clear(m: Wide) -> (Wide, u32) {
    let column = column();
    let (mut gone, mut lines) = (0, 0);
    for i in 0..SIDE {
        for line in [ROW << (i * SIDE), column << i] {
            if m & line == line {
                gone |= line;
                lines += 1;
            }
        }
    }
    (m & !gone, lines)
}

/// True if the shapes can all be placed in some order.
fn playable(m: Wide, shapes: &[usize], patience: &mut u32) -> bool {
    let Some(last) = shapes.len().checked_sub(1) else { return true };
    let mut rest = [0; 3];
    (0..=last).any(|i| {
        rest[..=last].copy_from_slice(shapes);
        rest.swap(i, last);
        let shape = rest[last];
        placements(shape).iter().filter(|&&p| p & m == 0).any(|&p| {
            *patience = patience.saturating_sub(1);
            *patience > 0 && playable(clear(m | p).0, &rest[..last], patience)
        })
    })
}

fn fits(m: Wide, shape: usize) -> bool {
    placements(shape).iter().any(|p| p & m == 0)
}

pub fn fair(m: Wide, shapes: &[usize]) -> bool {
    shapes.iter().all(|&s| fits(m, s)) && playable(m, shapes, &mut PATIENCE.clone())
}

fn most_lines(m: Wide, shape: usize) -> u32 {
    placements(shape).iter().filter(|&&p| p & m == 0).map(|&p| clear(m | p).1).max().unwrap_or(0)
}

pub fn choose(m: Wide, recent: &[usize], rng: &mut Rng) -> [usize; 3] {
    let mut best: Option<(u32, [usize; 3])> = None;
    let mut found = 0;
    for _ in 0..TRIES {
        let tray = [0; 3].map(|_| 1 + rng.below(SHAPES.len() as u32 - 1) as usize);
        let [a, b, c] = tray.map(|s| FAMILY[s]);
        if a == b || a == c || b == c || !fair(m, &tray) {
            continue;
        }
        // Large pieces and visible clears are welcome, recent shapes are not.
        let lines = tray.iter().map(|&s| most_lines(m, s)).max().unwrap_or(0);
        let cells: usize = tray.iter().map(|&s| SHAPES[s].len()).sum();
        let new = tray.iter().filter(|s| !recent.contains(s)).count();
        let worth = 14 * lines * lines + 2 * cells as u32 + 5 * new as u32 + rng.below(20);
        if best.is_none_or(|b| worth > b.0) {
            best = Some((worth, tray));
        }
        found += 1;
        if found == CHOICE {
            break;
        }
    }
    if let Some((_, tray)) = best {
        return tray;
    }
    // A crowded board: the smallest shapes that can still be played. Every row
    // has a free cell, so three single cells always can.
    let mut order: Vec<usize> = (1..SHAPES.len()).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, rng.below(i as u32 + 1) as usize);
    }
    order.sort_by_key(|&s| SHAPES[s].len());
    let mut tray = [0; 3];
    let mut chosen = 0;
    for shape in order {
        let mut trial = tray;
        trial[chosen] = shape;
        if fair(m, &trial) {
            tray = trial;
            chosen += 1;
            if chosen == 3 {
                break;
            }
        }
    }
    tray
}

//! The way of the armoured train: from the enemy's base through the mountains to the airfield, wherever it is least steep,
//! on banks, on bridges and never under water.

use crate::World;
use crate::land::height;
use crate::math::*;
use crate::places::*;
use crate::town;
use crate::war::{RAILS, STEP};

/// The map in squares of this many metres, so many to a side.
const N: usize = 320;
const CELL: f32 = 140.0;
/// It climbs no more than this for each metre.
const STEEP: f32 = 0.032;
/// So many steps of the way are kept.
const KEPT: usize = 440;

fn spot(k: usize) -> (f32, f32) {
    (((k % N) as f32 - N as f32 * 0.5) * CELL, ((k / N) as f32 - N as f32 * 0.5) * CELL)
}
fn at(x: f32, z: f32) -> usize {
    let i = |a: f32| ((a / CELL + N as f32 * 0.5).round() as i32).clamp(1, N as i32 - 2) as usize;
    i(z) * N + i(x)
}
/// Finds the way and lays it out in steps of equal length. Gives how long it is.
pub fn lay(w: &mut World) -> f32 {
    let World { bench, land, town, game, .. } = w;
    let s = &mut bench.sort;
    let (a, b) = (PLACES[BASE], PLACES[HOME]);
    // It ends short of the runway.
    let (from, to) = (at(a.x * 1000.0 + 700.0, a.z * 1000.0), at(b.x * 1000.0 - 1500.0, b.z * 1000.0 - 1300.0));
    for k in 0..N * N {
        let (x, z) = spot(k);
        let h = height(land, x, z);
        let mut much = 1.0;
        if h < 6.0 {
            much += 9.0;
        }
        if town.below(v3(x, 3000.0, z)) > h + 3.0 || abs(x - 1600.0) < 4300.0 && abs(z - 12_000.0) < 3700.0 {
            much += 14.0;
        }
        // Cost so far, height and how much it costs to go here; and where it is in the heap.
        s.lo[k] = v3(1e12, h, much);
        s.hi[k].x = -1.0;
        s.other[k] = 0;
    }
    let mut n = 0usize;
    let up = |s: &mut crate::mesh::Sorter, mut i: usize| {
        while i > 0 {
            let p = (i - 1) / 2;
            let (x, y) = (s.order[i], s.order[p]);
            if s.lo[y as usize].x <= s.lo[x as usize].x {
                break;
            }
            (s.order[i], s.order[p]) = (y, x);
            (s.hi[y as usize].x, s.hi[x as usize].x) = (i as f32, p as f32);
            i = p;
        }
    };
    s.lo[from].x = 0.0;
    (s.order[0], s.hi[from].x) = (from as u32, 0.0);
    n += 1;
    while n > 0 {
        let k = s.order[0] as usize;
        n -= 1;
        let last = s.order[n];
        s.order[0] = last;
        s.hi[last as usize].x = 0.0;
        s.hi[k].x = -2.0;
        let mut i = 0;
        loop {
            let mut c = 2 * i + 1;
            if c >= n {
                break;
            }
            if c + 1 < n && s.lo[s.order[c + 1] as usize].x < s.lo[s.order[c] as usize].x {
                c += 1;
            }
            let (x, y) = (s.order[i], s.order[c]);
            if s.lo[x as usize].x <= s.lo[y as usize].x {
                break;
            }
            (s.order[i], s.order[c]) = (y, x);
            (s.hi[y as usize].x, s.hi[x as usize].x) = (i as f32, c as f32);
            i = c;
        }
        if k == to {
            break;
        }
        let (x, z) = ((k % N) as i32, (k / N) as i32);
        for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (1, -2), (-1, 2), (-1, -2)] {
            let (i, j) = (x + dx, z + dz);
            if i < 2 || j < 2 || i > N as i32 - 3 || j > N as i32 - 3 {
                continue;
            }
            let q = (j * N as i32 + i) as usize;
            if s.hi[q].x == -2.0 {
                continue;
            }
            let d = CELL * ((dx * dx + dz * dz) as f32).sqrt();
            let tilt = (s.lo[q].y - s.lo[k].y) / (d * STEEP);
            let cost = s.lo[k].x + d * s.lo[q].z * (1.0 + 2.5 * tilt * tilt);
            if cost < s.lo[q].x {
                s.lo[q].x = cost;
                s.other[q] = k as u32;
                if s.hi[q].x < 0.0 {
                    (s.order[n], s.hi[q].x) = (q as u32, n as f32);
                    n += 1;
                }
                let i = s.hi[q].x as usize;
                up(s, i);
            }
        }
    }
    // Back from the end, into the room where the heap was.
    let (rail, count) = (&mut game.war.rail, &mut game.war.nrail);
    let mut m = 0;
    let mut k = to;
    while m < 4000 {
        let (x, z) = spot(k);
        s.hi[m] = v3(x, 0.0, z);
        m += 1;
        if k == from {
            break;
        }
        k = s.other[k] as usize;
    }
    for i in 0..m / 2 {
        s.hi.swap(i, m - 1 - i);
    }
    // Corners become curves.
    for _ in 0..4 {
        let mut was = s.hi[0];
        for i in 1..m.max(2) - 1 {
            let now = s.hi[i];
            s.hi[i] = (was + now * 2.0 + s.hi[i + 1]) * 0.25;
            was = now;
        }
    }
    let (mut c, mut rest) = (0usize, 0.0f32);
    rail[0] = s.hi[0];
    c += 1;
    for i in 1..m {
        let (p, q) = (s.hi[i - 1], s.hi[i]);
        let l = (q - p).len();
        let mut t = STEP - rest;
        while t <= l && c < RAILS {
            rail[c] = mix3(p, q, t / l);
            c += 1;
            t += STEP;
        }
        rest = l - (t - STEP);
    }
    // Only the last part of it is used: down from the mountains and through the plain.
    if c > KEPT {
        for i in 0..KEPT {
            rail[i] = rail[c - KEPT + i];
        }
        c = KEPT;
    }
    for _ in 0..220 {
        let mut was = rail[0];
        for i in 1..c - 1 {
            let now = rail[i];
            rail[i] = (was + now * 2.0 + rail[i + 1]) * 0.25;
            was = now;
        }
    }
    *count = c;
    // As high as the ground everywhere, and nowhere too steep. Then the dents are smoothed away.
    for q in rail[..c].iter_mut() {
        q.y = max(height(land, q.x, q.z), 5.0) + 2.5;
    }
    let most = STEEP * STEP;
    // Between the least that stays above everything and the most that stays below: valleys are bridged and ridges cut.
    for i in 0..c {
        s.hi[i] = v3(rail[i].y, rail[i].y, 0.0);
    }
    for i in 1..c {
        s.hi[i] = v3(max(s.hi[i].x, s.hi[i - 1].x - most), min(s.hi[i].y, s.hi[i - 1].y + most), 0.0);
    }
    for i in (0..c - 1).rev() {
        s.hi[i] = v3(max(s.hi[i].x, s.hi[i + 1].x - most), min(s.hi[i].y, s.hi[i + 1].y + most), 0.0);
    }
    for i in 0..c {
        rail[i].y = mix(s.hi[i].y, s.hi[i].x, 0.62);
    }
    for _ in 0..12 {
        for i in 1..c - 1 {
            let y = (rail[i - 1].y + rail[i + 1].y) * 0.5;
            rail[i].y = mix(rail[i].y, y, 0.7);
        }
    }
    let _ = town::ORIGIN;
    c as f32 * STEP
}

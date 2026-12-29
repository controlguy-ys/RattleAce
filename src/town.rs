//! The city: its streets, houses, bridges and trees. Everything solid is also kept as a box, so that aircraft,
//! missiles and bullets can run into it and nobody sees through it.

use crate::land::{Land, height};
use crate::math::*;
use crate::mesh::*;
use crate::places::*;
use crate::spots::{self, Spots};

/// The first street to the west and to the north, and how many blocks there are.
pub const WEST: i32 = -21;
pub const NORTH: i32 = 65;
pub const NX: usize = 67;
pub const NZ: usize = 58;
const MOST: usize = 30_000;
/// Above this there is nothing.
pub const ROOF: f32 = 1240.0;
/// Heights over the streets at which cars fly.
pub const LANES: [f32; 4] = [74.0, 138.0, 232.0, 360.0];
/// The city is built in this many parts, each a mesh of its own.
pub const PARTS: usize = 8;
pub const MESH: usize = 100;
/// The ground on which the city stands.
pub const LEVEL: f32 = 14.0;
pub const BLOCK_M: f32 = BLOCK;
/// What the meshes count from, so that their numbers stay small.
pub const ORIGIN: V3 = V3 { x: 1600.0, y: 0.0, z: 12000.0 };
/// The tower in the middle of everything.
pub const TOWER: V3 = V3 { x: 1088.0, y: 14.0, z: 11968.0 };

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Block {
    pub lo: V3,
    pub hi: V3,
}
/// A house of a real town, as a box that is turned: its middle, half its size, which way it lies, from where to where it
/// reaches, and a number of its own.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Plot {
    pub x: f32,
    pub z: f32,
    pub hx: f32,
    pub hz: f32,
    pub c: f32,
    pub s: f32,
    pub lo: f32,
    pub hi: f32,
}
pub const PLOTS: usize = 24_000;
/// How far the houses of a real town reach from the middle, in metres, and the cells they are looked up in.
pub const REACH: f32 = 7168.0;
const SIDE: usize = 62;
#[repr(C)]
pub struct Town {
    pub plots: [Plot; PLOTS],
    pub nplots: usize,
    refs: [u32; 90_000],
    pub real: bool,
    /// The middle of each part, and how high the highest roof is.
    pub mids: [V3; PARTS],
    top: f32,
    /// For each cell between streets: its first box, how many, and how high the highest reaches.
    cells: [(u32, u32, f32); NX * NZ],
    boxes: [Block; MOST],
    n: usize,
    /// Boxes of bridges and walkways, which reach over several cells.
    spans: [Block; 2600],
    nspans: usize,
    /// Tips of the highest towers, for their lights.
    pub tips: [V3; 96],
    pub ntips: usize,
    /// Everything that stands elsewhere.
    pub out: Spots,
}

/// How far from the middle of street `k` houses begin, and how wide its road is to each side.
pub fn setback(k: i32) -> f32 {
    if k & 7 == 0 { 50.0 } else if k & 3 == 0 { 32.0 } else { 10.0 }
}
pub fn road(k: i32) -> f32 {
    if k & 7 == 0 { 24.0 } else if k & 3 == 0 { 15.0 } else { 5.5 }
}
/// The middle of the river at `x`, in metres, and how much longer its slant makes the way across.
pub fn stream(x: f32) -> (f32, f32) {
    let (a, b) = bends(x * 0.001);
    let (m, s) = river(sin(a), sin(b), cos(a), cos(b));
    (m * 1000.0, (1.0 + s * s).sqrt())
}
/// How far a place is from the river's edge, less than nothing on the water.
pub fn shore(x: f32, z: f32) -> f32 {
    let (m, k) = stream(x);
    abs(z - m) / k - RIVER
}
/// Which boulevards cross the river, and how high the bridges are.
pub fn bridge(k: i32) -> bool {
    k & 7 == 0 && k >= -16 && k <= 40
}
pub const DECK: f32 = 40.0;
const RAMP: f32 = 270.0;
/// The height of the road on a bridge.
pub fn deck(x: f32, z: f32) -> f32 {
    let (m, k) = stream(x);
    let over = abs(z - m) - (RIVER * k + 14.0);
    let t = 1.0 - smooth(0.0, RAMP, max(over, 0.0));
    LEVEL + 0.45 + (DECK - LEVEL) * t
}
/// How much of a city centre there is: one in the middle of it.
fn centre(x: f32, z: f32) -> f32 {
    let far = |a: f32, b: f32| ((x - a) * (x - a) + (z - b) * (z - b)).sqrt();
    max(max(exp_neg(max(far(1100.0, 11350.0) - 420.0, 0.0) / 560.0), 0.86 * exp_neg(max(far(2950.0, 13250.0) - 300.0, 0.0) / 430.0)), 0.66 * exp_neg(max(far(-900.0, 13300.0) - 160.0, 0.0) / 330.0))
}

impl Town {
    // ------------------------------------------------------------ asking
    fn cell(&self, x: f32, z: f32) -> Option<usize> {
        if self.real {
            let k = SIDE as f32 / (2.0 * REACH);
            let (i, j) = (((x + REACH) * k).floor() as i32, ((z + REACH) * k).floor() as i32);
            return if i < 0 || j < 0 || i >= SIDE as i32 || j >= SIDE as i32 { None } else { Some(j as usize * SIDE + i as usize) };
        }
        let (i, j) = ((x / BLOCK).floor() as i32 - WEST, (z / BLOCK).floor() as i32 - NORTH);
        if i < 0 || j < 0 || i >= NX as i32 || j >= NZ as i32 { None } else { Some(j as usize * NX + i as usize) }
    }
    fn within(&self, at: usize, p: V3, r: f32) -> bool {
        let (first, n, top) = self.cells[at];
        if p.y > top + r {
            return false;
        }
        if self.real {
            return self.refs[first as usize..(first + n) as usize].iter().any(|k| {
                let q = &self.plots[*k as usize];
                let (x, z) = (p.x - q.x, p.z - q.z);
                p.y < q.hi + r && p.y > q.lo - r && abs(x * q.c + z * q.s) < q.hx + r && abs(z * q.c - x * q.s) < q.hz + r
            });
        }
        for k in first..first + n {
            let q = &self.boxes[k as usize];
            if p.y < q.hi.y + r && p.y > q.lo.y - r && p.x < q.hi.x + r && p.x > q.lo.x - r && p.z < q.hi.z + r && p.z > q.lo.z - r {
                return true;
            }
        }
        false
    }
    /// Whether something stands within `r` of `p`.
    pub fn hits(&self, p: V3, r: f32) -> bool {
        if self.out.hits(p, r) {
            return true;
        }
        if p.y > self.top + r {
            return false;
        }
        let mut last = usize::MAX;
        for (a, b) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
            if let Some(k) = self.cell(p.x + a, p.z + b) {
                if k != last && self.within(k, p, r) {
                    return true;
                }
                last = k;
            }
        }
        false
    }
    /// The highest roof or road under a point, or far below when there is none.
    pub fn roof(&self, p: V3) -> f32 {
        let mut top = -1e9;
        if let Some(k) = self.cell(p.x, p.z) {
            let (first, n, _) = self.cells[k];
            if self.real {
                for k in &self.refs[first as usize..(first + n) as usize] {
                    let q = &self.plots[*k as usize];
                    let (x, z) = (p.x - q.x, p.z - q.z);
                    if q.lo < p.y && abs(x * q.c + z * q.s) < q.hx && abs(z * q.c - x * q.s) < q.hz {
                        top = max(top, q.hi);
                    }
                }
                return top;
            }
            for k in first..first + n {
                let q = &self.boxes[k as usize];
                if q.lo.y < p.y && p.x < q.hi.x && p.x > q.lo.x && p.z < q.hi.z && p.z > q.lo.z {
                    top = max(top, q.hi.y);
                }
            }
        }
        top
    }
    /// The highest roof under a place that is not inside a house, or nothing.
    pub fn below(&self, p: V3) -> f32 {
        let y = self.roof(p);
        if y < p.y { max(y, 0.0) } else { 0.0 }
    }
    /// After how many seconds a path runs into a house, if it does within `most`.
    pub fn meets(&self, p: V3, v: V3, a: V3, most: f32, r: f32) -> f32 {
        // Not more than twenty metres from one look to the next.
        let step = 20.0 / max(v.len(), 60.0);
        let n = (most / step) as i32;
        for k in 1..=n {
            let t = step * k as f32;
            if self.hits(p + v * t + a * (0.5 * t * t), r) {
                return t;
            }
        }
        1e9
    }
    /// The best way out of the houses, how good it is, at least one when it ends in the open sky, and for how many
    /// seconds it is free. Every way is a turn
    /// to some side that lasts a while, and then a climb, so that none of them ends before another wall. `now` is where
    /// the lift points, `strong` how hard one can turn, `low` tells the height under a place that one may not go below, and `keep` the way already taken. With `care` it
    /// reckons with a slow roll, a weak pull and wide walls.
    pub fn way_out(&self, p: V3, v: V3, now: V3, strong: f32, low: impl Fn(V3) -> f32, keep: V3, care: f32) -> (V3, f32, f32) {
        let (strong, room) = (strong * (1.0 - 0.24 * care), 8.0 + 5.0 * care);
        let speed = max(v.len(), 80.0);
        let right = v.cross(UP).norm();
        let side = |k: f32, u: f32| (right * k + UP * u).norm();
        let step = 24.0 / speed;
        let mut best = (-1.0, UP, 0.0);
        for (n, d) in [UP, side(1.0, 0.15), side(-1.0, 0.15), side(1.0, 0.9), side(-1.0, 0.9)].iter().enumerate() {
            let lag = 0.18 + 0.26 * care + 0.30 * atan2(now.cross(*d).len(), now.dot(*d));
            for hold in [0.3f32, 0.8, 1.5, 2.5] {
                let (mut q, mut w) = (p, v * (1.0 / speed));
                let (up, long) = (lag + if n == 0 { 0.0 } else { hold + 0.35 }, lag + hold + 4.6);
                let mut t = 0.0;
                let mut safe = true;
                while t < long {
                    t += step;
                    // First it rolls, then it turns, rolls back and climbs.
                    let to = if t < lag { ZERO } else if t < lag + hold && n > 0 { *d } else if t < up { ZERO } else { UP };
                    let to = to - w * w.dot(to);
                    let l = to.len();
                    if l > 0.45 {
                        w = (w + to * (strong * step / (speed * l))).norm();
                    }
                    q = q + w * (speed * step);
                    if q.y > 3000.0 {
                        break;
                    }
                    if q.y < low(q) + 7.0 * care || self.hits(q, room) {
                        safe = false;
                        break;
                    }
                }
                // Straight up is the surest; a way already taken is better than another that is as good.
                let free = if !safe { 0.95 * t / long } else if n == 0 { 2.0 } else { 1.5 - 0.1 * hold } + 0.15 * d.dot(keep);
                if free > best.0 {
                    best = (free, *d, if safe { 1e9 } else { t });
                }
                if n == 0 {
                    break;
                }
            }
        }
        (best.1, best.0, best.2)
    }
    /// Whether one can see from `a` to `b`.
    pub fn clear(&self, a: V3, b: V3) -> bool {
        let d = b - a;
        let n = (d.len() / 18.0) as i32 + 1;
        for k in 1..n {
            if self.hits(a + d * (k as f32 / n as f32), 0.0) {
                return false;
            }
        }
        true
    }

    /// What wheels stand on: the land, the tunnel's floor, or the deck of the carrier.
    pub fn stand(&self, land: &Land, p: V3) -> f32 {
        let y = crate::land::under(land, p);
        if !self.real && spots::deck(p).is_some() { max(y, spots::DECK.0) } else { y }
    }

    // ------------------------------------------------------------ building
    fn solid(&mut self, lo: V3, hi: V3) {
        if self.n < MOST {
            self.boxes[self.n] = Block { lo, hi };
            self.n += 1;
        }
    }
    fn span(&mut self, lo: V3, hi: V3) {
        if self.nspans < 2600 {
            self.spans[self.nspans] = Block { lo, hi };
            self.nspans += 1;
        }
    }
    /// Walls and a roof between two corners, and the box that goes with them.
    fn house(&mut self, b: &mut Bench, lo: V3, hi: V3) {
        self.solid(lo, hi);
        walls(b, lo, hi);
    }
    /// What stands on a roof.
    fn plant(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3) {
        b.ink(mat::STONE, 0x8a8c8c);
        let (w, d) = (hi.x - lo.x, hi.z - lo.z);
        let (x, z) = (lo.x + w * r.range(0.2, 0.55), lo.z + d * r.range(0.2, 0.55));
        walls(b, v3(x, hi.y, z), v3(x + w * 0.22 + 1.5, hi.y + r.range(2.2, 4.0), z + d * 0.22 + 1.5));
    }
    /// A sign that sticks out from a wall over the street, or lies on it. `u` runs along it and `v` up.
    fn sign(&mut self, b: &mut Bench, r: &mut Rng, p: V3, u: V3, v: V3) {
        b.ink(mat::SIGN, r.next() & 0xffffff | 1);
        b.flat(p, p + u, p + u + v, p + v);
    }
    /// Signs on the walls of a house that look at a wide street.
    fn signs(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3, much: f32) {
        let high = hi.y - LEVEL;
        for side in 0..4 {
            if r.f() > much {
                continue;
            }
            let (long, x, z) = if side < 2 { (hi.z - lo.z, if side == 0 { hi.x } else { lo.x }, lo.z) } else { (hi.x - lo.x, lo.x, if side == 2 { hi.z } else { lo.z }) };
            let along = if side < 2 { v3(0.0, 0.0, 1.0) } else { v3(1.0, 0.0, 0.0) };
            let out = [v3(1.0, 0.0, 0.0), v3(-1.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.0, 0.0, -1.0)][side as usize];
            let foot = v3(x, LEVEL, z);
            if r.f() < 0.6 {
                // A blade over the pavement.
                let h = min(r.range(9.0, 34.0), high * 0.5);
                let y = r.range(7.0, max(high * 0.6 - h, 8.0));
                let p = foot + along * (long * r.range(0.08, 0.92)) + UP * y + out * 0.6;
                let wide = r.range(3.0, 5.5);
                self.sign(b, r, p, out * wide, UP * h);
            }
            if r.f() < 0.5 && long > 12.0 {
                // A screen on the wall.
                let w = long * r.range(0.35, 0.8);
                let h = min(w * if high > 150.0 && r.f() < 0.6 { r.range(1.6, 3.6) } else { r.range(0.4, 1.7) }, high * 0.45);
                let y = r.range(10.0, max(high * 0.72 - h, 11.0));
                let p = foot + along * ((long - w) * r.f()) + UP * y + out * 0.8;
                // Seen from outside, its left end comes first.
                if (along.cross(UP)).dot(out) > 0.0 {
                    self.sign(b, r, p, along * w, UP * h);
                } else {
                    self.sign(b, r, p + along * w, -along * w, UP * h);
                }
            }
        }
    }
    /// A tower that grows narrower in steps, with a hall at its foot.
    fn tower(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3, high: f32) {
        const DARK: [u32; 6] = [0x2c3b4a, 0x26323c, 0x3a4652, 0x31303e, 0x243a40, 0x3c3630];
        let glassy = r.f() < 0.66;
        let hall = LEVEL + r.range(16.0, 38.0);
        b.ink(mat::HOUSE, DARK[(r.next() % 6) as usize]);
        self.house(b, v3(lo.x, LEVEL - 6.0, lo.z), v3(hi.x, hall, hi.z));
        self.signs(b, r, lo, v3(hi.x, hall, hi.z), 0.55);
        let (cx, cz) = ((lo.x + hi.x) * 0.5, (lo.z + hi.z) * 0.5);
        let ink = DARK[(r.next() % 6) as usize] ^ r.next() & 0x030303;
        let m = if glassy { mat::TOWER } else { mat::HOUSE };
        let (mut w, mut d) = ((hi.x - lo.x) * r.range(0.36, 0.48), (hi.z - lo.z) * r.range(0.36, 0.48));
        let most = 24.0 + high * 0.022;
        (w, d) = (min(w, most), min(d, most));
        let mut y = hall;
        let top = LEVEL + high;
        if glassy && r.f() < 0.20 {
            // A round one, with rings.
            let q = min(w, d) * 1.1;
            b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(cx, 0.0, cz) - ORIGIN });
            b.ink(m, ink);
            b.lathe(&[(q, y), (q, top - high * 0.10), (q * 0.82, top - high * 0.05), (q * 0.70, top)], 20, false);
            b.ink(mat::STONE, 0x2f3336);
            b.lathe(&[(q * 0.70, top), (0.0, top + 0.4)], 20, true);
            let n = 2 + (r.f() * 3.0) as i32;
            for k in 0..n {
                let e = mix(y, top - high * 0.12, (k as f32 + r.range(0.3, 0.7)) / n as f32);
                b.ink(mat::SIGN, r.next() & 0xffffff | 1);
                b.lathe(&[(q + 1.6, e), (q + 1.6, e + 2.4)], 20, true);
            }
            home(b);
            self.solid(v3(cx - q * 0.86, y, cz - q * 0.86), v3(cx + q * 0.86, top, cz + q * 0.86));
        } else {
            let steps = 2 + (r.f() * 3.0) as i32;
            for k in 0..steps {
                let to = if k == steps - 1 { top } else { y + (top - y) * r.range(0.36, 0.62) };
                b.ink(m, ink);
                let (a, e) = (v3(cx - w, y, cz - d), v3(cx + w, to, cz + d));
                self.house(b, a, e);
                if k == 0 {
                    self.signs(b, r, a, e, 0.9);
                    self.signs(b, r, a, e, 0.6);
                }
                // What is taken away on one side makes the outline uneven.
                (cx_shift(&mut w, r), cx_shift(&mut d, r));
                y = to;
            }
            let (lo, hi) = (v3(cx - w, LEVEL, cz - d), v3(cx + w, y, cz + d));
            self.plant(b, r, lo, hi);
        }
        if high > 300.0 {
            let mast = top + high * r.range(0.06, 0.13);
            b.ink(mat::METAL, 0x5a5e62);
            b.rod(v3(cx, top, cz), v3(cx, mast, cz), 1.1, 0.25, 4);
            if self.ntips < 96 {
                self.tips[self.ntips] = v3(cx, mast + 1.0, cz);
                self.ntips += 1;
            }
        }
    }
    /// A covered way from one tower to the next, high over a small street.
    fn walkway(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3) {
        b.ink(mat::HOUSE, 0x2a3038);
        self.span(lo, hi);
        slab(b, lo, hi);
        // A line of light along its lower edge.
        b.ink(mat::SIGN, r.next() & 0xfffff0);
        let e = 0.15;
        if hi.x - lo.x > hi.z - lo.z {
            for z in [lo.z - e, hi.z + e] {
                b.flat(v3(lo.x, lo.y - 0.5, z), v3(hi.x, lo.y - 0.5, z), v3(hi.x, lo.y + 0.5, z), v3(lo.x, lo.y + 0.5, z));
            }
        } else {
            for x in [lo.x - e, hi.x + e] {
                b.flat(v3(x, lo.y - 0.5, lo.z), v3(x, lo.y - 0.5, hi.z), v3(x, lo.y + 0.5, hi.z), v3(x, lo.y + 0.5, lo.z));
            }
        }
    }
    fn tree(&mut self, b: &mut Bench, r: &mut Rng, x: f32, z: f32) {
        const LEAVES: [u32; 4] = [0x3f5a2c, 0x4a6631, 0x35502a, 0x56682f];
        b.ink(mat::CLOTH, LEAVES[(r.next() & 3) as usize]);
        let (h, w, a) = (r.range(7.0, 12.0), r.range(2.6, 4.2), r.range(0.0, 1.2));
        let q = |k: i32| {
            let t = a + TAU * k as f32 / 5.0;
            v3(x + cos(t) * w, LEVEL + h * 0.45, z + sin(t) * w)
        };
        for k in 0..5 {
            for end in [v3(x, LEVEL + h, z), v3(x, LEVEL + 0.6, z)] {
                let (p, s) = (q(k), q(k + 1));
                let n = |v: V3| (v - v3(x, LEVEL + h * 0.40, z)).norm();
                b.tri(corner(p, n(p), 0.0, 0.0), corner(s, n(s), 0.0, 0.0), corner(end, n(end), 0.0, 0.0));
            }
        }
    }

    /// Everything on one block between four streets.
    fn block(&mut self, b: &mut Bench, land: &Land, i: i32, j: i32) {
        const WALLS: [u32; 8] = [0x6d6a66, 0x5a5652, 0x4c5257, 0x7a736a, 0x3f454b, 0x5f5a66, 0x55504a, 0x6a4a40];
        let r = &mut Rng::new((i * 7919 + j * 104_729 + 77) as u32 ^ land.chart.seed.wrapping_mul(0x9E37_79B1));
        let (x0, x1) = (i as f32 * BLOCK + setback(i), (i + 1) as f32 * BLOCK - setback(i + 1));
        let (z0, z1) = (j as f32 * BLOCK + setback(j), (j + 1) as f32 * BLOCK - setback(j + 1));
        let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        // Trees along the boulevards, where the ground is that of the city.
        let near = min(shore(x0, cz), shore(x1, cz)) - (z1 - z0) * 0.5;
        let flat = |x: f32, z: f32| abs(height(land, x, z) - LEVEL) < 1.5;
        // The ground itself, where the land is level. It lies in quarters, so that it follows the river.
        for a in 0..4 {
            let (x, z) = ((i as f32 + 0.5 * (a & 1) as f32) * BLOCK, (j as f32 + 0.5 * (a >> 1) as f32) * BLOCK);
            let e = BLOCK * 0.5;
            if [(0.0, 0.0), (e, 0.0), (0.0, e), (e, e), (e * 0.5, e * 0.5)].iter().all(|q| abs(height(land, x + q.0, z + q.1) - LEVEL) < 0.10 && shore(x + q.0, z + q.1) > 30.0) {
                b.ink(mat::STREET, 0x404244);
                let y = LEVEL + 0.13;
                b.flat(v3(x, y, z + e), v3(x + e, y, z + e), v3(x + e, y, z), v3(x, y, z));
            }
        }
        let t = centre(cx, cz);
        if near > 60.0 && t > 0.02 {
            for (k, along) in [(i, true), (j, false)] {
                if k & 7 != 0 {
                    continue;
                }
                for n in 0..4 {
                    let s = 16.0 + 32.0 * n as f32;
                    let (x, z) = if along { (k as f32 * BLOCK + 31.0, j as f32 * BLOCK + s) } else { (i as f32 * BLOCK + s, k as f32 * BLOCK + 31.0) };
                    if flat(x, z) {
                        self.tree(b, r, x, z);
                    }
                }
            }
        }
        if (cx - TOWER.x).abs() < 1.0 + BLOCK * 0.5 && (cz - TOWER.z).abs() < BLOCK * 0.5 {
            self.landmark(b);
            return;
        }
        // Out where the city ends there are gaps, and near the water there is none of it.
        let c = &PLACES[CITY];
        let edge = min(c.wide * 1000.0 - abs(cx - c.x * 1000.0), c.long * 1000.0 - abs(cz - c.z * 1000.0));
        let thin = noise2(i as f32 * 0.31 + 5.0, j as f32 * 0.31 + 2.0);
        if edge < 700.0 * thin - 60.0 || ![(x0, z0), (x1, z0), (x0, z1), (x1, z1), (cx, cz)].iter().all(|q| flat(q.0, q.1)) {
            return;
        }
        let bank = near < 44.0;
        // A bridge comes down here, so the blocks beside its ramp stay low; they still have room.
        let quiet = noise2(i as f32 * 0.7 + 40.0, j as f32 * 0.7 + 11.0);
        if bank || (quiet > 0.80 && t < 0.6) {
            for _ in 0..if bank { 9 } else { 14 } {
                let (x, z) = (r.range(x0, x1), r.range(z0, z1));
                if shore(x, z) > 46.0 {
                    self.tree(b, r, x, z);
                }
            }
            return;
        }
        let base = LEVEL - 6.0;
        if t > 0.34 {
            // Tall ones: one or two to a block.
            let two = r.f() < 0.40;
            let high = |r: &mut Rng| 190.0 + 880.0 * (t - 0.28) * (0.35 + 0.85 * r.f());
            let first = self.n;
            if two {
                let m = mix(x0, x1, r.range(0.44, 0.56));
                let (a, e) = (high(r), high(r));
                self.tower(b, r, v3(x0, 0.0, z0), v3(m - 3.0, 0.0, z1), a);
                self.tower(b, r, v3(m + 3.0, 0.0, z0), v3(x1, 0.0, z1), e);
            } else {
                let a = high(r) * 1.12;
                self.tower(b, r, v3(x0, 0.0, z0), v3(x1, 0.0, z1), a);
            }
            // Ways across the small streets to the east and to the south. They end inside the next tower.
            let q = self.boxes[(first + 1).min(self.n - 1)];
            for (k, east) in [(i + 1, true), (j + 1, false)] {
                if k & 3 == 0 || r.f() < 0.45 {
                    continue;
                }
                let y = LEVEL + r.range(70.0, 250.0);
                if q.hi.y < y + 12.0 {
                    continue;
                }
                let mid = k as f32 * BLOCK;
                if east {
                    self.walkway(b, r, v3(q.hi.x - 1.0, y, cz - 3.5), v3(mid + BLOCK * 0.42, y + 6.5, cz + 3.5));
                } else {
                    self.walkway(b, r, v3(cx - 3.5, y, q.hi.z - 1.0), v3(cx + 3.5, y + 6.5, mid + BLOCK * 0.42));
                }
            }
            return;
        }
        let slabs = noise2(i as f32 * 0.23 + 90.0, j as f32 * 0.23 + 33.0) > 0.52;
        if slabs {
            // Walls of flats, block after block.
            let (h, ink) = (r.range(70.0, 150.0) + 260.0 * t, WALLS[(r.next() & 7) as usize]);
            let n = 3;
            for k in 0..n {
                let z = mix(z0, z1, (k as f32 + 0.5) / n as f32);
                b.ink(mat::HOUSE, ink);
                let (lo, hi) = (v3(x0 + 3.0, base, z - 7.0), v3(x1 - 3.0, LEVEL + h * r.range(0.8, 1.15), z + 7.0));
                self.house(b, lo, hi);
                self.plant(b, r, lo, hi);
                self.signs(b, r, lo, hi, 0.22);
            }
            return;
        }
        let giant = r.f() < 0.045;
        let (nx, nz) = if giant { (1, 1) } else if t > 0.12 { (2, 2) } else if r.f() < 0.25 { (3, 2) } else if r.f() < 0.4 { (2, 3) } else { (2, 2) };
        for a in 0..nx {
            for e in 0..nz {
                if !giant && r.f() < 0.06 {
                    continue;
                }
                let (w, d) = ((x1 - x0) / nx as f32, (z1 - z0) / nz as f32);
                let (u, v) = (x0 + w * a as f32, z0 + d * e as f32);
                let gap = |r: &mut Rng| r.range(0.5, 4.5);
                let h = if giant { r.range(170.0, 330.0) } else { 14.0 + 34.0 * r.f() * r.f() + 460.0 * t * (0.3 + r.f()) + if r.f() < 0.10 { 60.0 * r.f() } else { 0.0 } };
                let (lo, hi) = (v3(u + gap(r), base, v + gap(r)), v3(u + w - gap(r), LEVEL + h, v + d - gap(r)));
                let glassy = h > 60.0 && r.f() < 0.4;
                b.ink(if glassy { mat::TOWER } else { mat::HOUSE }, if glassy { 0x2c3b4a } else { WALLS[(r.next() & 7) as usize] });
                self.house(b, lo, hi);
                self.signs(b, r, lo, hi, if h > 40.0 { 0.30 } else { 0.10 });
                if h > 20.0 {
                    self.plant(b, r, lo, hi);
                }
            }
        }
    }
    fn landmark(&mut self, b: &mut Bench) {
        let c = TOWER;
        b.ink(mat::HOUSE, 0x2c3b4a);
        self.house(b, v3(c.x - 46.0, c.y - 6.0, c.z - 46.0), v3(c.x + 46.0, c.y + 26.0, c.z + 46.0));
        b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: c - ORIGIN });
        b.ink(mat::TOWER, 0x2c3b4a);
        b.lathe(&[(38.0, 26.0), (30.0, 260.0), (27.0, 520.0), (18.0, 820.0), (15.0, 900.0)], 32, false);
        b.ink(mat::STONE, 0x3a3f44);
        for (y, r) in [(300.0f32, 44.0f32), (560.0, 40.0), (840.0, 34.0)] {
            // Decks that ring it, with light below.
            b.lathe(&[(20.0, y), (r - 4.0, y + 4.0), (r, y + 7.0), (r, y + 12.0), (r - 6.0, y + 15.0), (18.0, y + 16.0)], 32, true);
        }
        for (k, (y, r)) in [(306.0f32, 44.6f32), (566.0, 40.6), (846.0, 34.6), (906.0, 15.6)].iter().enumerate() {
            b.ink(mat::SIGN, [0x10_20_31u32, 0x22_10_21, 0x35_41_11, 0x10_20_31][k]);
            b.lathe(&[(*r, *y + 1.6), (*r, *y + 5.4)], 32, true);
        }
        b.ink(mat::METAL, 0x9aa0a6);
        b.lathe(&[(15.0, 900.0), (10.0, 930.0), (3.4, 960.0), (0.5, 1130.0)], 20, false);
        home(b);
        for (r, a, e) in [(33.0f32, 26.0f32, 260.0f32), (27.0, 260.0, 560.0), (21.0, 560.0, 900.0), (3.0, 900.0, 1130.0), (40.0, 302.0, 316.0), (36.0, 562.0, 576.0), (30.0, 842.0, 856.0)] {
            self.solid(v3(c.x - r, c.y + a, c.z - r), v3(c.x + r, c.y + e, c.z + r));
        }
        if self.ntips < 96 {
            self.tips[self.ntips] = v3(c.x, c.y + 1131.0, c.z);
            self.ntips += 1;
        }
    }

    /// A bridge with cables, high enough to fly under.
    fn cross(&mut self, b: &mut Bench, k: i32) {
        let x = k as f32 * BLOCK;
        let (mid, slant) = stream(x);
        let half = RIVER * slant + 14.0;
        let (wide, long) = (17.0, half + RAMP);
        let n = (long * 2.0 / 27.0) as i32;
        let at = |i: i32| mid - long + 2.0 * long * i as f32 / n as f32;
        for i in 0..n {
            let (za, zb) = (at(i), at(i + 1));
            let (ya, yb) = (deck(x, za), deck(x, zb));
            let low = |y: f32| if y < LEVEL + 7.0 { LEVEL - 3.0 } else { y - 2.4 };
            let q = |s: f32, y: f32, z: f32| v3(x + s * wide, y, z);
            b.ink(mat::ROAD, 0x46484a);
            b.flat(q(-1.0, yb, zb), q(1.0, yb, zb), q(1.0, ya, za), q(-1.0, ya, za));
            b.ink(mat::STONE, 0xa9a8a2);
            for s in [-1.0f32, 1.0] {
                let e = v3(s * 0.5, 0.0, 0.0);
                b.flat(q(s, low(ya), za), q(s, low(yb), zb), q(s, yb + 1.1, zb), q(s, ya + 1.1, za));
                b.flat(q(s, ya, za) - e, q(s, yb, zb) - e, q(s, yb + 1.1, zb), q(s, ya + 1.1, za));
            }
            b.flat(q(-1.0, low(ya), za), q(1.0, low(ya), za), q(1.0, low(yb), zb), q(-1.0, low(yb), zb));
            b.ink(mat::SIGN, 0x221020);
            for s in [-1.02f32, 1.02] {
                b.flat(q(s, ya + 0.3, za), q(s, yb + 0.3, zb), q(s, yb + 0.9, zb), q(s, ya + 0.9, za));
            }
            self.span(v3(x - wide, min(low(ya), low(yb)), za), v3(x + wide, max(ya, yb) + 1.0, zb));
            // Pillars under the ramps.
            if i % 2 == 0 && ya > LEVEL + 9.0 && abs(za - mid) > half {
                for s in [-9.0f32, 9.0] {
                    let (lo, hi) = (v3(x + s - 1.4, LEVEL - 4.0, za - 1.4), v3(x + s + 1.4, ya - 2.2, za + 1.4));
                    walls(b, lo, hi);
                    self.span(lo, hi);
                }
            }
        }
        // Two gates carry the cables.
        for side in [-1.0f32, 1.0] {
            let z = mid + side * half * 0.56;
            let top = DECK + 78.0;
            b.ink(mat::STONE, 0xc4c2ba);
            for s in [-1.0f32, 1.0] {
                let (lo, hi) = (v3(x + s * 19.6 - 1.9, -9.0, z - 2.6), v3(x + s * 19.6 + 1.9, top, z + 2.6));
                walls(b, lo, hi);
                self.span(lo, hi);
            }
            for y in [DECK + 34.0, top - 5.0, DECK - 6.0] {
                let (lo, hi) = (v3(x - 19.6, y, z - 1.8), v3(x + 19.6, y + 3.4, z + 1.8));
                slab(b, lo, hi);
                self.span(lo, hi);
            }
            b.ink(mat::SIGN, 0x102030);
            for s in [-1.0f32, 1.0] {
                for e in [-2.8f32, 2.8] {
                    b.flat(v3(x + s * 19.6 - 0.5, 4.0, z + e), v3(x + s * 19.6 + 0.5, 4.0, z + e), v3(x + s * 19.6 + 0.5, top, z + e), v3(x + s * 19.6 - 0.5, top, z + e));
                }
            }
            b.ink(mat::METAL, 0xd8dadb);
            for s in [-1.0f32, 1.0] {
                for n in 1..8 {
                    for way in [-1.0f32, 1.0] {
                        let e = z + way * 13.5 * n as f32;
                        if (e - mid) * side < 0.0 && way * side < 0.0 && n > 4 {
                            continue;
                        }
                        b.rod(v3(x + s * 19.0, DECK + 40.0 + 4.6 * n as f32, z), v3(x + s * 17.2, deck(x, e) + 0.6, e), 0.16, 0.16, 3);
                    }
                }
            }
            if self.ntips < 96 && side > 0.0 {
                self.tips[self.ntips] = v3(x + 19.6, top + 1.0, z);
                self.ntips += 1;
            }
        }
    }
    /// Walls along the river, with a way to walk on top.
    fn quays(&mut self, b: &mut Bench) {
        for side in [-1.0f32, 1.0] {
            let mut x = -2560.0;
            while x < 5500.0 {
                let q = |x: f32, d: f32, y: f32| {
                    let (m, k) = stream(x);
                    v3(x, y, m + side * (RIVER + d) * k)
                };
                let e = x + 64.0;
                let y = LEVEL + 0.30;
                b.ink(mat::SIGN, 0x102030);
                b.flat(q(x, -4.2, y - 1.6), q(e, -4.2, y - 1.6), q(e, -4.2, y - 1.0), q(x, -4.2, y - 1.0));
                b.ink(mat::STONE, 0xa09d95);
                if side > 0.0 {
                    b.flat(q(e, -4.0, -7.0), q(x, -4.0, -7.0), q(x, -4.0, y), q(e, -4.0, y));
                    b.ink(mat::STONE, 0xb7b2a6);
                    b.flat(q(x, 40.0, y), q(e, 40.0, y), q(e, -4.0, y), q(x, -4.0, y));
                } else {
                    b.flat(q(x, -4.0, -7.0), q(e, -4.0, -7.0), q(e, -4.0, y), q(x, -4.0, y));
                    b.ink(mat::STONE, 0xb7b2a6);
                    b.flat(q(x, -4.0, y), q(e, -4.0, y), q(e, 40.0, y), q(x, 40.0, y));
                }
                x = e;
            }
        }
    }

    /// Builds one of the parts. The first also makes the bridges and the river's walls.
    pub fn build(&mut self, b: &mut Bench, s: &mut Shapes, land: &Land, part: usize) {
        b.begin();
        home(b);
        if part == 0 {
            (self.real, self.top) = (land.chart.real != 0, ROOF);
        }
        if self.real {
            return self.raise(b, s, part);
        }
        for k in 0..PARTS {
            self.mids[k] = ORIGIN + v3((k % 4) as f32 * 2176.0 - 3200.0, 0.0, (k / 4) as f32 * 3712.0 - 1824.0);
        }
        if part == 0 {
            (self.n, self.nspans, self.ntips) = (0, 0, 0);
            for k in -16..=40 {
                if bridge(k) {
                    self.cross(b, k);
                }
            }
            self.quays(b);
        }
        let (wide, deep) = (NX.div_ceil(4), NZ / 2);
        let (pi, pj) = (part % 4, part / 4);
        for j in pj * deep..(pj + 1) * deep {
            for i in pi * wide..((pi + 1) * wide).min(NX) {
                let first = self.n;
                self.block(b, land, i as i32 + WEST, j as i32 + NORTH);
                // Bridges that reach over this block.
                let (x, z) = ((i as i32 + WEST) as f32 * BLOCK, (j as i32 + NORTH) as f32 * BLOCK);
                for k in 0..self.nspans {
                    let q = self.spans[k];
                    if q.hi.x > x && q.lo.x < x + BLOCK && q.hi.z > z && q.lo.z < z + BLOCK {
                        self.solid(q.lo, q.hi);
                    }
                }
                let mut top = 0.0;
                for k in first..self.n {
                    top = max(top, self.boxes[k].hi.y);
                }
                self.cells[j * NX + i] = (first as u32, (self.n - first) as u32, top);
            }
        }
        b.finish(s, MESH + part);
    }
    /// Builds one part of a real town: a box for each house. The first part also notes which cells they reach into.
    fn raise(&mut self, b: &mut Bench, s: &mut Shapes, part: usize) {
        if part == 0 {
            (self.n, self.nspans, self.ntips, self.top) = (0, 0, 0, 0.0);
            self.cells = [(0, 0, -1e9); NX * NZ];
            for pass in 0..2 {
                for k in 0..self.nplots {
                    let q = self.plots[k];
                    let (rx, rz) = (abs(q.c) * q.hx + abs(q.s) * q.hz, abs(q.s) * q.hx + abs(q.c) * q.hz);
                    let at = |v: f32| (((v + REACH) * (SIDE as f32 / (2.0 * REACH))).floor() as i32).clamp(0, SIDE as i32 - 1) as usize;
                    for j in at(q.z - rz)..=at(q.z + rz) {
                        for i in at(q.x - rx)..=at(q.x + rx) {
                            let c = &mut self.cells[j * SIDE + i];
                            if pass == 1 && ((c.0 + c.1) as usize) < self.refs.len() {
                                self.refs[(c.0 + c.1) as usize] = k as u32;
                            }
                            c.1 += 1;
                            c.2 = max(c.2, q.hi);
                        }
                    }
                    if pass == 0 {
                        self.top = max(self.top, q.hi);
                        if q.hi - q.lo > 130.0 && self.ntips < 96 {
                            self.tips[self.ntips] = v3(q.x, q.hi + 2.0, q.z);
                            self.ntips += 1;
                        }
                    }
                }
                if pass == 0 {
                    // Where the list of each cell begins; then they are counted once more, as they are filled in.
                    let mut first = 0;
                    for c in self.cells.iter_mut() {
                        let n = c.1;
                        (c.0, c.1) = (first, 0);
                        first += n;
                    }
                }
            }
            let room = self.refs.len() as u32;
            for c in self.cells.iter_mut() {
                c.0 = c.0.min(room);
                c.1 = c.1.min(room - c.0);
            }
        }
        let (wide, deep) = (REACH * 0.5, REACH);
        self.mids[part] = v3(((part % 4) as f32 - 1.5) * wide, 0.0, ((part / 4) as f32 - 0.5) * deep);
        const WALLS: [u32; 8] = [0xb9b4a8, 0xc9c4b8, 0xa89f92, 0x9aa0a4, 0xd2cec4, 0xb39c86, 0x8d8f90, 0xc2b6a2];
        const GLASS: [u32; 4] = [0x2c3b4a, 0x26323c, 0x3a4652, 0x243a40];
        for k in 0..self.nplots {
            let q = self.plots[k];
            let i = (((q.x + REACH) / wide).floor() as i32).clamp(0, 3) as usize;
            if (q.z >= 0.0) as usize * 4 + i != part {
                continue;
            }
            let h = hash2(q.x as i32, q.z as i32);
            let high = q.hi - q.lo;
            if high > 90.0 && h & 3 != 0 {
                b.ink(mat::TOWER, GLASS[(h >> 4 & 3) as usize] ^ h >> 8 & 0x030303);
            } else {
                b.ink(mat::HOUSE, WALLS[(h >> 4 & 7) as usize] ^ h >> 8 & 0x070707);
            }
            // Its corners, around.
            let at = |a: f32, e: f32, y: f32| v3(q.x + a * q.hx * q.c - e * q.hz * q.s, y, q.z + a * q.hx * q.s + e * q.hz * q.c);
            let ring = [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
            for n in 0..4 {
                let (e, f) = (ring[n], ring[(n + 1) % 4]);
                b.flat(at(e.0, e.1, q.lo), at(f.0, f.1, q.lo), at(f.0, f.1, q.hi), at(e.0, e.1, q.hi));
            }
            b.flat(at(-1.0, 1.0, q.hi), at(1.0, 1.0, q.hi), at(1.0, -1.0, q.hi), at(-1.0, -1.0, q.hi));
        }
        b.finish(s, MESH + part);
    }
    pub fn count(&self) -> usize {
        self.n
    }
}

fn home(b: &mut Bench) {
    b.at(M34::at(-ORIGIN));
}
/// The next step of a tower is a little narrower, now and then much.
fn cx_shift(w: &mut f32, r: &mut Rng) {
    *w *= if r.f() < 0.25 { r.range(0.55, 0.7) } else { r.range(0.76, 0.96) };
}
/// Four walls and a roof, without a floor.
pub fn walls(b: &mut Bench, lo: V3, hi: V3) {
    let q = |x: f32, y: f32, z: f32| v3(x, y, z);
    b.flat(q(lo.x, lo.y, hi.z), q(hi.x, lo.y, hi.z), q(hi.x, hi.y, hi.z), q(lo.x, hi.y, hi.z));
    b.flat(q(hi.x, lo.y, lo.z), q(lo.x, lo.y, lo.z), q(lo.x, hi.y, lo.z), q(hi.x, hi.y, lo.z));
    b.flat(q(hi.x, lo.y, hi.z), q(hi.x, lo.y, lo.z), q(hi.x, hi.y, lo.z), q(hi.x, hi.y, hi.z));
    b.flat(q(lo.x, lo.y, lo.z), q(lo.x, lo.y, hi.z), q(lo.x, hi.y, hi.z), q(lo.x, hi.y, lo.z));
    b.flat(q(lo.x, hi.y, hi.z), q(hi.x, hi.y, hi.z), q(hi.x, hi.y, lo.z), q(lo.x, hi.y, lo.z));
}
/// The same with a floor, for what hangs in the air.
pub fn slab(b: &mut Bench, lo: V3, hi: V3) {
    walls(b, lo, hi);
    b.flat(v3(lo.x, lo.y, lo.z), v3(hi.x, lo.y, lo.z), v3(hi.x, lo.y, hi.z), v3(lo.x, lo.y, hi.z));
}

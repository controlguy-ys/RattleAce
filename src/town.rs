//! The city: its streets, houses, bridges and trees. Everything solid is also kept as a box, so that aircraft,
//! missiles and bullets can run into it and nobody sees through it.

use crate::land::{Land, height};
use crate::math::*;
use crate::mesh::*;
use crate::places::*;
use crate::spots::{self, Spots};
use crate::works;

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
/// A house of a real town: the box around it, which is turned, with its middle, half its size, which way it lies and from where
/// to where it reaches; then its outline, where it begins and how many corners it has, none for a plain box, and its color.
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
    pub ring: u32,
    pub corners: u32,
    pub ink: u32,
}
pub const PLOTS: usize = 36_000;
/// How many corners the outlines of all of them may have.
pub const CORNERS: usize = 240_000;
pub const DECKS: usize = 4000;
/// How far the houses of a real town reach from the middle, in metres, and the cells they are looked up in.
pub const REACH: f32 = 7168.0;
const SIDE: usize = 62;
#[repr(C)]
pub struct Town {
    pub plots: [Plot; PLOTS],
    pub nplots: usize,
    refs: [u32; 160_000],
    pub rings: [[f32; 2]; CORNERS],
    /// Decks of bridges: from where to where, how wide, less than nothing for a railway, and how deep a pier at its end goes.
    pub decks: [[f32; 8]; DECKS],
    pub ndecks: u32,
    /// Great bridges and towers, see src/works.rs.
    pub works: [works::Work; works::WORKS],
    pub nworks: u32,
    pub real: bool,
    /// The middle of each part, and how high the highest roof is.
    pub mids: [V3; PARTS],
    /// Where a real town is cut into its parts: once across, and each half three times more.
    cuts: (f32, [[f32; 3]; 2]),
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
    /// The frame that a roof is furnished in.
    place: M34,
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
    /// Whether a place is inside the outline of a house, or within `r` of it.
    fn covers(&self, q: &Plot, x: f32, z: f32, r: f32) -> bool {
        if q.corners < 3 {
            return true;
        }
        let ring = &self.rings[q.ring as usize..(q.ring + q.corners) as usize];
        let (mut inside, mut near) = (false, false);
        let mut a = ring[ring.len() - 1];
        for b in ring {
            if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
                inside = !inside;
            }
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let t = clamp(((x - a[0]) * dx + (z - a[1]) * dz) / max(dx * dx + dz * dz, 1e-6), 0.0, 1.0);
            let (ex, ez) = (x - a[0] - dx * t, z - a[1] - dz * t);
            near |= ex * ex + ez * ez < r * r;
            a = *b;
        }
        inside || near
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
                p.y < q.hi + r && p.y > q.lo - r && abs(x * q.c + z * q.s) < q.hx + r && abs(z * q.c - x * q.s) < q.hz + r && self.covers(q, p.x, p.z, r)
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
                    if q.lo < p.y && abs(x * q.c + z * q.s) < q.hx && abs(z * q.c - x * q.s) < q.hz && self.covers(q, p.x, p.z, 0.0) {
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
    /// What stands on a roof: never the same twice in a row, and on some nothing at all.
    fn plant(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3) {
        let (w, d, y) = (hi.x - lo.x, hi.z - lo.z, hi.y);
        if min(w, d) < 6.0 {
            return;
        }
        let spot = |r: &mut Rng, x: f32, z: f32| v3(mix(lo.x + x + 0.8, hi.x - x - 0.8, r.f()), y, mix(lo.z + z + 0.8, hi.z - z - 0.8, r.f()));
        let k = r.f();
        if k < 0.17 {
            return;
        }
        if k < 0.42 {
            // Machines for the air, in a row along one side.
            b.ink(mat::STONE, [0x8a8c8c, 0x74797c, 0x9a988f][(r.next() % 3) as usize]);
            let n = 2 + (r.f() * 3.0) as i32;
            let (a, side) = (r.f() < 0.5, r.range(0.14, 0.86));
            let size = min(r.range(1.1, 2.4), min(w, d) * 0.13);
            for i in 0..n {
                let s = (i as f32 + r.range(0.5, 0.9)) / (n as f32 + 0.4);
                let (x, z) = if a { (mix(lo.x, hi.x, s), mix(lo.z, hi.z, side)) } else { (mix(lo.x, hi.x, side), mix(lo.z, hi.z, s)) };
                walls(b, v3(x - size, y, z - size), v3(x + size * r.range(0.6, 1.2), y + r.range(1.2, 2.6), z + size));
            }
        } else if k < 0.60 {
            // Where the stairs end, and an aerial.
            b.ink(mat::HOUSE, 0x6c6a66);
            let (x, z) = (min(r.range(2.0, 5.0), w * 0.28), min(r.range(2.0, 4.0), d * 0.28));
            let p = spot(r, x, z);
            let h = r.range(2.8, 6.5);
            walls(b, p - v3(x, 0.0, z), p + v3(x, h, z));
            if r.f() < 0.45 {
                b.ink(mat::METAL, 0x5a5e62);
                b.rod(p + UP * h, p + UP * (h + r.range(4.0, 11.0)), 0.16, 0.06, 3);
            }
        } else if k < 0.72 {
            // A tank on legs.
            let q = min(r.range(1.5, 2.7), min(w, d) * 0.2);
            let p = spot(r, q, q);
            let (a, h) = (y + r.range(0.4, 2.8), r.range(2.4, 4.4));
            b.at(self.place.then(&M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: p - UP * p.y }));
            b.ink(mat::STONE, [0x7a5a40, 0x8d9296, 0x4d6a78][(r.next() % 3) as usize]);
            b.lathe(&[(q, a), (q, a + h), (0.0, a + h + q * 0.5)], 7, true);
            b.at(self.place);
        } else if k < 0.84 {
            // A garden.
            b.ink(mat::CLOTH, [0x4f6632, 0x5f6e38, 0x44592c][(r.next() % 3) as usize]);
            let (x, z) = (w * r.range(0.22, 0.42), d * r.range(0.22, 0.42));
            let p = spot(r, x, z);
            walls(b, p - v3(x, 0.0, z), p + v3(x, 0.7, z));
            for _ in 0..3 {
                let c = p + v3(x * r.range(-0.8, 0.8), 0.6, z * r.range(-0.8, 0.8));
                self.bush(b, c, r.range(1.0, 1.9));
            }
        } else if k < 0.93 {
            // Rows of panels that look south.
            b.ink(mat::TOWER, 0x141c2c);
            let n = ((d - 3.0) / 3.4).min(6.0) as i32;
            let (x0, x1) = (lo.x + w * r.range(0.08, 0.3), hi.x - w * r.range(0.08, 0.3));
            for i in 0..n {
                let z = lo.z + 2.4 + 3.4 * i as f32;
                b.flat(v3(x0, y + 0.4, z + 1.1), v3(x1, y + 0.4, z + 1.1), v3(x1, y + 1.7, z - 0.9), v3(x0, y + 1.7, z - 0.9));
            }
        } else if min(w, d) > 19.0 && y > LEVEL + 45.0 {
            // A place for helicopters.
            let c = (lo + hi) * 0.5;
            let e = v3(c.x, y + 0.5, c.z);
            b.at(self.place.then(&M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(e.x, 0.0, e.z) }));
            b.ink(mat::STONE, 0x4a5458);
            b.lathe(&[(8.6, y), (8.6, y + 0.45), (0.0, y + 0.45)], 12, true);
            b.at(self.place);
            b.ink(mat::PLASTIC, 0xe6e2d4);
            for (x0, x1, z0, z1) in [(-3.0f32, -2.0f32, -3.6f32, 3.6f32), (2.0, 3.0, -3.6, 3.6), (-2.0, 2.0, -0.5, 0.5)] {
                b.flat(e + v3(x0, 0.0, z1), e + v3(x1, 0.0, z1), e + v3(x1, 0.0, z0), e + v3(x0, 0.0, z0));
            }
        } else {
            b.ink(mat::HOUSE, 0x55585c);
            let (x, z) = (w * r.range(0.18, 0.36), d * r.range(0.18, 0.36));
            let p = spot(r, x, z);
            walls(b, p - v3(x, 0.0, z), p + v3(x, r.range(3.0, 5.5), z));
        }
    }
    fn bush(&mut self, b: &mut Bench, p: V3, s: f32) {
        for k in 0..4 {
            let q = |k: i32| p + v3(cos(k as f32 * 1.571) * s, s * 0.6, sin(k as f32 * 1.571) * s);
            b.tri(corner(q(k), v3(cos(k as f32 * 1.571), 0.4, sin(k as f32 * 1.571)), 0.0, 0.0), corner(q(k + 1), v3(cos((k + 1) as f32 * 1.571), 0.4, sin((k + 1) as f32 * 1.571)), 0.0, 0.0), corner(p + UP * (s * 1.7), UP, 0.0, 0.0));
        }
    }
    /// A house with its corners cut off, each by a share of `c`.
    fn cut(&mut self, b: &mut Bench, lo: V3, hi: V3, c: [f32; 4]) {
        // Two boxes that cross leave the corners free, so nobody runs into what he does not see.
        let most = max(max(c[0], c[1]), max(c[2], c[3]));
        self.solid(v3(lo.x + most, lo.y, lo.z), v3(hi.x - most, hi.y, hi.z));
        self.solid(v3(lo.x, lo.y, lo.z + most), v3(hi.x, hi.y, hi.z - most));
        let p = [(lo.x + c[0], hi.z), (hi.x - c[1], hi.z), (hi.x, hi.z - c[1]), (hi.x, lo.z + c[2]), (hi.x - c[2], lo.z), (lo.x + c[3], lo.z), (lo.x, lo.z + c[3]), (lo.x, hi.z - c[0])];
        ring(b, &p, &p, lo.y, hi.y);
    }
    /// A low house under a pitched roof.
    fn gable(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3) {
        self.solid(lo, hi);
        let (w, d) = (hi.x - lo.x, hi.z - lo.z);
        let up = min(w, d) * r.range(0.22, 0.42);
        let hip = if r.f() < 0.5 { min(w, d) * r.range(0.25, 0.5) } else { 0.0 };
        // The four walls, then the roof along the longer side.
        let y = hi.y;
        let p = [(lo.x, hi.z), (hi.x, hi.z), (hi.x, lo.z), (lo.x, lo.z)];
        for k in 0..4 {
            let (a, e) = (p[k], p[(k + 1) % 4]);
            b.flat(v3(a.0, lo.y, a.1), v3(e.0, lo.y, e.1), v3(e.0, y, e.1), v3(a.0, y, a.1));
        }
        b.ink(mat::STONE, [0x7a4a38, 0x5a5552, 0x6a4038, 0x4d5358][(r.next() & 3) as usize]);
        let m = (lo + hi) * 0.5;
        let o = 0.7;
        let (s, t) = if w > d { (v3(lo.x + hip - if hip > 0.0 { 0.0 } else { o }, y + up, m.z), v3(hi.x - hip + if hip > 0.0 { 0.0 } else { o }, y + up, m.z)) } else { (v3(m.x, y + up, lo.z + hip - if hip > 0.0 { 0.0 } else { o }), v3(m.x, y + up, hi.z - hip + if hip > 0.0 { 0.0 } else { o })) };
        let q = |k: usize| v3(p[k].0 + if k == 1 || k == 2 { o } else { -o }, y - 0.25, p[k].1 + if k < 2 { o } else { -o });
        let face = |b: &mut Bench, a: V3, c: V3, d: V3| {
            let n = (c - a).cross(d - a).norm();
            b.tri(corner(a, n, 0.0, 0.0), corner(c, n, 0.0, 0.0), corner(d, n, 0.0, 0.0));
        };
        if w > d {
            b.flat(q(0), q(1), t, s);
            b.flat(q(2), q(3), s, t);
            face(b, q(1), q(2), t);
            face(b, q(3), q(0), s);
        } else {
            b.flat(q(1), q(2), s, t);
            b.flat(q(3), q(0), t, s);
            face(b, q(0), q(1), t);
            face(b, q(2), q(3), s);
        }
    }
    /// One house on its plot, of any of the shapes that stand in a city. All of them keep within `lo` and `hi`.
    fn shape(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3, ink: u32) {
        let (w, d, h) = (hi.x - lo.x, hi.z - lo.z, hi.y - LEVEL);
        let k = r.f();
        if h < 24.0 && k < 0.42 {
            return self.gable(b, r, lo, hi);
        }
        if k < 0.24 || min(w, d) < 13.0 {
            self.house(b, lo, hi);
            return if h > 12.0 { self.plant(b, r, lo, hi) };
        }
        if k < 0.46 {
            // Two wings at an angle, seldom of one height.
            let (u, v) = (r.range(0.36, 0.62), r.range(0.36, 0.62));
            let (left, near) = (r.f() < 0.5, r.f() < 0.5);
            let low = LEVEL + h * if r.f() < 0.4 { 1.0 } else { r.range(0.42, 0.9) };
            let x = if left { lo.x + w * u } else { hi.x - w * u };
            let z = if near { lo.z + d * v } else { hi.z - d * v };
            let (a, e) = if left { (v3(lo.x, lo.y, lo.z), v3(x, hi.y, hi.z)) } else { (v3(x, lo.y, lo.z), v3(hi.x, hi.y, hi.z)) };
            self.house(b, a, e);
            self.plant(b, r, a, e);
            let (a, e) = if left { (v3(x, lo.y, if near { lo.z } else { z }), v3(hi.x, low, if near { z } else { hi.z })) } else { (v3(lo.x, lo.y, if near { lo.z } else { z }), v3(x, low, if near { z } else { hi.z })) };
            b.ink(mat::HOUSE, ink);
            self.house(b, a, e);
            if h > 20.0 {
                self.plant(b, r, a, e);
            }
        } else if k < 0.55 && min(w, d) > 20.0 {
            // Three wings around a yard.
            let (u, v) = (w * r.range(0.24, 0.34), d * r.range(0.24, 0.36));
            let low = LEVEL + h * r.range(0.6, 1.0);
            let back = if r.f() < 0.5 { (lo.z, lo.z + v) } else { (hi.z - v, hi.z) };
            self.house(b, v3(lo.x, lo.y, back.0), v3(hi.x, hi.y, back.1));
            self.plant(b, r, v3(lo.x, lo.y, back.0), v3(hi.x, hi.y, back.1));
            let rest = if back.0 == lo.z { (back.1, hi.z) } else { (lo.z, back.0) };
            for (x0, x1, y) in [(lo.x, lo.x + u, low), (hi.x - u, hi.x, LEVEL + h * r.range(0.6, 1.0))] {
                b.ink(mat::HOUSE, ink);
                self.house(b, v3(x0, lo.y, rest.0), v3(x1, y, rest.1));
            }
        } else if k < 0.76 {
            // Floors that step back, each towards a side of its own.
            let n = if h > 45.0 && r.f() < 0.5 { 3 } else { 2 };
            let (mut a, mut e) = (lo, hi);
            let mut y = lo.y;
            for i in 0..n {
                let top = if i == n - 1 { hi.y } else { mix(max(y, LEVEL), hi.y, r.range(0.34, 0.68)) };
                b.ink(mat::HOUSE, if i > 0 && r.f() < 0.25 { ink ^ 0x0c0a08 } else { ink });
                self.house(b, v3(a.x, y, a.z), v3(e.x, top, e.z));
                if i == n - 1 || r.f() < 0.3 {
                    self.plant(b, r, v3(a.x, y, a.z), v3(e.x, top, e.z));
                }
                y = top;
                let (cw, cd) = ((e.x - a.x) * r.range(0.14, 0.34), (e.z - a.z) * r.range(0.14, 0.34));
                let (s, t) = (r.f(), r.f());
                let (s, t) = (if s < 0.3 { 0.0 } else if s > 0.7 { 1.0 } else { s }, if t < 0.3 { 0.0 } else if t > 0.7 { 1.0 } else { t });
                (a, e) = (v3(a.x + cw * s, y, a.z + cd * t), v3(e.x - cw * (1.0 - s), y, e.z - cd * (1.0 - t)));
            }
        } else if k < 0.92 {
            // Corners cut off, one or all of them.
            let c = min(w, d) * r.range(0.14, 0.30);
            let c = if r.f() < 0.45 { [c; 4] } else { [c * r.f(), if r.f() < 0.5 { c } else { 0.0 }, c, 0.0] };
            self.cut(b, lo, hi, c);
            self.plant(b, r, v3(lo.x + w * 0.2, lo.y, lo.z + d * 0.2), v3(hi.x - w * 0.2, hi.y, hi.z - d * 0.2));
        } else {
            // A roof that slopes to one side.
            let y = hi.y - min(min(w, d) * 0.4, h * 0.35);
            self.solid(lo, v3(hi.x, y, hi.z));
            let flip = r.f() < 0.5;
            let q = |x: f32, y: f32, z: f32| v3(x, y, z);
            let (l, g) = if flip { (hi.y, y) } else { (y, hi.y) };
            self.solid(if flip { v3(lo.x, y, lo.z) } else { v3((lo.x + hi.x) * 0.5, y, lo.z) }, if flip { v3((lo.x + hi.x) * 0.5, mix(y, hi.y, 0.5), hi.z) } else { v3(hi.x, mix(y, hi.y, 0.5), hi.z) });
            b.flat(q(lo.x, lo.y, hi.z), q(hi.x, lo.y, hi.z), q(hi.x, g, hi.z), q(lo.x, l, hi.z));
            b.flat(q(hi.x, lo.y, lo.z), q(lo.x, lo.y, lo.z), q(lo.x, l, lo.z), q(hi.x, g, lo.z));
            b.flat(q(hi.x, lo.y, hi.z), q(hi.x, lo.y, lo.z), q(hi.x, g, lo.z), q(hi.x, g, hi.z));
            b.flat(q(lo.x, lo.y, lo.z), q(lo.x, lo.y, hi.z), q(lo.x, l, hi.z), q(lo.x, l, lo.z));
            b.flat(q(lo.x, l, hi.z), q(hi.x, g, hi.z), q(hi.x, g, lo.z), q(lo.x, l, lo.z));
        }
    }
    /// What a tall tower ends in.
    fn crown(&mut self, b: &mut Bench, r: &mut Rng, lo: V3, hi: V3, m: u32, ink: u32) {
        let (w, d) = (hi.x - lo.x, hi.z - lo.z);
        let k = r.f();
        if k < 0.34 {
            return self.plant(b, r, lo, hi);
        }
        b.ink(m, ink);
        let c = (lo + hi) * 0.5;
        if k < 0.58 {
            // A slope to one side.
            let up = min(w, d) * r.range(0.35, 0.8);
            let p = [(lo.x, hi.z), (hi.x, hi.z), (hi.x, lo.z), (lo.x, lo.z)];
            let turn = (r.next() & 3) as usize;
            let y = |k: usize| hi.y + if (k + turn) % 4 < 2 { 0.0 } else { up };
            for k in 0..4 {
                let e = (k + 1) % 4;
                b.flat(v3(p[k].0, hi.y - 0.5, p[k].1), v3(p[e].0, hi.y - 0.5, p[e].1), v3(p[e].0, y(e), p[e].1), v3(p[k].0, y(k), p[k].1));
            }
            b.flat(v3(p[0].0, y(0), p[0].1), v3(p[1].0, y(1), p[1].1), v3(p[2].0, y(2), p[2].1), v3(p[3].0, y(3), p[3].1));
        } else if k < 0.78 {
            // A point.
            let up = min(w, d) * r.range(0.7, 1.7);
            let p = [(lo.x, hi.z), (hi.x, hi.z), (hi.x, lo.z), (lo.x, lo.z)];
            let q = p.map(|e| (mix(e.0, c.x, 0.86), mix(e.1, c.z, 0.86)));
            ring(b, &p, &q, hi.y, hi.y + up);
            self.solid(v3(lo.x + w * 0.25, hi.y, lo.z + d * 0.25), v3(hi.x - w * 0.25, hi.y + up * 0.55, hi.z - d * 0.25));
        } else {
            // Smaller and smaller storeys.
            let (mut a, mut e) = (lo, hi);
            for _ in 0..3 {
                let up = min(w, d) * r.range(0.14, 0.34);
                let (x, z) = ((e.x - a.x) * 0.15, (e.z - a.z) * 0.15);
                (a, e) = (v3(a.x + x, e.y, a.z + z), v3(e.x - x, e.y + up, e.z - z));
                self.house(b, a, e);
            }
        }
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
        let ink = DARK[(r.next() % if glassy { 5 } else { 6 }) as usize] ^ r.next() & 0x030303;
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
            let style = r.f();
            let steps = if style > 0.86 { 6 } else { 2 + (r.f() * 3.0) as i32 };
            let (sx, sz) = (r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            let (mut cx, mut cz) = (cx, cz);
            for k in 0..steps {
                let to = if k == steps - 1 { top } else if steps == 6 { mix(hall, top, (k + 1) as f32 / 6.0) } else { y + (top - y) * r.range(0.36, 0.62) };
                b.ink(m, ink);
                let (a, e) = (v3(cx - w, y, cz - d), v3(cx + w, to, cz + d));
                if style < 0.42 {
                    self.house(b, a, e);
                } else if style < 0.68 {
                    let c = min(w, d) * r.range(0.24, 0.52);
                    self.cut(b, a, e, [c; 4]);
                } else if style < 0.86 {
                    // Walls that lean in. What is solid ends where they do at the top.
                    let s = min(4.0, min(w, d) * 0.16);
                    self.solid(a + v3(s, 0.0, s), e - v3(s, 0.0, s));
                    ring(b, &[(a.x, e.z), (e.x, e.z), (e.x, a.z), (a.x, a.z)], &[(a.x + s, e.z - s), (e.x - s, e.z - s), (e.x - s, a.z + s), (a.x + s, a.z + s)], y, to);
                    (w, d) = (w - s, d - s);
                } else {
                    // Each part turned a little more than the one below.
                    let q = min(w, d);
                    let at = |t: f32| {
                        let (s, c) = (sin(t) * q, cos(t) * q);
                        [(cx - c - s, cz + c - s), (cx + c - s, cz + c + s), (cx + c + s, cz - c + s), (cx - c + s, cz - c - s)]
                    };
                    let p = at(0.095 * k as f32 * if sx > 0.0 { 1.0 } else { -1.0 });
                    ring(b, &p, &p, y, to);
                    self.solid(v3(cx - q * 0.74, y, cz - q * 0.74), v3(cx + q * 0.74, to, cz + q * 0.74));
                }
                if k == 0 && style < 0.86 {
                    self.signs(b, r, a, e, 0.9);
                    self.signs(b, r, a, e, 0.6);
                }
                // What is taken away on one side makes the outline uneven.
                if steps < 6 {
                    let (w0, d0) = (w, d);
                    (cx_shift(&mut w, r), cx_shift(&mut d, r));
                    // Now and then one side goes straight up.
                    (cx, cz) = (cx + (w0 - w) * if abs(sx) > 0.5 { sx.signum() } else { 0.0 }, cz + (d0 - d) * if abs(sz) > 0.5 { sz.signum() } else { 0.0 });
                }
                if k == steps - 1 {
                    self.crown(b, r, v3(a.x, y, a.z), e, m, ink);
                }
                y = to;
            }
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
        // Quarters: old ones of brick, pale ones, and dark ones of steel.
        let age = noise2(i as f32 * 0.17 + 61.0, j as f32 * 0.17 + 23.0);
        let palette: [u32; 8] = if age > 0.57 { [0x7a4d3c, 0x6a4a40, 0x84604a, 0x7a736a, 0x6e5240, 0x8a7560, 0x5a4038, 0x75685a] } else if age < 0.43 { [0x4c5257, 0x3f454b, 0x55606a, 0x485a5c, 0x5a5652, 0x3a4450, 0x606468, 0x4a4a58] } else { WALLS };
        let slabs = noise2(i as f32 * 0.23 + 90.0, j as f32 * 0.23 + 33.0) > 0.52;
        if slabs {
            // Walls of flats, two or three to a block, along it or across it and none quite in line.
            let (h, ink) = (r.range(60.0, 150.0) + 260.0 * t, palette[(r.next() & 7) as usize] ^ r.next() & 0x070707);
            let n = if r.f() < 0.35 { 2 } else { 3 };
            let across = r.f() < 0.5;
            for k in 0..n {
                let s = (k as f32 + r.range(0.36, 0.64)) / n as f32;
                let (from, to) = (r.range(0.0, 0.22), r.range(0.78, 1.0));
                let wide = r.range(6.0, 8.5);
                b.ink(mat::HOUSE, ink);
                let y = LEVEL + h * r.range(0.62, 1.2);
                let (lo, hi) = if across { (v3(mix(x0, x1, s) - wide, base, mix(z0, z1, from)), v3(mix(x0, x1, s) + wide, y, mix(z0, z1, to))) } else { (v3(mix(x0, x1, from), base, mix(z0, z1, s) - wide), v3(mix(x0, x1, to), y, mix(z0, z1, s) + wide)) };
                if r.f() < 0.4 {
                    // Stairs at one end stand higher.
                    let e = v3(if across { hi.x } else { lo.x + 7.0 }, y + r.range(4.0, 9.0), if across { lo.z + 7.0 } else { hi.z });
                    self.house(b, lo, e);
                }
                self.house(b, lo, hi);
                self.plant(b, r, lo, hi);
                self.signs(b, r, lo, hi, 0.22);
            }
            return;
        }
        let giant = r.f() < 0.045;
        let (nx, nz) = if giant { (1, 1) } else if t > 0.12 { (2, 2) } else if r.f() < 0.25 { (3, 2) } else if r.f() < 0.4 { (2, 3) } else { (2, 2) };
        // Plots are never all of one size.
        let (kx, kz) = ([0.0, if nx == 2 { r.range(0.34, 0.66) } else { r.range(0.24, 0.42) }, r.range(0.60, 0.78), 1.0], [0.0, if nz == 2 { r.range(0.34, 0.66) } else { r.range(0.24, 0.42) }, r.range(0.60, 0.78), 1.0]);
        for a in 0..nx {
            for e in 0..nz {
                if !giant && r.f() < 0.06 {
                    continue;
                }
                let end = |k: &[f32; 4], a: usize, n: usize| if a >= n { 1.0 } else { k[a] };
                let (u, v) = (mix(x0, x1, kx[a]), mix(z0, z1, kz[e]));
                let (w, d) = (mix(x0, x1, end(&kx, a + 1, nx)) - u, mix(z0, z1, end(&kz, e + 1, nz)) - v);
                let gap = |r: &mut Rng| r.range(0.5, 4.5);
                let h = if giant { r.range(170.0, 330.0) } else { 14.0 + 34.0 * r.f() * r.f() + 460.0 * t * (0.3 + r.f()) + if r.f() < 0.10 { 60.0 * r.f() } else { 0.0 } };
                let (lo, hi) = (v3(u + gap(r), base, v + gap(r)), v3(u + w - gap(r), LEVEL + h, v + d - gap(r)));
                let glassy = h > 60.0 && r.f() < 0.4;
                let ink = palette[(r.next() & 7) as usize] ^ r.next() & 0x070707;
                let first = self.n;
                if glassy {
                    b.ink(mat::TOWER, [0x2c3b4a, 0x26323c, 0x33404a, 0x243a40][(r.next() & 3) as usize]);
                    let c = min(hi.x - lo.x, hi.z - lo.z) * r.range(0.0, 0.34);
                    if c > 2.0 {
                        self.cut(b, lo, hi, if r.f() < 0.5 { [c; 4] } else { [c, 0.0, c, 0.0] });
                    } else {
                        self.house(b, lo, hi);
                    }
                    self.plant(b, r, lo + v3(c, 0.0, c), hi - v3(c, 0.0, c));
                } else {
                    b.ink(mat::HOUSE, ink);
                    self.shape(b, r, lo, hi, ink);
                }
                // Signs hang on the first and largest part.
                let q = self.boxes[first.min(self.n - 1)];
                self.signs(b, r, q.lo, q.hi, if h > 40.0 { 0.30 } else { 0.10 });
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
        self.place = M34::at(-ORIGIN);
        if part == 0 {
            (self.real, self.top) = (land.chart.real != 0, ROOF);
        }
        if self.real {
            return self.raise(b, s, part, land.chart.dry);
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
    fn raise(&mut self, b: &mut Bench, s: &mut Shapes, part: usize, dry: f32) {
        if part == 0 {
            (self.n, self.nspans, self.ntips, self.top) = (0, 0, 0, 0.0);
            for k in 0..(self.nworks as usize).min(works::WORKS) {
                let q = &self.works[k];
                let bridge = q[0] < 10.0;
                for at in [(q[1], q[2]), (q[3], q[4])] {
                    if self.ntips < 96 && q[9] - q[7] > 60.0 && (q[0] < 18.0 || q[0] == 26.0 || q[0] > 27.5) && (bridge || at.0 == q[1]) && !(q[14] > 0.5 && bridge && at.0 != q[1]) && (q[0] < 2.5 || !bridge) {
                        self.tips[self.ntips] = v3(at.0, q[9] + 2.5, at.1);
                        self.ntips += 1;
                    }
                }
            }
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
                        if q.hi - q.lo > 130.0 && q.ring < u32::MAX - 1 && self.ntips < 96 {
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
        if part == 0 {
            self.divide();
        }
        let (cut, row) = (self.cuts.0, self.cuts.1[part / 4]);
        let mid = |a: f32, b: f32| (a + b) * 0.5;
        self.mids[part] = v3(mid(if part % 4 == 0 { -REACH } else { row[part % 4 - 1] }, if part % 4 == 3 { REACH } else { row[part % 4] }), 0.0, if part < 4 { mid(-REACH, cut) } else { mid(cut, REACH) });
        // Bridges come first, so that they stand even when a part has more houses than there is room for.
        for k in 0..(self.ndecks as usize).min(DECKS) {
            let q = self.decks[k];
            let (a, e) = (v3(q[0], q[2], q[1]), v3(q[3], q[5], q[4]));
            let m = (a + e) * 0.5;
            if self.part_of(m.x, m.z) == part {
                let own = if q[7] > 19_000.0 { works::paint(&self.works[((q[7] - 20_000.0) as usize).min(works::WORKS - 1)]) } else { 0x9d9a92 };
                span(b, a, e, abs(q[6]), q[6] < 0.0, q[7], own);
            }
        }
        for k in 0..(self.nworks as usize).min(works::WORKS) {
            let q = self.works[k];
            let m = if q[0] < 10.0 { ((q[1] + q[3]) * 0.5, (q[2] + q[4]) * 0.5) } else { (q[1], q[2]) };
            if self.part_of(m.0, m.1) == part {
                works::build(b, &q);
            }
        }
        const WALLS: [u32; 8] = [0xb9b4a8, 0xc9c4b8, 0xa89f92, 0x9aa0a4, 0xd2cec4, 0xb39c86, 0x8d8f90, 0xc2b6a2];
        const GLASS: [u32; 8] = [0x3b434b, 0x2f3439, 0x474d53, 0x39413f, 0x4f5355, 0x3e4650, 0x494b4c, 0x3d4449];
        for k in 0..self.nplots {
            let q = self.plots[k];
            if self.part_of(q.x, q.z) != part {
                continue;
            }
            if q.ring == u32::MAX - 1 {
                iron(b, v3(q.x, q.hi - 330.0, q.z), q.c, q.s);
                continue;
            }
            if q.ring == u32::MAX {
                // A part of a bridge, which is built with its deck.
                continue;
            }
            let h = hash2(q.x as i32, q.z as i32);
            let high = q.hi - q.lo;
            let glassy = (h & 255) as f32 * 0.0039 < smooth(38.0, 130.0, high) * 0.9;
            // Flats are never of glass, and what the map gives a color seldom is.
            if q.ink != 0 && (q.ink >> 24 != 0 || !(glassy && high > 70.0)) {
                b.ink(mat::HOUSE, q.ink & 0xffffff ^ h >> 8 & 0x030303);
            } else if glassy {
                b.ink(mat::TOWER, GLASS[(h >> 9 & 7) as usize] ^ h >> 12 & 0x030303);
            } else {
                b.ink(mat::HOUSE, WALLS[(h >> 4 & 7) as usize] ^ h >> 8 & 0x070707);
            }
            if q.corners > 2 {
                self.raise_ring(b, &q);
                if high > 14.0 && min(q.hx, q.hz) > 7.0 && (h >> 26 & 1 == 0 || high > 45.0) {
                    // What stands on the roof keeps to the middle, where that is part of the house.
                    let (kx, kz) = (q.hx * 0.52, q.hz * 0.52);
                    if [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0), (0.0, 0.0)].iter().all(|e| self.covers(&q, q.x + e.0 * kx * q.c - e.1 * kz * q.s, q.z + e.0 * kx * q.s + e.1 * kz * q.c, 0.0)) {
                        self.place = M34::at(-ORIGIN).then(&M34 { x: v3(q.c, 0.0, q.s), y: UP, z: v3(-q.s, 0.0, q.c), t: v3(q.x, 0.0, q.z) });
                        b.at(self.place);
                        self.plant(b, &mut Rng::new(h), v3(-kx, q.lo, -kz), v3(kx, q.hi, kz));
                        home(b);
                    }
                }
                continue;
            }
            // Its corners, around.
            let at = |a: f32, e: f32, y: f32| v3(q.x + a * q.hx * q.c - e * q.hz * q.s, y, q.z + a * q.hx * q.s + e * q.hz * q.c);
            let ring = [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
            for n in 0..4 {
                let (e, f) = (ring[n], ring[(n + 1) % 4]);
                b.flat(at(e.0, e.1, q.lo), at(f.0, f.1, q.lo), at(f.0, f.1, q.hi), at(e.0, e.1, q.hi));
            }
            let small = min(q.hx, q.hz);
            if high < 13.0 && small > 2.5 && small < 9.0 && dry < 0.5 && (h >> 12 & 255) as f32 * 0.0039 < 1.7 * noise2(q.x / 700.0 + 3.0, q.z / 700.0 + 8.0) - 0.35 {
                // A pitched roof along the longer side.
                b.ink(mat::STONE, [0x7a4a38, 0x5a5552, 0x8a5440, 0x4d5358][(h >> 20 & 3) as usize]);
                let up = small * (0.45 + 0.35 * unit(h));
                let (e, y) = (if h >> 22 & 1 == 0 { 0.55 } else { 1.0 }, q.hi + up);
                let k = |x: f32, z: f32| at(x * 1.05, z * 1.05, q.hi - 0.2);
                let (m, n) = if q.hx > q.hz { (at(-e, 0.0, y), at(e, 0.0, y)) } else { (at(0.0, 1.0 * e, y), at(0.0, -e, y)) };
                let face = |b: &mut Bench, a: V3, c: V3, d: V3| {
                    let n = (c - a).cross(d - a).norm();
                    b.tri(corner(a, n, 0.0, 0.0), corner(c, n, 0.0, 0.0), corner(d, n, 0.0, 0.0));
                };
                if q.hx > q.hz {
                    b.flat(k(-1.0, 1.0), k(1.0, 1.0), n, m);
                    b.flat(k(1.0, -1.0), k(-1.0, -1.0), m, n);
                    face(b, k(1.0, 1.0), k(1.0, -1.0), n);
                    face(b, k(-1.0, -1.0), k(-1.0, 1.0), m);
                } else {
                    b.flat(k(1.0, 1.0), k(1.0, -1.0), n, m);
                    b.flat(k(-1.0, -1.0), k(-1.0, 1.0), m, n);
                    face(b, k(-1.0, 1.0), k(1.0, 1.0), m);
                    face(b, k(1.0, -1.0), k(-1.0, -1.0), n);
                }
            } else {
                b.flat(at(-1.0, 1.0, q.hi), at(1.0, 1.0, q.hi), at(1.0, -1.0, q.hi), at(-1.0, -1.0, q.hi));
                if high > 14.0 && small > 6.0 && (h >> 26 & 1 == 0 || high > 45.0) {
                    self.place = M34::at(-ORIGIN).then(&M34 { x: v3(q.c, 0.0, q.s), y: UP, z: v3(-q.s, 0.0, q.c), t: v3(q.x, 0.0, q.z) });
                    b.at(self.place);
                    self.plant(b, &mut Rng::new(h), v3(-q.hx, q.lo, -q.hz), v3(q.hx, q.hi, q.hz));
                    home(b);
                }
            }
        }
        b.finish(s, MESH + part);
    }
    fn part_of(&self, x: f32, z: f32) -> usize {
        let j = (z >= self.cuts.0) as usize;
        j * 4 + self.cuts.1[j].iter().filter(|c| x >= **c).count()
    }
    /// Cuts a real town so that each part has about as many walls as the others, wherever its middle is.
    fn divide(&mut self) {
        const N: usize = 64;
        let bin = |v: f32| (((v + REACH) * (N as f32 / (2.0 * REACH))).floor() as i32).clamp(0, N as i32 - 1) as usize;
        // Where so much of all lies before it, but not so far out that a part gets too large: it sinks behind the horizon as one.
        let find = |sum: &[f32; N], part: f32, lo: f32, hi: f32| {
            let all: f32 = sum.iter().sum();
            let (mut have, mut k) = (0.0, 0);
            while k < N - 1 && have + sum[k] < all * part {
                have += sum[k];
                k += 1;
            }
            clamp((k as f32 / N as f32 * 2.0 - 1.0) * REACH, lo * REACH, hi * REACH)
        };
        let much = |q: &Plot| if q.corners > 2 { 3.0 * q.corners as f32 + 6.0 } else { 18.0 };
        let mut rows = [0.0f32; N];
        for q in &self.plots[..self.nplots] {
            rows[bin(q.z)] += much(q);
        }
        let cut = find(&rows, 0.5, -0.35, 0.35);
        let mut to = [[0.0f32; 3]; 2];
        for (j, t) in to.iter_mut().enumerate() {
            let mut line = [0.0f32; N];
            for q in &self.plots[..self.nplots] {
                if (q.z >= cut) as usize == j {
                    line[bin(q.x)] += much(q);
                }
            }
            *t = [find(&line, 0.25, -0.75, -0.2), find(&line, 0.5, -0.3, 0.3), find(&line, 0.75, 0.2, 0.75)];
        }
        self.cuts = (cut, to);
    }
    /// Walls along the outline of a house and a roof over it, cut into triangles ear by ear.
    fn raise_ring(&mut self, b: &mut Bench, q: &Plot) {
        let n = (q.corners as usize).min(32);
        let at = |k: usize| self.rings[q.ring as usize + k];
        for k in 0..n {
            let (a, e) = (at(k), at((k + 1) % n));
            b.flat(v3(a[0], q.lo, a[1]), v3(e[0], q.lo, e[1]), v3(e[0], q.hi, e[1]), v3(a[0], q.hi, a[1]));
        }
        let mut left = [0usize; 32];
        for (k, e) in left.iter_mut().enumerate() {
            *e = k;
        }
        let mut m = n;
        let turn = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let mut tries = 0;
        let mut k = 0;
        while m > 2 && tries < 400 {
            tries += 1;
            let (i, j, l) = (left[(k + m - 1) % m], left[k % m], left[(k + 1) % m]);
            let (a, c, d) = (at(i), at(j), at(l));
            // An ear turns the way the outline does and holds no other corner. A bad outline is closed all the same.
            let free = turn(a, c, d) < 0.0 && left[..m].iter().all(|e| {
                let p = at(*e);
                *e == i || *e == j || *e == l || !(turn(a, c, p) < 0.0 && turn(c, d, p) < 0.0 && turn(d, a, p) < 0.0)
            });
            if free || tries > 200 {
                let e = |p: [f32; 2]| corner(v3(p[0], q.hi, p[1]), UP, 0.5, 0.5);
                b.tri(e(a), e(c), e(d));
                for e in k % m..m - 1 {
                    left[e] = left[e + 1];
                }
                m -= 1;
                k = 0;
            } else {
                k = (k + 1) % m;
            }
        }
    }
    pub fn count(&self) -> usize {
        self.n
    }
}

/// The iron tower of Paris: four legs that lean together, two decks, and a mast, all of it lattice.
fn iron(b: &mut Bench, foot: V3, c: f32, s: f32) {
    // How far from the middle the outer edge of a leg is at a height, and how wide the leg.
    let out = |y: f32| 62.0 * exp_neg(y / 92.0) * (1.0 - 0.12 * smooth(0.0, 60.0, y)) + 3.6 * (1.0 - y / 330.0);
    let wide = |y: f32| 25.0 * exp_neg(y / 74.0) + 2.0;
    let at = |a: f32, e: f32, y: f32| foot + v3(a * c - e * s, y, a * s + e * c);
    b.ink(mat::STONE, 0x6b5641);
    let bar = |b: &mut Bench, p: V3, q: V3, r: f32| b.rod(p, q, r, r, 3);
    let steps = [0.0f32, 14.0, 28.0, 42.0, 57.0, 72.0, 87.0, 101.0, 116.0, 132.0, 150.0, 170.0, 192.0, 216.0, 243.0, 274.0];
    for k in 0..steps.len() - 1 {
        let (y0, y1) = (steps[k], steps[k + 1]);
        let r = 1.15 - 0.0028 * y0;
        for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            // Each leg has four edges until they meet.
            let one = y0 >= 116.0;
            let p = |i: usize, y: f32| {
                let (o, w) = (out(y), if one { 0.0 } else { wide(y) });
                let (dx, dz) = ([0.0, w, w, 0.0][i], [0.0, 0.0, w, w][i]);
                at(sx * (o - dx), sz * (o - dz), y)
            };
            for i in 0..if one { 1 } else { 4 } {
                bar(b, p(i, y0), p(i, y1), r);
                if !one {
                    let j = (i + 1) % 4;
                    bar(b, p(i, y0), p(j, y1), r * 0.55);
                    bar(b, p(j, y0), p(i, y1), r * 0.55);
                    bar(b, p(i, y1), p(j, y1), r * 0.6);
                }
            }
        }
        if y0 >= 116.0 {
            let q = |k: usize, y: f32| at([1.0f32, 1.0, -1.0, -1.0][k] * out(y), [1.0f32, -1.0, -1.0, 1.0][k] * out(y), y);
            for i in 0..4 {
                bar(b, q(i, y0), q((i + 1) % 4, y1), r * 0.5);
                bar(b, q((i + 1) % 4, y0), q(i, y1), r * 0.5);
                bar(b, q(i, y1), q((i + 1) % 4, y1), r * 0.5);
            }
        }
    }
    // Arches between the feet, and the decks.
    for i in 0..4 {
        let turn = |a: f32, e: f32, y: f32| if i == 0 { at(a, e, y) } else if i == 1 { at(e, -a, y) } else if i == 2 { at(-a, -e, y) } else { at(-e, a, y) };
        let mut last = turn(-37.0, 56.0, 14.0);
        for k in 1..=10 {
            let t = k as f32 / 10.0;
            let p = turn(mix(-37.0, 37.0, t), mix(56.0, 40.0, sin(t * PI)), 14.0 + 36.0 * sin(t * PI));
            bar(b, last, p, 0.9);
            last = p;
        }
    }
    for (y, h, o) in [(56.0f32, 5.0f32, 36.0f32), (115.0, 4.5, 21.0), (274.0, 5.0, 8.5)] {
        let q = [at(-o, o, y), at(o, o, y), at(o, -o, y), at(-o, -o, y)];
        for i in 0..4 {
            let (p, n) = (q[i], q[(i + 1) % 4]);
            b.flat(p, n, n + UP * h, p + UP * h);
        }
        b.flat(q[0] + UP * h, q[1] + UP * h, q[2] + UP * h, q[3] + UP * h);
        b.flat(q[3], q[2], q[1], q[0]);
    }
    b.rod(at(0.0, 0.0, 279.0), at(0.0, 0.0, 330.0), 2.4, 0.4, 6);
}
/// A stretch of a bridge: the road, its sides with a rail, what is below, and a pier where it ends.
fn span(b: &mut Bench, a: V3, e: V3, wide: f32, rail: bool, pier: f32, color: u32) {
    let d = e - a;
    let side = v3(-d.z, 0.0, d.x).norm() * (wide * 0.5);
    b.ink(if rail { mat::STONE } else { mat::ROAD }, if rail { 0x5f5448 } else { 0x4a4b4e });
    b.flat(a + side, a - side, e - side, e + side);
    b.ink(if color == 0x9d9a92 { mat::STONE } else { mat::WORK }, color);
    let (up, down) = (UP * 1.0, UP * -1.9);
    for s in [-1.0f32, 1.0] {
        let k = side * s;
        if s > 0.0 {
            b.flat(e + k + down, a + k + down, a + k + up, e + k + up);
            b.flat(a + k * 0.95, e + k * 0.95, e + k * 0.95 + up, a + k * 0.95 + up);
        } else {
            b.flat(a + k + down, e + k + down, e + k + up, a + k + up);
            b.flat(e + k * 0.95, a + k * 0.95, a + k * 0.95 + up, e + k * 0.95 + up);
        }
    }
    b.flat(a - side + down, a + side + down, e + side + down, e - side + down);
    if pier < 9000.0 {
        let (u, v) = (d * (1.6 / d.len()), side * 0.68);
        let (lo, hi) = (UP * (pier - e.y), down);
        let q = [e - u - v, e + u - v, e + u + v, e - u + v];
        for k in 0..4 {
            let (p, n) = (q[k], q[(k + 1) % 4]);
            b.flat(n + lo, p + lo, p + hi, n + hi);
        }
    }
}
fn home(b: &mut Bench) {
    b.at(M34::at(-ORIGIN));
}
/// The next step of a tower is a little narrower, now and then much.
fn cx_shift(w: &mut f32, r: &mut Rng) {
    *w *= if r.f() < 0.25 { r.range(0.55, 0.7) } else { r.range(0.76, 0.96) };
}
/// Walls around an outline that may be another at the top, and a roof over it. The outline goes round as `walls` does.
fn ring(b: &mut Bench, p: &[(f32, f32)], q: &[(f32, f32)], y0: f32, y1: f32) {
    let n = p.len();
    for k in 0..n {
        let e = (k + 1) % n;
        if abs(p[k].0 - p[e].0) + abs(p[k].1 - p[e].1) > 0.05 {
            b.flat(v3(p[k].0, y0, p[k].1), v3(p[e].0, y0, p[e].1), v3(q[e].0, y1, q[e].1), v3(q[k].0, y1, q[k].1));
        }
    }
    for k in 1..n - 1 {
        let c = |k: usize| corner(v3(q[k].0, y1, q[k].1), UP, 0.5, 0.5);
        b.tri(c(0), c(k), c(k + 1));
    }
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

//! The land: heights in cells of 24 metres, and rays that leap over it by the highest point of ever larger cells.

use crate::frame::Live;
use crate::gpu::*;
use crate::math::*;
use crate::places::*;

pub const N: usize = 2048;
const HALF: f32 = 1024.0;
pub const LEVELS: u32 = 9;
/// Where each level of the pyramid begins; level 1 has cells of two by two.
const fn start(level: u32) -> u32 {
    let mut s = 0;
    let mut k = 1;
    while k < level {
        s += (N as u32 >> k) * (N as u32 >> k);
        k += 1;
    }
    s
}
/// Metres in which the ground falls away from a level line, times the square of the distance.
pub const ROUND: f32 = 0.5 / 6_371_000.0;

#[repr(C, align(16))]
pub struct Land {
    /// The heights of the four corners of each cell, 16 bits each.
    pub quad: [[u32; 2]; N * N],
    /// How much water has run through the four corners.
    pub flow: [u32; N * N],
    pub most: [u32; 1_400_000],
    /// Of a real place: its streets and parks, a byte for every three and a half metres around the middle, and its woods, a
    /// byte for every forty-eight metres of all of it.
    pub streets: [u32; SQ * SQ / 4],
    pub grove: [u32; 1024 * 1024 / 4],
    /// The tunnel: its axes, with `z` pointing back to its first mouth, where its floor begins, and how long it is.
    pub tube: M34,
    pub long: f32,
    /// Where things are on this island.
    pub chart: Chart,
}

/// Where a ray is inside the rock that the tunnel leaves out: from when until when.
#[inline(always)]
fn hollow(land: &Land, o: V3, d: V3) -> (f32, f32) {
    let t = &land.tube;
    let (p, w) = (t.back(o - t.t), t.back(d));
    let q = |x: f32| if abs(x) < 1e-6 { if x < 0.0 { -1e6 } else { 1e6 } } else { 1.0 / x };
    let i = v3(q(w.x), q(w.y), q(w.z));
    let slab = |half: f32, high: f32, z0: f32, z1: f32| {
        let (ax, bx) = ((-half - p.x) * i.x, (half - p.x) * i.x);
        let (ay, by) = ((-9.0 - p.y) * i.y, (high - p.y) * i.y);
        let (az, bz) = ((z0 - p.z) * i.z, (z1 - p.z) * i.z);
        (max(max(min(ax, bx), min(ay, by)), min(az, bz)), min(min(max(ax, bx), max(ay, by)), max(az, bz)))
    };
    let (a, b) = slab(TUBE_W + 9.0, TUBE_H + 9.0, -land.long - 20.0, 20.0);
    let (c, e) = slab(HALL_W + 9.0, HALL_H + 9.0, -0.5 * land.long - HALL - 9.0, -0.5 * land.long + HALL + 9.0);
    if b > a {
        if e > c { (min(a, c), max(b, e)) } else { (a, b) }
    } else if e > c {
        (c, e)
    } else {
        (1e9, 1e9)
    }
}
/// Whether a place is inside the tunnel: how far to the right, how high over its floor, and how far along.
pub fn inside(land: &Land, p: V3) -> Option<V3> {
    let q = land.tube.back(p - land.tube.t);
    let (s, m) = (-q.z, 0.5 * land.long);
    let hall = abs(s - m) < HALL && abs(q.x) < HALL_W && q.y < HALL_H;
    if q.y > -4.0 && (hall || s > -10.0 && s < land.long + 10.0 && abs(q.x) < TUBE_W && q.y < TUBE_H) { Some(v3(q.x, q.y, s)) } else { None }
}
/// The ground under a place: the land, the sea, or the floor of the tunnel.
pub fn under(land: &Land, p: V3) -> f32 {
    match inside(land, p) {
        Some(q) => p.y - q.y / land.tube.y.y,
        None => max(height(land, p.x, p.z), 0.0),
    }
}

#[inline(always)]
pub fn cell(land: &Land, x: f32, z: f32) -> (usize, f32, f32) {
    let _ = land;
    let (u, v) = (clamp(x * (1.0 / CELL) + HALF, 0.0, 2046.99), clamp(z * (1.0 / CELL) + HALF, 0.0, 2046.99));
    let (i, j) = (u.floor(), v.floor());
    ((j as i32 as u32 * N as u32 + i as i32 as u32) as usize, u - i, v - j)
}
#[inline(always)]
pub fn height(land: &Land, x: f32, z: f32) -> f32 {
    let (k, u, v) = cell(land, x, z);
    let q = land.quad[k];
    gpu_pair(q[0], q[1], u, v) * HIGH - LOW
}
#[inline(always)]
pub fn wetness(land: &Land, x: f32, z: f32) -> f32 {
    let (k, u, v) = cell(land, x, z);
    let q = land.flow[k];
    gpu_tri(q, q, u, v, 0.0)
}
/// Where woods grow, from none to one: the card paints them by this, and the trees around the eye stand by it.
#[inline(always)]
pub fn woods(x: f32, z: f32) -> f32 {
    noise2(x * (1.0 / 2300.0) + 31.0, z * (1.0 / 2300.0) + 17.0) * 0.40 + noise2(x * (1.0 / 610.0) + 5.0, z * (1.0 / 610.0)) * 0.36 + noise2(x * (1.0 / 150.0), z * (1.0 / 150.0) + 9.0) * 0.24
}
/// How many points the picture of the streets has along each side, and how far it reaches.
pub const SQ: usize = 4096;
pub const TOWN: f32 = 7168.0;
#[inline(always)]
fn byte_of(l: &[u32], k: u32) -> u32 {
    l[(k >> 2) as usize] >> ((k & 3) * 8) & 255
}
/// What the map says of a place in a real town: how far inside a road it is, half at its edge; what road that is; how near the
/// middle of a large one; and what lies there otherwise: 0 yards or open country, 1 grass, 2 a wood, 3 a pitch,
/// 4 bare ground in a town.
#[inline(always)]
pub fn paved(land: &Land, x: f32, z: f32) -> (f32, u32, f32, u32) {
    let k = SQ as f32 / (2.0 * TOWN);
    let (u, v) = ((x + TOWN) * k - 0.5, (z + TOWN) * k - 0.5);
    if u < 0.0 || v < 0.0 || u > SQ as f32 - 2.0 || v > SQ as f32 - 2.0 {
        return (0.0, 0, 0.0, 0);
    }
    let (i, j) = (u.floor(), v.floor());
    let at = j as i32 as u32 * SQ as u32 + i as i32 as u32;
    let q = [byte_of(&land.streets, at), byte_of(&land.streets, at + 1), byte_of(&land.streets, at + SQ as u32), byte_of(&land.streets, at + SQ as u32 + 1)];
    let (fx, fy) = (u - i, v - j);
    let w = [(1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy];
    let (mut edge, mut mid, mut road) = (0.0, 0.0, 0u32);
    let mut part = [0.0; 5];
    let mut n = 0;
    while n < 4 {
        let (e, l) = (q[n] >> 4, q[n] & 15);
        edge += e as i32 as f32 * w[n];
        if l >= 5 {
            road = if l > road { l } else { road };
            mid += if l >= 8 { (l - 8) as i32 as f32 * w[n] } else { 0.0 };
        } else {
            part[l as usize] += w[n];
        }
        n += 1;
    }
    // What most of the four points around are, which cuts the corners of their squares.
    let mut lies = 0u32;
    let mut k = 1u32;
    while k < 5 {
        lies = if part[k as usize] > part[lies as usize] { k } else { lies };
        k += 1;
    }
    (edge * (1.0 / 15.0), if road > 8 { 8 } else { road }, mid * (1.0 / 7.0), lies)
}
/// Where trees stand close together: on the islands as `woods` has it, on the earth as the map does.
#[inline(always)]
pub fn growth(land: &Land, x: f32, z: f32) -> f32 {
    let wild = woods(x, z);
    if land.chart.real == 0 {
        return wild;
    }
    let near = max(abs(x), abs(z)) < TOWN - 8.0;
    let g = if near { if paved(land, x, z).3 == 2 { 1.0 } else { 0.0 } } else {
        let (u, v) = (clamp((x + 24576.0) * (1.0 / 48.0), 0.0, 1022.0), clamp((z + 24576.0) * (1.0 / 48.0), 0.0, 1022.0));
        let (i, j) = (u.floor(), v.floor());
        let at = j as i32 as u32 * 1024 + i as i32 as u32;
        let q = |k: u32| byte_of(&land.grove, k) as i32 as f32 * (1.0 / 255.0);
        mix(mix(q(at), q(at + 1), u - i), mix(q(at + 1024), q(at + 1025), u - i), v - j)
    };
    0.28 + 0.40 * g + (wild - 0.5) * 0.22
}
/// The way up from the ground, looked at over `s` metres.
#[inline(always)]
pub fn upward(land: &Land, x: f32, z: f32, s: f32) -> V3 {
    let (a, b) = (height(land, x + s, z) - height(land, x - s, z), height(land, x, z + s) - height(land, x, z - s));
    v3(-a, 2.0 * s, -b).norm()
}

/// Follows a ray to the ground. `eye` is where rays start in the world, and `o` where this one does, counted from
/// there. Gives how far it goes, or `far`. `fine` is how large a point of the picture is at a distance of one.
#[inline(always)]
pub fn march(land: &Land, eye: V3, o: V3, d: V3, near: f32, far: f32, fine: f32, any: bool) -> f32 {
    let k = 1.0 / CELL;
    let (ox, oz) = ((eye.x + o.x) * k + HALF, (eye.z + o.z) * k + HALF);
    let (dx, dz) = (d.x * k, d.z * k);
    let oy = eye.y + o.y;
    let bend = ROUND * (1.0 - d.y * d.y);
    let q = |x: f32| if abs(x) < 1e-7 { if x < 0.0 { -1e7 } else { 1e7 } } else { 1.0 / x };
    let (ix, iz) = (q(dx), q(dz));
    // Where the ray is over the map, and lower than the highest mountain.
    let (a, b) = ((1.0 - ox) * ix, (2046.0 - ox) * ix);
    let (c, e) = ((1.0 - oz) * iz, (2046.0 - oz) * iz);
    let mut t = max(near, max(min(a, b), min(c, e)));
    let mut end = min(far, min(max(a, b), max(c, e)));
    let roof = 2900.0;
    if oy > roof {
        if d.y >= 0.0 {
            return far;
        }
        t = max(t, (oy - roof) / -d.y * 0.98);
    } else if d.y > 0.0 {
        end = min(end, (roof - oy) / d.y);
    }
    if t >= end {
        return far;
    }
    let y = |t: f32| oy + d.y * t + t * t * bend;
    let ground = |t: f32| {
        let (u, v) = (clamp(ox + dx * t, 0.0, 2046.99), clamp(oz + dz * t, 0.0, 2046.99));
        let (i, j) = (u.floor(), v.floor());
        let q = land.quad[(j as i32 as u32 * N as u32 + i as i32 as u32) as usize];
        gpu_pair(q[0], q[1], u - i, v - j) * HIGH - LOW
    };
    let (sx, sz) = (if dx > 0.0 { 1.0 } else { 0.0 }, if dz > 0.0 { 1.0 } else { 0.0 });
    let (gone, again) = hollow(land, eye + o, d);
    let mut level = 5u32;
    let mut steps = 0;
    let mut over = t;
    let mut out = far;
    while steps < 220 {
        steps += 1;
        if t >= gone && t < again {
            // Through the tunnel, where the land does not count.
            t = again + 0.01;
            over = t;
            level = 2;
        }
        if t >= end {
            break;
        }
        let size = (1u32 << level) as i32 as f32;
        let (px, pz) = (ox + dx * t, oz + dz * t);
        let (cx, cz) = ((px / size).floor(), (pz / size).floor());
        // Where the ray leaves this cell.
        let tx = ((cx + sx) * size - ox) * ix;
        let tz = ((cz + sz) * size - oz) * iz;
        let next = min(min(tx, tz) + 0.0006 * (1.0 + t * 1e-4) * CELL, end);
        let next = max(next, t + 0.01);
        let next = if t < gone && next > gone { gone } else { next };
        let low = min(y(t), y(next));
        let base = clamp(cx, 0.0, 2047.0) as i32 as u32;
        let row = clamp(cz, 0.0, 2047.0) as i32 as u32;
        // Cells smaller than a point of the picture need no closer look.
        let least = if t * fine > 48.0 { if t * fine > 96.0 { 2 } else { 1 } } else { 0 };
        if level > least {
            let w = N as u32 >> level;
            let top = land.most[(start_of(level) + min_u(row, w - 1) * w + min_u(base, w - 1)) as usize] as i32 as f32 * (HIGH / 65535.0) - LOW;
            if low > top {
                over = next;
                t = next;
                level = min_u(level + 1, LEVELS);
            } else {
                level -= 1;
            }
            continue;
        }
        let h = ground(next);
        if y(next) < h {
            // Between here and there: closer by halves, then along the line.
            let (mut a, mut b) = (over, next);
            let mut n = 0;
            while n < if any { 1 } else { 5 } {
                let m = (a + b) * 0.5;
                if y(m) < ground(m) { b = m } else { a = m }
                n += 1;
            }
            let (up, under) = (max(y(a) - ground(a), 0.0), max(ground(b) - y(b), 1e-4));
            out = a + (b - a) * (up / (up + under));
            break;
        }
        over = next;
        t = next;
        level += 1;
    }
    out
}
#[inline(always)]
fn min_u(a: u32, b: u32) -> u32 {
    if a < b { a } else { b }
}
/// The sum of all smaller levels, which is a row of powers of four.
#[inline(always)]
fn start_of(level: u32) -> u32 {
    let n = N as u32 >> level;
    ((N * N) as u32 - n * n * 4) / 3
}

impl Land {
    /// Takes in the picture of the land: three bytes for each corner.
    #[inline(never)]
    pub fn take(&mut self, px: &[u32]) {
        let (a, b) = (v3(TUBE_A.0, TUBE_A.1, TUBE_A.2), v3(TUBE_B.0, TUBE_B.1, TUBE_B.2));
        self.tube = M34 { t: a, ..M34::facing(b - a, UP) };
        self.long = (b - a).len();
        if self.chart.real != 0 {
            // Nowhere.
            (self.tube.t.y, self.long) = (-90_000.0, 0.0);
        }
        let h = |i: usize, j: usize| {
            let q = px[j.min(N - 1) * N + i.min(N - 1)];
            (q & 255) << 8 | q >> 8 & 255
        };
        let f = |i: usize, j: usize| px[j.min(N - 1) * N + i.min(N - 1)] >> 16 & 255;
        for j in 0..N {
            for i in 0..N {
                let k = j * N + i;
                self.quad[k] = [h(i, j) | h(i + 1, j) << 16, h(i, j + 1) | h(i + 1, j + 1) << 16];
                self.flow[k] = f(i, j) | f(i + 1, j) << 8 | f(i, j + 1) << 16 | f(i + 1, j + 1) << 24;
            }
        }
        for level in 1..=LEVELS {
            let (w, s) = (N >> level, start(level) as usize);
            for j in 0..w {
                for i in 0..w {
                    let v = if level == 1 {
                        let mut v = 0;
                        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let q = self.quad[(j * 2 + b) * N + i * 2 + a];
                            v = v.max((q[0] & 0xffff).max(q[0] >> 16)).max((q[1] & 0xffff).max(q[1] >> 16));
                        }
                        v
                    } else {
                        let (p, q) = (N >> (level - 1), start(level - 1) as usize);
                        let g = |a: usize, b: usize| self.most[q + (j * 2 + b) * p + i * 2 + a];
                        g(0, 0).max(g(1, 0)).max(g(0, 1).max(g(1, 1)))
                    };
                    self.most[s + j * w + i] = v;
                }
            }
        }
    }
}

/// How far a ray from `o` goes until it meets the sea.
#[inline(always)]
pub fn sea_at(eye_y: f32, d: V3, far: f32) -> f32 {
    // y(t) = eye + d.y t + ROUND t t = 0
    let a = ROUND * (1.0 - d.y * d.y);
    let q = d.y * d.y - 4.0 * a * eye_y;
    if d.y >= 0.0 || q <= 0.0 || eye_y <= 0.0 {
        return far;
    }
    min(2.0 * eye_y / (-d.y + q.sqrt()), far)
}
#[inline(always)]
pub fn world(live: &Live, p: V3) -> V3 {
    live.cam.t + p
}

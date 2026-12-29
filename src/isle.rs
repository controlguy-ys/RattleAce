//! How land is made: noise that raises it, rain that washes it out, and level ground for what people have built. The
//! island that comes with the game is made from these once, by `make_land.rs`. Every other number makes one of its own
//! in the browser, in steps short enough for a bar to move.

use crate::gpu::{gpu_exp, gpu_log2};
use crate::math::*;
use crate::places::*;

// ---------------------------------------------------------------- shapes
/// Noise with its slope, for ridges that carve each other.
fn slopes(x: f32, y: f32) -> (f32, f32, f32) {
    let (xi, yi) = (ifloor(x), ifloor(y));
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let (u, v) = (fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0), fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0));
    let (du, dv) = (30.0 * fx * fx * (fx * (fx - 2.0) + 1.0), 30.0 * fy * fy * (fy * (fy - 2.0) + 1.0));
    let (a, b, c, d) = (unit(hash2(xi, yi)), unit(hash2(xi + 1, yi)), unit(hash2(xi, yi + 1)), unit(hash2(xi + 1, yi + 1)));
    let (k1, k2, k4) = (b - a, c - a, a - b - c + d);
    (a + k1 * u + k2 * v + k4 * u * v, du * (k1 + k4 * v), dv * (k2 + k4 * u))
}
/// Hills whose steep sides are smooth, as after long weather.
pub fn worn(x: f32, y: f32, octaves: i32) -> f32 {
    let (mut s, mut a, mut dx, mut dy) = (0.0, 0.5, 0.0, 0.0);
    let (mut x, mut y) = (x, y);
    for _ in 0..octaves {
        let (n, p, q) = slopes(x, y);
        dx += p * a;
        dy += q * a;
        s += a * n / (1.0 + 1.6 * (dx * dx + dy * dy));
        a *= 0.5;
        (x, y) = (1.6 * x + 1.2 * y + 3.1, -1.2 * x + 1.6 * y + 7.7);
    }
    s
}
pub fn ridges(x: f32, y: f32, octaves: i32) -> f32 {
    let (mut s, mut a, mut w) = (0.0, 0.5, 1.0);
    let (mut x, mut y) = (x, y);
    for _ in 0..octaves {
        let n = 1.0 - abs(noise2(x, y) * 2.0 - 1.0);
        let n = n * n * w;
        s += n * a;
        w = sat(n * 1.9);
        a *= 0.5;
        (x, y) = (1.6 * x + 1.2 * y + 5.3, -1.2 * x + 1.6 * y + 1.9);
    }
    s
}
/// Level ground for a place where people have built.
pub fn level(h: f32, x: f32, z: f32, q: &Place) -> f32 {
    let (dx, dz) = (x - q.x, z - q.z);
    let most = q.long + q.wide + q.soft;
    if dx * dx + dz * dz > most * most {
        // Rounded as below, since the rain makes much of little.
        return mix(q.high, h, 1.0);
    }
    let (s, c) = (sin(q.turn), cos(q.turn));
    // Along the runway, and across it.
    let (a, b) = (abs(dx * s - dz * c) - q.long, abs(dx * c + dz * s) - q.wide);
    let d = (max(a, 0.0) * max(a, 0.0) + max(b, 0.0) * max(b, 0.0)).sqrt();
    mix(q.high, h, smooth(0.0, q.soft, d))
}
/// The same after the rain, which has gnawed at the edges only.
pub fn again(q: &Place) -> Place {
    Place { wide: q.wide * 0.9, long: q.long * 0.97, soft: q.soft * 0.35, ..*q }
}
/// The bed of the river through the city.
pub fn bed(h: f32, x: f32, z: f32) -> f32 {
    if x < MOUTH || x > SPRING {
        return h;
    }
    if abs(z - 12.05) > 1.0 {
        return mix(-11.0, h, 1.0);
    }
    let (a, b) = bends(x);
    let (mid, slope) = river(sin(a), sin(b), cos(a), cos(b));
    let half = RIVER * 0.001 * smooth(SPRING, SPRING - 1.6, x);
    let d = abs(z - mid) / (1.0 + slope * slope).sqrt() - half;
    mix(-11.0, h, smooth(0.0, 0.034, d))
}
/// How far a place is from a line in the plane, and how far along it.
pub fn beside(x: f32, z: f32, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let t = clamp(((x - a.0) * dx + (z - a.1) * dz) / (dx * dx + dz * dz), 0.0, 1.0);
    let (ex, ez) = (x - a.0 - dx * t, z - a.1 - dz * t);
    ((ex * ex + ez * ez).sqrt(), t)
}
/// The open mine, cut in steps from its brim down.
pub fn pit(h: f32, x: f32, z: f32, mid: (f32, f32), brim: f32) -> f32 {
    let (_, _, wide, deep) = MINE;
    let r = ((x - mid.0) * (x - mid.0) + (z - mid.1) * (z - mid.1) * 1.35).sqrt();
    if r >= wide {
        return h;
    }
    let steps = 7.0;
    let t = (1.0 - r / wide) * steps;
    let t = (t.floor() + smooth(0.55, 1.0, t - t.floor())) / steps;
    min(h, brim - deep * min(t * 1.35, 1.0))
}

// ---------------------------------------------------------------- weather
/// A square of land: for each corner how high it is, in cells, so that slopes are slopes, and how much water ran there.
pub struct Field<'a> {
    pub n: usize,
    pub q: &'a mut [[f32; 2]],
}
/// How far a bite of the water reaches, and how it is spread over the cells around it.
const R: i32 = 3;
pub struct Brush {
    list: [(i32, i32, f32); 49],
    n: usize,
}
impl Brush {
    pub fn new() -> Brush {
        let mut b = Brush { list: [(0, 0, 0.0); 49], n: 0 };
        let mut sum = 0.0;
        for j in -R..=R {
            for i in -R..=R {
                let w = max(0.0, R as f32 - ((i * i + j * j) as f32).sqrt());
                if w > 0.0 {
                    b.list[b.n] = (i, j, w);
                    b.n += 1;
                    sum += w;
                }
            }
        }
        for q in b.list[..b.n].iter_mut() {
            q.2 /= sum;
        }
        b
    }
}
impl Field<'_> {
    fn at(&self, x: f32, y: f32) -> (f32, f32, f32) {
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f32, y - j as f32);
        let k = j * self.n + i;
        let (a, b, c, d) = (self.q[k][0], self.q[k + 1][0], self.q[k + self.n][0], self.q[k + self.n + 1][0]);
        (mix(mix(a, b, u), mix(c, d, u), v), mix(b - a, d - c, v), mix(c - a, d - b, u))
    }
    /// Lets drops run downhill for up to `life` cells. They take soil where they are quick and leave it where they are slow.
    pub fn rain(&mut self, rng: &mut Rng, drops: usize, life: u32, brush: &Brush) {
        let n = self.n;
        let edge = (n - 6) as f32;
        for _ in 0..drops {
            let (mut x, mut y) = (rng.range(5.0, edge), rng.range(5.0, edge));
            if self.at(x, y).0 < 0.1 {
                continue;
            }
            let (mut dx, mut dy, mut speed, mut water, mut mud) = (0.0f32, 0.0f32, 1.0f32, 1.0f32, 0.0f32);
            for _ in 0..life {
                let (i, j) = (x as usize, y as usize);
                let (u, v) = (x - i as f32, y - j as f32);
                let (h, gx, gy) = self.at(x, y);
                dx = dx * 0.08 - gx * 0.92;
                dy = dy * 0.08 - gy * 0.92;
                let l = (dx * dx + dy * dy).sqrt();
                if l < 1e-6 {
                    break;
                }
                (dx, dy) = (dx / l, dy / l);
                (x, y) = (x + dx, y + dy);
                if x < 5.0 || y < 5.0 || x > edge || y > edge {
                    break;
                }
                let next = self.at(x, y).0;
                let fall = next - h;
                let k = j * n + i;
                self.q[k][1] += water;
                let room = max(-fall, 0.008) * speed * water * 3.2;
                if mud > room || fall > 0.0 {
                    let give = if fall > 0.0 { min(fall, mud) } else { (mud - room) * 0.3 };
                    mud -= give;
                    self.q[k][0] += give * (1.0 - u) * (1.0 - v);
                    self.q[k + 1][0] += give * u * (1.0 - v);
                    self.q[k + n][0] += give * (1.0 - u) * v;
                    self.q[k + n + 1][0] += give * u * v;
                } else {
                    let take = min((room - mud) * 0.28, -fall);
                    for (a, b, w) in &brush.list[..brush.n] {
                        let q = ((j as i32 + b) as usize) * n + (i as i32 + a) as usize;
                        self.q[q][0] -= take * w;
                    }
                    mud += take;
                }
                speed = max(speed * speed - fall * 4.0, 0.0).sqrt();
                water *= 0.985;
                if next < -0.5 {
                    break;
                }
            }
        }
    }
    /// Lets slopes slide that are steeper than rock can stand.
    pub fn slide(&mut self, times: usize, most: f32) {
        let n = self.n;
        for _ in 0..times {
            for j in 1..n - 1 {
                for i in 1..n - 1 {
                    let k = j * n + i;
                    let (mut low, mut at) = (0.0, k);
                    for q in [k - 1, k + 1, k - n, k + n] {
                        let d = self.q[k][0] - self.q[q][0];
                        if d > low {
                            (low, at) = (d, q);
                        }
                    }
                    if low > most {
                        let m = (low - most) * 0.25;
                        self.q[k][0] -= m;
                        self.q[at][0] += m;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- an island for a number
/// Land that stays as it is on every island, since missions and courses are flown there: stretches with a width, in
/// kilometres. The lake, the gorge, the fjord with the old laboratory, the tunnel, the enemy's valley and the harbor.
static KEPT: [(f32, f32, f32, f32, f32); 6] = [(0.6, -12.8, 6.0, -12.4, 3.0), (6.5, -12.2, 8.2, -17.6, 1.7), (-13.0, -15.6, -8.0, -11.9, 2.0), (-8.0, -11.8, -4.2, -9.0, 1.7), (-4.4, -9.6, -2.4, -6.7, 1.9), (-12.5, 12.9, -4.2, 11.9, 2.2)];
/// Water that has to be there: under the carrier, where ships go, and where cruise missiles come from.
static WET: [(f32, f32, f32, f32, f32); 7] = [(8.5, 23.5, 7.5, 26.0, 2.2), (-24.0, 21.5, -6.2, 12.6, 0.8), (6.0, 27.0, 30.0, 12.0, 0.8), (-30.0, 14.0, 2.0, 29.0, 0.8), (27.0, 2.0, 24.0, -26.0, 0.8), (-22.0, -16.0, -10.0, -30.0, 0.8), (-9.0, 13.0, -11.0, 17.5, 1.2)];
/// Land that has to be there: under the airfield, the city and its harbor, the radar and the way to it.
static DRY: [(f32, f32, f32, f32, f32); 6] = [(8.9, 13.4, 10.1, 9.6, 1.6), (0.6, 12.0, 2.6, 12.0, 4.4), (-3.35, 9.6, -2.6, 9.9, 0.9), (-3.0, -7.9, 5.6, -4.6, 2.0), (5.6, -4.6, 7.4, -1.2, 1.4), (1.6, 8.0, 5.6, -4.6, 1.5)];

fn close_to(list: &[(f32, f32, f32, f32, f32)], x: f32, z: f32) -> f32 {
    let mut d = 1e9;
    for q in list {
        d = min(d, beside(x, z, (q.0, q.1), (q.2, q.3)).0 - q.4);
    }
    d
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Range {
    a: (f32, f32),
    b: (f32, f32),
    wide: f32,
    high: f32,
}
/// What the number says about an island as a whole.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Shape {
    off: [(f32, f32); 10],
    /// How large it is, how its coast swings in and out, and how ragged it is.
    size: f32,
    swing: [(f32, f32); 3],
    ragged: f32,
    warp: f32,
    ranges: [Range; 5],
    /// Bays that the sea has taken: where, and how wide.
    bites: [(f32, f32, f32); 4],
    /// Peaks against round hills, and how high the lowlands roll.
    alpine: f32,
    hills: f32,
    fjords: f32,
    isles: f32,
    /// A volcano: where, how wide and how high; none when it has no height.
    cone: (f32, f32, f32, f32),
}
impl Shape {
    pub fn new(seed: u32) -> Shape {
        let mut r = Rng::new(seed.wrapping_mul(2_654_435) ^ 0x5bd1_e995);
        for _ in 0..8 {
            r.next();
        }
        let mut off = [(0.0, 0.0); 10];
        for q in off.iter_mut() {
            *q = (r.range(-400.0, 400.0), r.range(-400.0, 400.0));
        }
        let none = Range { a: (0.0, 0.0), b: (0.0, 1.0), wide: 1.0, high: 0.0 };
        let mut ranges = [none; 5];
        // One in the north, since the lake and the tunnel lie in mountains. Up to three more, anywhere.
        ranges[0] = Range { a: (r.range(-15.0, -10.0), r.range(-13.0, -8.0)), b: (r.range(8.0, 15.0), r.range(-14.0, -7.0)), wide: r.range(3.8, 8.0), high: r.range(0.75, 1.1) };
        ranges[1] = Range { a: (2.4, -4.2), b: (7.2, -4.8), wide: 2.4, high: r.range(0.5, 0.8) };
        let many = r.f();
        for k in 2..5 {
            if r.f() < 0.25 + 0.75 * many {
                let (a, d, l, t) = (r.range(0.0, TAU), r.range(6.0, 15.0), r.range(2.0, 9.0), r.range(0.0, PI));
                let (x, z) = (sin(a) * d, cos(a) * d - 1.0);
                ranges[k] = Range { a: (x - sin(t) * l, z - cos(t) * l), b: (x + sin(t) * l, z + cos(t) * l), wide: r.range(2.6, 7.0), high: r.range(0.55, 1.4) };
            }
        }
        let mut cone = (0.0, 0.0, 1.0, 0.0);
        if r.f() < 0.45 {
            // Clear of the city and the airfield, on land or in the sea before it.
            for _ in 0..40 {
                let (a, d) = (r.range(0.0, TAU), r.range(5.0, 19.0));
                let c = (sin(a) * d, cos(a) * d);
                let wide = r.range(3.8, 5.6);
                if close_to(&DRY[..3], c.0, c.1) > wide * 0.95 && close_to(&KEPT, c.0, c.1) > wide * 0.75 && close_to(&WET, c.0, c.1) > wide * 0.6 {
                    cone = (c.0, c.1, wide, r.range(1250.0, 2300.0));
                    break;
                }
            }
        }
        let mut bites = [(0.0, 0.0, 0.0); 4];
        let many = r.f();
        for q in bites.iter_mut() {
            if r.f() < many {
                let (a, d) = (r.range(0.0, TAU), r.range(9.5, 18.0));
                *q = (sin(a) * d, cos(a) * d, r.range(1.8, 5.0));
            }
        }
        Shape {
            off,
            bites,
            size: r.range(14.6, 19.5),
            swing: [(r.range(0.0, 0.20), r.range(0.0, TAU)), (r.range(0.02, 0.26), r.range(0.0, TAU)), (r.range(0.02, 0.17), r.range(0.0, TAU))],
            ragged: r.range(4.0, 11.0),
            warp: r.range(5.0, 9.0),
            ranges,
            alpine: r.range(0.25, 1.0),
            hills: r.range(150.0, 520.0),
            fjords: if r.f() < 0.6 { r.range(0.5, 1.0) } else { 0.0 },
            isles: if r.f() < 0.55 { r.range(0.5, 1.0) } else { 0.0 },
            cone,
        }
    }
    /// The land before the rain, in metres; places in kilometres.
    fn raw(&self, x: f32, z: f32) -> f32 {
        let o = &self.off;
        let (wx, wz) = (fbm(x * 0.13 + o[0].0, z * 0.13 + o[0].1, 5) - 0.5, fbm(x * 0.13 + o[1].0, z * 0.13 + o[1].1, 5) - 0.5);
        let (px, pz) = (x + wx * self.warp, z + wz * self.warp);
        // How far out, against how far the coast is that way.
        let r = (px * px + pz * pz).sqrt() + 1e-3;
        let (c, s) = (px / r, pz / r);
        let (c2, s2) = (c * c - s * s, 2.0 * c * s);
        let (c3, s3) = (c * c2 - s * s2, s * c2 + c * s2);
        let mut coast = 1.0;
        for (k, (a, b)) in [(c, s), (c2, s2), (c3, s3)].iter().enumerate() {
            let (much, turn) = self.swing[k];
            coast += much * (a * cos(turn) + b * sin(turn));
        }
        let shore = fbm(x * 0.35 + o[2].0, z * 0.35 + o[2].1, 5) - 0.5;
        let out = r * 17.5 / (self.size * coast);
        let mut land = 1.0 - smooth(14.5, 20.5, out + shore * self.ragged);
        if self.isles > 0.0 && r > 12.0 {
            let n = fbm(x * 0.22 + o[3].0, z * 0.22 + o[3].1, 5);
            land = max(land, self.isles * smooth(0.56, 0.72, n) * smooth(23.0, 20.5, r));
        }
        for q in &self.bites {
            if q.2 > 0.0 {
                let (dx, dz) = (px - q.0, pz - q.1);
                land -= 1.3 * gpu_exp(-(dx * dx + dz * dz) / (q.2 * q.2));
            }
        }
        land *= smooth(23.8, 20.6, max(abs(x), abs(z)) - shore * 7.0);
        land = max(land, 0.47 * smooth(2.6, 0.0, close_to(&DRY, x, z)));
        // A wide bay in the south-west, with the harbor in it.
        let (bx, bz) = (px - BAY.0, pz - BAY.1);
        land -= 1.15 * gpu_exp(-(bx * bx * 0.9 + bz * bz * 1.3) * 0.040);
        let floor = land;
        land -= 1.6 * smooth(1.8, 0.0, close_to(&WET, x, z));
        // Mountains keep off the airfield and the city.
        let open = smooth(0.4, 4.2, close_to(&DRY[..3], x, z));
        let mut mount = 0.0;
        for q in &self.ranges {
            if q.high > 0.0 {
                let (d, t) = beside(px, pz, q.a, q.b);
                mount = max(mount, smooth(q.wide, q.wide * 0.15, d + (t - 0.5) * (t - 0.5) * 3.0) * q.high);
            }
        }
        mount *= open;
        let hills = worn(px * 0.24 + o[4].0, pz * 0.24 + o[4].1, 8);
        let low = fbm(px * 0.5 + o[5].0, pz * 0.5 + o[5].1, 5);
        let mut h = 22.0 + 60.0 * low + hills * self.hills * (0.25 + 0.75 * open);
        if mount > 0.0 {
            let peaks = ridges(px * 0.16 + o[6].0, pz * 0.16 + o[6].1, 7);
            h += mount * (mix(hills * 2300.0, peaks * 3250.0 + hills * 700.0, self.alpine) - 120.0);
        }
        if self.fjords > 0.0 && mount > 0.05 {
            let f = abs(noise2(px * 0.10 + o[7].0 + wz * 0.6, pz * 0.10 + o[7].1) - 0.5);
            let cut = (1.0 - smooth(0.010, 0.075, f)) * smooth(11.5, 15.0, out) * smooth(0.05, 0.25, mount) * self.fjords;
            h = mix(h, -140.0, cut);
        }
        // The radar stands on a mountain wherever the others are.
        let (rx, rz) = (x - PLACES[RADAR].x, z - PLACES[RADAR].z);
        h = max(h, 1080.0 * gpu_exp(-(rx * rx + rz * rz) * 0.16) + 90.0 * (peaks_low(px, pz, o[8]) - 0.5));
        let (vx, vz, wide, high) = self.cone;
        if high > 0.0 {
            let d = ((x - vx) * (x - vx) + (z - vz) * (z - vz)).sqrt() / wide + 0.16 * (fbm(x * 0.6 + o[9].0, z * 0.6 + o[9].1, 4) - 0.5);
            if d < 1.0 {
                let up = high * (1.0 - d) * (1.0 - d) * (1.0 - 0.35 * d);
                // The top fell in long ago.
                let up = if d < 0.13 { high * 0.70 - high * 0.22 * smooth(0.13, 0.03, d) } else { up };
                h = mix(h, max(h, 0.0) * 0.3 + up, smooth(1.0, 0.72, d));
                land = max(land, 0.47 * smooth(1.0, 0.80, d));
            }
        }
        // Nothing reaches the height at which rays begin to look for land.
        h = min(h, 2350.0 + (h - 2350.0) * 0.35);
        let sea = -30.0 - 160.0 * smooth(0.0, -0.8, min(floor, 0.0));
        let t = smooth(-0.02, 0.42, land);
        min(mix(sea, h, t * t * (3.0 - 2.0 * t)) + 4.0, 2780.0)
    }
}
fn peaks_low(x: f32, z: f32, o: (f32, f32)) -> f32 {
    fbm(x * 0.9 + o.0, z * 0.9 + o.1, 4)
}

/// Work on an island between two steps of it.
#[repr(C)]
pub struct Maker {
    rng: Rng,
    shape: Shape,
}
const N: usize = 2048;
/// The first rain falls on cells of twice the size, which is four times as quick.
const M: usize = N / 2;
const KM: f32 = CELL / 1000.0;
const ROWS: usize = 64;
const RAW: u32 = (M / ROWS) as u32;
const WET1: u32 = 17;
const WET2: u32 = 5;
const LIFT: u32 = (N / ROWS) as u32;
const WET3: u32 = 12;
/// How many steps it takes.
pub const STEPS: u32 = RAW + 1 + 4 + WET1 + 1 + WET2 + LIFT + WET3 + LIFT + 1;

fn high(q: u32) -> f32 {
    ((q & 255) << 8 | q >> 8 & 255) as f32 * (HIGH / 65535.0) - LOW
}
/// One step of making an island. `picture` holds the one that comes with the game at first and the new one at the end;
/// `half` and `full` are room to work in. Gives the next step, or 0 when done.
pub fn make(chart: &mut Chart, picture: &mut [u32], half: &mut [[f32; 2]], full: &mut [[f32; 2]], w: &mut Maker, seed: u32, step: u32) -> u32 {
    let km = |i: usize, n: usize| (i as f32 - (n / 2) as f32) * (KM * (N / n) as f32);
    let mut s = step;
    if s == 0 {
        chart.first();
        if seed == 0 {
            return 0;
        }
        chart.seed = seed;
        w.shape = Shape::new(seed);
        w.rng = Rng::new(seed ^ 0x71c5_a2e3);
        for _ in 0..8 {
            w.rng.next();
        }
        // Green, high in the north, deep in winter, or a desert.
        let (a, b, c) = (w.rng.f(), w.rng.f(), w.rng.f());
        (chart.cold, chart.dry) = if a < 0.42 { (500.0 * b - 250.0, 0.15 * c) } else if a < 0.60 { (650.0 + 450.0 * b, 0.0) } else if a < 0.74 { (1750.0 + 150.0 * b, 0.0) } else { (-500.0 - 400.0 * b, 0.75 + 0.25 * c) };
    }
    if s < RAW {
        for j in s as usize * ROWS..(s as usize + 1) * ROWS {
            for i in 0..M {
                let (x, z) = (km(i, M), km(j, M));
                let d = close_to(&KEPT, x, z);
                let q = picture[j * 2 * N + i * 2];
                let k = smooth(2.6, 0.0, d);
                let h = if k < 1.0 { w.shape.raw(x, z) } else { 0.0 };
                half[j * M + i] = [mix(h, high(q), k), 0.0];
            }
        }
        return step + 1;
    }
    s -= RAW;
    if s == 0 {
        settle(chart, &Survey { h: half, n: M }, &mut w.rng);
        return step + 1;
    }
    s -= 1;
    let mine = (chart.famous[famous::MINE].0, chart.famous[famous::MINE].1);
    if s < 4 {
        for j in s as usize * (M / 4)..(s as usize + 1) * (M / 4) {
            for i in 0..M {
                let (x, z) = (km(i, M), km(j, M));
                let mut h = half[j * M + i][0];
                if close_to(&KEPT, x, z) > 0.0 {
                    for q in &chart.places {
                        h = level(h, x, z, q);
                    }
                    h = pit(bed(h, x, z), x, z, mine, chart.brim);
                }
                half[j * M + i] = [h / (2.0 * CELL), 0.0];
            }
        }
        return step + 1;
    }
    s -= 4;
    let brush = Brush::new();
    if s < WET1 + 1 + WET2 {
        let mut f = Field { n: M, q: half };
        if s == WET1 { f.slide(8, 1.25) } else { f.rain(&mut w.rng, 38_000, 72, &brush) }
        return step + 1;
    }
    s -= WET1 + 1 + WET2;
    if s < LIFT {
        // To cells of the full size, along smooth curves, with small shapes that the large cells could not hold.
        let g = |i: i32, j: i32| half[j.clamp(0, M as i32 - 1) as usize * M + i.clamp(0, M as i32 - 1) as usize];
        let cubic = |a: f32, b: f32, c: f32, d: f32, t: f32| b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
        for j in s as usize * ROWS..(s as usize + 1) * ROWS {
            for i in 0..N {
                let (a, b) = ((i / 2) as i32, (j / 2) as i32);
                let (u, v) = ((i & 1) as f32 * 0.5, (j & 1) as f32 * 0.5);
                let row = |j: i32| if u == 0.0 { g(a, j)[0] } else { cubic(g(a - 1, j)[0], g(a, j)[0], g(a + 1, j)[0], g(a + 2, j)[0], u) };
                let h = if v == 0.0 { row(b) } else { cubic(row(b - 1), row(b), row(b + 1), row(b + 2), v) };
                let mut h = h * 2.0;
                let f = mix(mix(g(a, b)[1], g(a + 1, b)[1], u), mix(g(a, b + 1)[1], g(a + 1, b + 1)[1], u), v);
                if h > 0.4 {
                    let steep = max(abs(g(a + 1, b)[0] - g(a - 1, b)[0]), abs(g(a, b + 1)[0] - g(a, b - 1)[0]));
                    let (x, z) = (i as f32, j as f32);
                    let n = 0.6 * abs(noise2(x * 0.21 + 3.0, z * 0.21 + 50.0) * 2.0 - 1.0) + 0.4 * abs(noise2(x * 0.46 + 90.0, z * 0.46) * 2.0 - 1.0);
                    h += (0.45 - n) * min(steep, 2.2) * 0.85 * smooth(0.4, 2.0, h);
                }
                full[j * N + i] = [h, f];
            }
        }
        return step + 1;
    }
    s -= LIFT;
    if s < WET3 {
        Field { n: N, q: full }.rain(&mut w.rng, 42_000, 30, &brush);
        return step + 1;
    }
    s -= WET3;
    if s < LIFT {
        let mut ground = chart.places;
        for q in ground.iter_mut() {
            *q = again(q);
        }
        for j in s as usize * ROWS..(s as usize + 1) * ROWS {
            for i in 0..N {
                let (x, z) = (km(i, N), km(j, N));
                let [h, f] = full[j * N + i];
                let mut h = h * CELL;
                let old = picture[j * N + i];
                let d = close_to(&KEPT, x, z);
                if d > -0.7 {
                    for q in &ground {
                        h = level(h, x, z, q);
                    }
                    h = pit(bed(h, x, z), x, z, mine, chart.brim);
                }
                let mut f = clamp(gpu_log2(1.0 + f) * 26.0, 0.0, 255.0);
                if d < 0.0 {
                    let k = smooth(0.0, -0.7, d);
                    h = mix(h, high(old), k);
                    f = mix(f, (old >> 16 & 255) as f32, k);
                }
                let v = clamp((h + LOW) * (65535.0 / HIGH), 0.0, 65535.0) as u32;
                picture[j * N + i] = v >> 8 | (v & 255) << 8 | (f as u32) << 16 | 0xff00_0000;
            }
        }
        return step + 1;
    }
    people(chart, &Finished { h: picture }, &mut w.rng);
    0
}

// ---------------------------------------------------------------- where everything goes
trait Ground {
    /// The height at a place in kilometres.
    fn at(&self, x: f32, z: f32) -> f32;
    /// The heights around a place.
    fn ring(&self, x: f32, z: f32, r: f32) -> [f32; 8] {
        let mut q = [0.0; 8];
        for (k, q) in q.iter_mut().enumerate() {
            let a = TAU * k as f32 / 8.0 + 0.2;
            *q = self.at(x + sin(a) * r, z + cos(a) * r);
        }
        q
    }
    fn rough(&self, x: f32, z: f32, r: f32) -> f32 {
        let h = self.at(x, z);
        let mut most = 0.0;
        for k in [0.5f32, 1.0] {
            for q in self.ring(x, z, r * k) {
                most = max(most, abs(q - h));
            }
        }
        most
    }
}
struct Survey<'a> {
    h: &'a [[f32; 2]],
    n: usize,
}
impl Ground for Survey<'_> {
    fn at(&self, x: f32, z: f32) -> f32 {
        let q = |v: f32| (v / (KM * (N / self.n) as f32) + (self.n / 2) as f32) as i32;
        let (i, j) = (q(x), q(z));
        if i < 0 || j < 0 || i >= self.n as i32 || j >= self.n as i32 { -190.0 } else { self.h[j as usize * self.n + i as usize][0] }
    }
}
struct Finished<'a> {
    h: &'a [u32],
}
impl Ground for Finished<'_> {
    fn at(&self, x: f32, z: f32) -> f32 {
        let (i, j) = ((x / KM) as i32 + N as i32 / 2, (z / KM) as i32 + N as i32 / 2);
        if i < 0 || j < 0 || i >= N as i32 || j >= N as i32 { -190.0 } else { high(self.h[j as usize * N + i as usize]) }
    }
}
/// Tries places all over the map and gives the best. `f` says how good one is, or nothing where it cannot be.
fn seek(r: &mut Rng, tries: i32, or: (f32, f32), mut f: impl FnMut(f32, f32) -> Option<f32>) -> (f32, f32) {
    let mut best = (-1e9, or);
    for _ in 0..tries {
        let (x, z) = (r.range(-21.0, 21.0), r.range(-21.0, 21.0));
        if let Some(v) = f(x, z) {
            if v > best.0 {
                best = (v, (x, z));
            }
        }
    }
    best.1
}
/// Circles that are taken.
struct Taken {
    list: [(f32, f32, f32); 64],
    n: usize,
}
impl Taken {
    fn new() -> Taken {
        let mut t = Taken { list: [(0.0, 0.0, 0.0); 64], n: 0 };
        for q in [(1.6, 12.0, 5.4), (9.5, 11.5, 3.0), (-3.4, -8.2, 2.6), (5.6, -4.6, 1.6), (-3.35, 10.9, 1.4), (3.2, -12.7, 4.2), (7.4, -15.0, 2.4), (-6.3, -10.5, 2.4), (-12.0, -14.8, 2.0), (8.5, 23.5, 2.4)] {
            t.add(q.0, q.1, q.2);
        }
        t
    }
    fn add(&mut self, x: f32, z: f32, r: f32) {
        if self.n < self.list.len() {
            self.list[self.n] = (x, z, r);
            self.n += 1;
        }
    }
    fn free(&self, x: f32, z: f32, r: f32) -> bool {
        self.list[..self.n].iter().all(|q| (x - q.0) * (x - q.0) + (z - q.1) * (z - q.1) > (r + q.2) * (r + q.2))
    }
}
/// Finds a new site for all that may stand anywhere, before the rain, so that the ground can be made for it.
fn settle(c: &mut Chart, g: &impl Ground, r: &mut Rng) {
    let mut t = Taken::new();
    let was = c.famous;
    let mut put = |c: &mut Chart, t: &mut Taken, k: usize, p: (f32, f32), size: f32| {
        (c.famous[k].0, c.famous[k].1) = p;
        t.add(p.0, p.1, size);
    };
    let old = |k: usize| (was[k].0, was[k].1);
    // The power station wants the sea on one side.
    let p = seek(r, 5000, old(famous::PLANT), |x, z| {
        let h = g.at(x, z);
        if h < 6.0 || h > 120.0 || !t.free(x, z, 1.0) || close_to(&KEPT, x, z) < 1.0 {
            return None;
        }
        let wet = g.ring(x, z, 1.25).iter().filter(|h| **h < -6.0).count() as f32;
        if wet < 1.5 || wet > 5.5 { None } else { Some(-abs(wet - 3.0) * 20.0 - g.rough(x, z, 0.5)) }
    });
    put(c, &mut t, famous::PLANT, p, 1.6);
    let p = seek(r, 3000, old(famous::SOLAR), |x, z| {
        let h = g.at(x, z);
        if h < 12.0 || h > 420.0 || !t.free(x, z, 1.0) || close_to(&KEPT, x, z) < 1.2 { None } else { Some(-g.rough(x, z, 0.9)) }
    });
    put(c, &mut t, famous::SOLAR, p, 1.5);
    let p = seek(r, 3000, old(famous::ARRAY), |x, z| {
        let h = g.at(x, z);
        if h < 260.0 || h > 1500.0 || !t.free(x, z, 1.2) || close_to(&KEPT, x, z) < 1.4 { None } else { Some(min(h, 900.0) * 0.5 - g.rough(x, z, 0.9)) }
    });
    put(c, &mut t, famous::ARRAY, p, 1.8);
    let p = seek(r, 3000, old(famous::MINE), |x, z| {
        let h = g.at(x, z);
        if h < 210.0 || h > 1100.0 || !t.free(x, z, 1.0) || close_to(&KEPT, x, z) < 1.2 { None } else { Some(-abs(h - 480.0) * 0.4 - g.rough(x, z, 0.7)) }
    });
    put(c, &mut t, famous::MINE, p, 1.3);
    c.brim = max(g.at(p.0, p.1), 60.0);
    // The castle on a hill that looks over what is around it, and the observatory on the highest peak.
    let p = seek(r, 4000, old(famous::CASTLE), |x, z| {
        let h = g.at(x, z);
        if h < 130.0 || h > 1000.0 || !t.free(x, z, 0.8) || close_to(&KEPT, x, z) < 0.8 || g.ring(x, z, 0.3).iter().any(|h| *h < 70.0) { None } else { Some(h - g.ring(x, z, 0.8).iter().sum::<f32>() * 0.125) }
    });
    put(c, &mut t, famous::CASTLE, p, 1.4);
    let p = seek(r, 5000, old(famous::PEAK), |x, z| {
        let h = g.at(x, z);
        if h < 300.0 || !t.free(x, z, 0.8) || close_to(&KEPT, x, z) < 0.4 { None } else { Some(h) }
    });
    put(c, &mut t, famous::PEAK, p, 1.4);
    let p = seek(r, 2000, old(famous::BALLOONS), |x, z| {
        let h = g.at(x, z);
        if h < 10.0 || h > 500.0 || !t.free(x, z, 0.9) || close_to(&KEPT, x, z) < 1.5 { None } else { Some(-g.rough(x, z, 1.4)) }
    });
    put(c, &mut t, famous::BALLOONS, p, 1.5);
    // At sea: turbines before the coast, rigs farther out, and ice in the north.
    let sea = |x: f32, z: f32, r: f32| g.at(x, z) < -8.0 && g.ring(x, z, r).iter().all(|h| *h < -8.0) && g.ring(x, z, r * 0.5).iter().all(|h| *h < -8.0);
    let p = seek(r, 4000, old(famous::WIND), |x, z| {
        if !sea(x, z, 2.1) || !t.free(x, z, 1.8) || close_to(&WET, x, z) < 1.4 {
            return None;
        }
        let near = g.ring(x, z, 4.6).iter().filter(|h| **h > 0.0).count() as f32;
        if near < 0.5 { None } else { Some(near) }
    });
    put(c, &mut t, famous::WIND, p, 2.4);
    let p = seek(r, 3000, old(famous::RIGS), |x, z| if !sea(x, z, 1.4) || !t.free(x, z, 1.2) || close_to(&WET, x, z) < 0.4 { None } else { Some(r_dist(x, z)) });
    put(c, &mut t, famous::RIGS, p, 1.6);
    let a = r.range(-0.55, 0.55);
    (c.famous[famous::ICE].0, c.famous[famous::ICE].1) = (26.3 * sin(a), -26.3 * cos(a));
    for (k, of) in [(PLANT, famous::PLANT), (SOLAR, famous::SOLAR), (ARRAY, famous::ARRAY)] {
        let q = &mut c.places[k];
        (q.x, q.z) = (c.famous[of].0, c.famous[of].1);
        let ring = g.ring(q.x, q.z, 0.4);
        q.high = if k == PLANT { 24.0 } else { max((ring.iter().sum::<f32>() + g.at(q.x, q.z)) / 9.0, 14.0) };
        q.turn = r.range(0.0, PI);
    }
}
/// Not too far out for a player to fly there.
fn r_dist(x: f32, z: f32) -> f32 {
    -abs((x * x + z * z).sqrt() - 19.0)
}
/// Villages where the ground is level, the roads between them, windmills on the hills, and the light on a cape.
fn people(c: &mut Chart, g: &impl Ground, r: &mut Rng) {
    let mut t = Taken::new();
    for q in &c.famous {
        t.add(q.0, q.1, 1.1);
    }
    for k in 0..VILLAGES {
        let p = seek(r, 700, (60.0, 60.0), |x, z| {
            let h = g.at(x, z);
            if h < 9.0 || h > 480.0 || !t.free(x, z, 0.9) { None } else { Some(-g.rough(x, z, 0.45)) }
        });
        c.villages[k] = p;
        t.add(p.0, p.1, 1.0);
    }
    for k in 0..3 {
        let p = seek(r, 500, (60.0, 60.0), |x, z| {
            let h = g.at(x, z);
            if h < 40.0 || h > 700.0 || !t.free(x, z, 1.0) { None } else { Some(h - g.ring(x, z, 0.7).iter().sum::<f32>() * 0.125 - 0.25 * g.rough(x, z, 0.6)) }
        });
        t.add(p.0, p.1, 1.0);
        let a = r.range(0.0, TAU);
        for i in 0..4 {
            let d = 0.5 * (i as f32 - 1.5);
            c.mills[k * 4 + i] = (p.0 + sin(a) * d, p.1 + cos(a) * d);
        }
    }
    let p = seek(r, 4000, (15.75, 10.4), |x, z| {
        let h = g.at(x, z);
        if h < 4.0 || h > 60.0 || !t.free(x, z, 0.3) || close_to(&KEPT, x, z) < 0.5 { None } else { Some(g.ring(x, z, 0.6).iter().filter(|h| **h < -4.0).count() as f32 + g.ring(x, z, 1.4).iter().filter(|h| **h < -4.0).count() as f32) }
    });
    c.cape = (p.0, p.1, 0.0, 0.0);
    // Roads grow from the edges of the city and the airfield, always to the nearest place not reached yet.
    let mut nodes = [(0.0f32, 0.0f32, false); 28];
    let first = [(5.7f32, 9.2f32), (2.05, 8.4), (-2.4, 9.0), (2.05, 15.6), (10.4, 15.0), (8.4, 6.9)];
    for (k, q) in first.iter().enumerate() {
        nodes[k] = (q.0, q.1, true);
    }
    let mut n = first.len();
    for q in c.villages.iter().chain([(c.famous[famous::PLANT].0, c.famous[famous::PLANT].1), (c.famous[famous::SOLAR].0, c.famous[famous::SOLAR].1), (c.famous[famous::MINE].0 + 0.9, c.famous[famous::MINE].1)].iter()) {
        if q.0 < 50.0 {
            nodes[n] = (q.0, q.1, false);
            n += 1;
        }
    }
    c.nroads = 0;
    while (c.nroads as usize) < MOST_ROADS {
        let mut best = (1e9f32, 0, 0);
        for a in 0..n {
            for b in 0..n {
                let (p, q) = (nodes[a], nodes[b]);
                if !p.2 || q.2 {
                    continue;
                }
                let l = ((p.0 - q.0) * (p.0 - q.0) + (p.1 - q.1) * (p.1 - q.1)).sqrt();
                if l > 9.0 || l >= best.0 {
                    continue;
                }
                // Not through the sea, and rather around a mountain than over it.
                let mut cost = l;
                let mut last = g.at(p.0, p.1);
                let steps = (l * 5.0) as i32 + 1;
                for k in 1..=steps {
                    let u = k as f32 / steps as f32;
                    let h = g.at(mix(p.0, q.0, u), mix(p.1, q.1, u));
                    cost += if h < 2.0 { 100.0 } else { max(abs(h - last) - 30.0, 0.0) * 0.03 };
                    last = h;
                }
                if cost < best.0 {
                    best = (cost, a, b);
                }
            }
        }
        if best.0 > 40.0 {
            break;
        }
        let (p, q) = (nodes[best.1], nodes[best.2]);
        c.roads[c.nroads as usize] = [p.0, p.1, q.0, q.1];
        c.nroads += 1;
        nodes[best.2].2 = true;
    }
}

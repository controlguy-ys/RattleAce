//! Makes the land before the game is built: raises mountains, lets rain wash them out, and writes heights.
//! Runs on the computer that builds the game, never in a browser.

mod gpu;
mod math;
mod places;

use math::*;
use places::*;
use std::io::Write;

const N: usize = 2048;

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
fn worn(x: f32, y: f32, octaves: i32) -> f32 {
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
fn ridges(x: f32, y: f32, octaves: i32) -> f32 {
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

/// The land before the rain, in metres; places in kilometres.
fn raw(x: f32, z: f32) -> f32 {
    let (wx, wz) = (fbm(x * 0.13 + 3.0, z * 0.13, 5) - 0.5, fbm(x * 0.13 + 40.0, z * 0.13 + 9.0, 5) - 0.5);
    let (px, pz) = (x + wx * 7.0, z + wz * 7.0);
    let r = (px * px * 0.92 + pz * pz).sqrt();
    let shore = fbm(x * 0.35 + 11.0, z * 0.35 + 5.0, 5) - 0.5;
    let mut land = 1.0 - smooth(14.5, 20.5, r + shore * 6.0);
    // A wide bay in the south-west, with the harbor in it.
    let (bx, bz) = (px - BAY.0, pz - BAY.1);
    land -= 1.15 * exp_neg((bx * bx * 0.9 + bz * bz * 1.3) * 0.028);
    let mount = smooth(6.5, -5.0, pz + 0.30 * px + wx * 5.0);
    let peaks = ridges(px * 0.16 + 2.7, pz * 0.16 + 8.1, 8);
    let hills = worn(px * 0.24 + 20.0, pz * 0.24 + 31.0, 9);
    let low = fbm(px * 0.5, pz * 0.5, 6);
    let mut h = 22.0 + 60.0 * low + hills * 330.0 * smooth(12.0, 3.0, pz + px * 0.2 + wz * 6.0);
    h += mount * (peaks * 2750.0 + hills * 700.0 - 120.0);
    // Fjords: long cuts from the north-western sea into the mountains.
    let f = abs(noise2(px * 0.10 + 7.3 + wz * 0.6, (pz - px) * 0.055 + 2.2) - 0.5);
    let cut = (1.0 - smooth(0.012, 0.085, f)) * smooth(4.0, -5.0, px) * smooth(1.0, -5.0, pz);
    h = mix(h, -140.0, cut * 0.97);
    let sea = -30.0 - 160.0 * smooth(0.0, -0.8, land);
    let t = smooth(-0.02, 0.42, land);
    mix(sea, h, t * t * (3.0 - 2.0 * t)) + 4.0
}
/// Level ground for a place where people have built.
fn level(h: f32, x: f32, z: f32, q: &Place) -> f32 {
    let (s, c) = (sin(q.turn), cos(q.turn));
    let (dx, dz) = (x - q.x, z - q.z);
    // Along the runway, and across it.
    let (a, b) = (abs(dx * s - dz * c) - q.long, abs(dx * c + dz * s) - q.wide);
    let d = (max(a, 0.0) * max(a, 0.0) + max(b, 0.0) * max(b, 0.0)).sqrt();
    mix(q.high, h, smooth(0.0, q.soft, d))
}

/// The bed of the river through the city.
fn bed(h: f32, x: f32, z: f32) -> f32 {
    if x < MOUTH || x > SPRING {
        return h;
    }
    let (a, b) = bends(x);
    let (mid, slope) = river(sin(a), sin(b), cos(a), cos(b));
    let half = RIVER * 0.001 * smooth(SPRING, SPRING - 1.6, x);
    let d = abs(z - mid) / (1.0 + slope * slope).sqrt() - half;
    mix(-11.0, h, smooth(0.0, 0.034, d))
}

/// How far a place is from a line in the plane, and how far along it.
fn beside(x: f32, z: f32, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let t = clamp(((x - a.0) * dx + (z - a.1) * dz) / (dx * dx + dz * dz), 0.0, 1.0);
    let (ex, ez) = (x - a.0 - dx * t, z - a.1 - dz * t);
    ((ex * ex + ez * ez).sqrt(), t)
}
/// What is dug out: the gorge, the mine, and the ways to both mouths of the tunnel. `soft` leaves the walls to the rain.
fn dig(h: f32, x: f32, z: f32, soft: bool) -> f32 {
    let mut h = h;
    let mut near = (1e9, 0.0);
    for k in 0..48 {
        if x < 4.0 || x > 10.5 || z < -19.0 || z > -10.0 {
            break;
        }
        let (a, b) = (gorge(k as f32 / 8.0), gorge((k + 1) as f32 / 8.0));
        let (d, t) = beside(x, z, (a.0, a.1), (b.0, b.1));
        if d < near.0 {
            near = (d, mix(a.2, b.2, t));
        }
    }
    if near.0 < 1.4 {
        let rough = (noise2(x * 5.0 + 3.0, z * 5.0) - 0.5) * 0.05 + (noise2(x * 13.0, z * 13.0 + 7.0) - 0.5) * 0.02;
        let out = max(near.0 + rough - if soft { 0.075 } else { 0.060 }, 0.0) * 1000.0;
        // Steep above the bed, less so higher up.
        h = min(h, near.1 + min(out * 2.1, 170.0 + out * 0.9));
    }
    // The basin is deep enough for a lake.
    let basin = smooth(0.1, 0.6, x) * smooth(6.32, 6.0, x) * smooth(-15.4, -14.8, z) * smooth(-10.3, -10.8, z);
    h -= if soft { 0.0 } else { 52.0 * basin * smooth(650.0, 575.0, h) };
    let (mx, mz, wide, deep) = MINE;
    let r = ((x - mx) * (x - mx) + (z - mz) * (z - mz) * 1.35).sqrt();
    if r < wide {
        let steps = 7.0;
        let t = (1.0 - r / wide) * steps;
        let t = (t.floor() + smooth(0.55, 1.0, t - t.floor())) / steps;
        h = min(h, 520.0 - deep * min(t * 1.35, 1.0));
    }
    let (a, b) = (TUBE_A, TUBE_B);
    let l = ((b.0 - a.0) * (b.0 - a.0) + (b.2 - a.2) * (b.2 - a.2)).sqrt();
    let (ux, uz) = ((b.0 - a.0) / l, (b.2 - a.2) / l);
    for (q, s) in [(a, -1.0f32), (b, 1.0)] {
        // Outwards from each mouth, and a little way in, so that the mouth stands free.
        let (px, pz) = (q.0 * 0.001, q.2 * 0.001);
        let (d, _) = beside(x, z, (px - ux * s * 0.03, pz - uz * s * 0.03), (px + ux * s * 0.75, pz + uz * s * 0.75));
        h = min(h, q.1 - 5.0 + max(d - 0.075, 0.0) * 1000.0 * 1.6);
    }
    h
}

struct Land {
    h: Vec<f32>,
    flow: Vec<f32>,
}
impl Land {
    fn at(&self, x: f32, y: f32) -> (f32, f32, f32) {
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f32, y - j as f32);
        let k = j * N + i;
        let (a, b, c, d) = (self.h[k], self.h[k + 1], self.h[k + N], self.h[k + N + 1]);
        (mix(mix(a, b, u), mix(c, d, u), v), mix(b - a, d - c, v), mix(c - a, d - b, u))
    }
    fn rain(&mut self, drops: usize) {
        let mut rng = Rng::new(77);
        // How a bite is spread over the cells around it.
        const R: i32 = 3;
        let mut brush: Vec<(i32, i32, f32)> = Vec::new();
        let mut sum = 0.0;
        for j in -R..=R {
            for i in -R..=R {
                let w = max(0.0, R as f32 - ((i * i + j * j) as f32).sqrt());
                if w > 0.0 {
                    brush.push((i, j, w));
                    sum += w;
                }
            }
        }
        for q in brush.iter_mut() {
            q.2 /= sum;
        }
        let edge = (N - 6) as f32;
        for _ in 0..drops {
            let (mut x, mut y) = (rng.range(5.0, edge), rng.range(5.0, edge));
            if self.at(x, y).0 < 0.1 {
                continue;
            }
            let (mut dx, mut dy, mut speed, mut water, mut mud) = (0.0f32, 0.0f32, 1.0f32, 1.0f32, 0.0f32);
            for _ in 0..72 {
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
                self.flow[j * N + i] += water;
                let room = max(-fall, 0.008) * speed * water * 3.2;
                let k = j * N + i;
                if mud > room || fall > 0.0 {
                    let give = if fall > 0.0 { min(fall, mud) } else { (mud - room) * 0.3 };
                    mud -= give;
                    self.h[k] += give * (1.0 - u) * (1.0 - v);
                    self.h[k + 1] += give * u * (1.0 - v);
                    self.h[k + N] += give * (1.0 - u) * v;
                    self.h[k + N + 1] += give * u * v;
                } else {
                    let take = min((room - mud) * 0.28, -fall);
                    for (a, b, w) in &brush {
                        let q = ((j as i32 + b) as usize) * N + (i as i32 + a) as usize;
                        self.h[q] -= take * w;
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
    fn slide(&mut self, times: usize, most: f32) {
        for _ in 0..times {
            for j in 1..N - 1 {
                for i in 1..N - 1 {
                    let k = j * N + i;
                    let (mut low, mut at) = (0.0, k);
                    for q in [k - 1, k + 1, k - N, k + N] {
                        let d = self.h[k] - self.h[q];
                        if d > low {
                            (low, at) = (d, q);
                        }
                    }
                    if low > most {
                        let m = (low - most) * 0.25;
                        self.h[k] -= m;
                        self.h[at] += m;
                    }
                }
            }
        }
    }
}

fn main() {
    let cell = CELL / 1000.0;
    let place = |i: usize| (i as f32 - (N / 2) as f32) * cell;
    let mut land = Land { h: vec![0.0; N * N], flow: vec![0.0; N * N] };
    for j in 0..N {
        for i in 0..N {
            let (x, z) = (place(i), place(j));
            let mut h = raw(x, z);
            for q in &PLACES {
                h = level(h, x, z, q);
            }
            h = dig(bed(h, x, z), x, z, true);
            // Heights in cells, so that slopes are slopes.
            land.h[j * N + i] = h / CELL;
        }
    }
    land.rain(2_600_000);
    land.slide(10, 1.25);
    land.rain(500_000);
    let mut out: Vec<u8> = Vec::with_capacity(N * N * 3);
    let (mut lo, mut hi) = (1e9f32, -1e9f32);
    for j in 0..N {
        for i in 0..N {
            let mut h = land.h[j * N + i] * CELL;
            let (x, z) = (place(i), place(j));
            for q in &PLACES {
                h = level(h, x, z, &Place { wide: q.wide * 0.9, long: q.long * 0.97, soft: q.soft * 0.35, ..*q });
            }
            h = dig(bed(h, x, z), x, z, false);
            (lo, hi) = (min(lo, h), max(hi, h));
            let v = clamp((h + LOW) / HIGH * 65535.0, 0.0, 65535.0) as u32;
            let f = clamp(gpu::gpu_log2(1.0 + land.flow[j * N + i]) * 26.0, 0.0, 255.0) as u32;
            out.extend_from_slice(&[(v >> 8) as u8, v as u8, f as u8]);
        }
    }
    println!("heights {} to {}", lo, hi);
    std::fs::File::create("/tmp/ace/land.raw").unwrap().write_all(&out).unwrap();
}

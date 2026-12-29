//! The sea: waves of a wind sea by Tessendorf's sum. The processor draws their lot once, and the card turns them into
//! slopes for every picture.

use crate::gpu::*;
use crate::World;
use crate::frame::*;
use crate::kern::Pix;
use crate::land::ROUND;
use crate::math::*;

pub const M: usize = 128;
pub const TILES: [f32; 3] = [613.0, 109.0, 23.0];

#[repr(C, align(16))]
pub struct Sea {
    /// Height and phase of every wave at the start.
    pub h0: [[[f32; 2]; M * M]; 3],
    /// Once round the circle.
    pub cs: [[f32; 2]; M],
    /// The greatest slope that a byte stands for, and the spread of slopes in each tile.
    pub scale: [[f32; 4]; 3],
}

#[inline(always)]
fn wave(i: u32) -> f32 {
    if i < M as u32 / 2 { i as i32 as f32 } else { i as i32 as f32 - M as f32 }
}

impl Sea {
    /// Draws the lot of every wave once.
    #[inline(never)]
    pub fn start(&mut self, wind: f32) {
        let mut rng = Rng::new(4242);
        for i in 0..M {
            self.cs[i] = [cos(TAU * i as f32 / M as f32), sin(TAU * i as f32 / M as f32)];
        }
        let long = wind * wind / 9.81;
        for t in 0..3 {
            let l = TILES[t];
            let dk = TAU / l;
            // Each tile keeps the waves that the larger one before it is too coarse for.
            let least = if t == 0 { 0.0 } else { PI * M as f32 / TILES[t - 1] * 0.55 };
            let most = PI * M as f32 / l * 0.55;
            let mut sum = 0.0;
            for j in 0..M {
                for i in 0..M {
                    let (kx, kz) = (wave(i as u32) * dk, wave(j as u32) * dk);
                    let k = (kx * kx + kz * kz).sqrt();
                    let u = max(rng.f(), 1e-6);
                    let a = TAU * rng.f();
                    let g = (-1.3862944 * gpu_log2(u)).sqrt();
                    let mut p = 0.0;
                    if k > max(least, 1e-5) && k <= most * 1.42 {
                        let c = (kx * 0.82 + kz * 0.57) / k;
                        let spread = if c > 0.0 { 0.25 + 0.75 * c * c } else { 0.22 * c * c + 0.05 };
                        p = 0.0055 * gpu_exp(-1.0 / (k * long * k * long)) / (k * k * k * k) * spread;
                        // Small ripples end where the water's skin holds them.
                        p *= gpu_exp(-k * k * 0.0004);
                    }
                    let s = (p * 0.5).sqrt() * dk * g;
                    sum += p * dk * dk * k * k;
                    self.h0[t][j * M + i] = [s * cos(a), s * sin(a)];
                }
            }
            let rms = (sum * 0.5).sqrt();
            self.scale[t] = [max(rms * 4.2, 1e-3), rms * rms, 1.0 / l, 0.0];
        }
    }
}
/// One of four turns for every point of the three tiles, which lie below each other: the waves at this time, their sum
/// along the rows and along the columns, and the slopes at the corners of each cell.
pub fn roll(w: &World, p: &mut Pix, x: u32, y: u32, turn: u32) {
    const N: u32 = M as u32;
    let sea = &w.sea;
    if x >= N || y >= N * 3 {
        return;
    }
    let (t, j) = ((y >> 7) as usize, y & 127);
    let at = (y * N + x) as usize;
    if turn == 0 {
        let dk = TAU / tile(t);
        let (kx, kz) = (wave(x) * dk, wave(j) * dk);
        let k = (kx * kx + kz * kz).sqrt();
        let a = sea.h0[t][(j * N + x) as usize];
        let b = sea.h0[t][((N - j & 127) * N + (N - x & 127)) as usize];
        let turn = (9.81 * k).sqrt() * w.live.time * (1.0 / TAU);
        let turn = (turn - turn.floor()) * TAU;
        let (c, s) = (gpu_cos(turn), gpu_sin(turn));
        // h = a e^iw + conj(b) e^-iw
        let hr = a[0] * c - a[1] * s + b[0] * c - b[1] * s;
        let hi = a[0] * s + a[1] * c - b[0] * s - b[1] * c;
        // Both slopes at once: i kx h + i (i kz h)
        p.swell[0][at] = [-kx * hi - kz * hr, kx * hr - kz * hi];
    } else if turn < 3 {
        let (from, to) = ((turn - 1) as usize, (2 - turn) as usize);
        let (mut re, mut im) = (0.0, 0.0);
        let mut k = 0u32;
        while k < N {
            let q = if turn == 1 { p.swell[from][(y * N + k) as usize] } else { p.swell[from][((y & 384 | k) * N + x) as usize] };
            let e = sea.cs[(k * if turn == 1 { x } else { j } & 127) as usize];
            re += q[0] * e[0] - q[1] * e[1];
            im += q[0] * e[1] + q[1] * e[0];
            k += 1;
        }
        p.swell[to][at] = [re, im];
    } else {
        let k = 127.0 / sea.scale[t][0];
        let (r, d) = (x + 1 & 127, y & 384 | (j + 1 & 127));
        let (a, b, c, e) = (p.swell[0][at], p.swell[0][(y * N + r) as usize], p.swell[0][(d * N + x) as usize], p.swell[0][(d * N + r) as usize]);
        p.slope[at] = [byte(a[0] * k, 0) | byte(b[0] * k, 8) | byte(c[0] * k, 16) | byte(e[0] * k, 24), byte(a[1] * k, 0) | byte(b[1] * k, 8) | byte(c[1] * k, 16) | byte(e[1] * k, 24)];
    }
}
#[inline(always)]
fn byte(v: f32, up: u32) -> u32 {
    (clamp(v, -127.0, 127.0) as i32 as u32 & 255) << up
}
#[inline(always)]
fn tile(t: usize) -> f32 {
    if t == 0 { TILES[0] } else if t == 1 { TILES[1] } else { TILES[2] }
}

/// The slope of the water at a place, and how much more it varies within `size` metres.
#[inline(always)]
pub fn slope(sea: &Sea, p: &Pix, x: f32, z: f32, size: f32) -> (f32, f32, f32) {
    let (mut sx, mut sz, mut rough) = (0.0, 0.0, 0.0010);
    let mut t = 0;
    while t < 3 {
        let q = sea.scale[t];
        let keep = 1.0 - smooth(0.05, 0.45, size * q[2] * 24.0);
        if keep > 0.0 {
            // Turned against each other, the tiles do not show that they repeat.
            let (c, s) = if t == 0 { (0.9553, 0.2955) } else if t == 1 { (0.7648, -0.6442) } else { (0.4536, 0.8912) };
            let (rx, rz) = (x * c + z * s, z * c - x * s);
            let (u, v) = (rx * q[2] * M as f32, rz * q[2] * M as f32);
            let (i, j) = (u.floor(), v.floor());
            let k = ((j as i32 as u32 & 127) << 7 | i as i32 as u32 & 127) as usize;
            let w = p.slope[t * M * M + k];
            let (a, b) = (gpu_sq(w[0], u - i, v - j) * q[0] * keep, gpu_sq(w[1], u - i, v - j) * q[0] * keep);
            sx += a * c - b * s;
            sz += a * s + b * c;
        }
        rough += q[1] * (1.0 - keep * keep);
        t += 1;
    }
    (sx, sz, rough)
}

/// Which way the great waves run, how long they are, and what part each has in the height of all.
const RUN: [(f32, f32, f32, f32); 5] = [(0.82, 0.57, 171.0, 0.38), (0.97, 0.24, 113.0, 0.27), (0.55, 0.83, 74.0, 0.18), (0.99, -0.12, 47.0, 0.10), (0.71, 0.70, 31.0, 0.07)];
/// Where each of them stands now.
pub fn heave(l: &mut Live) {
    for (k, (x, z, long, part)) in RUN.iter().enumerate() {
        let q = TAU / long;
        let t = (9.81 * q).sqrt() * l.time / TAU;
        l.swell[k] = [x * q, z * q, part * l.sea_w.y, (t - t.floor()) * TAU];
    }
}
/// How high the swell stands at a place, and its slope. Waves shorter than what a point of the picture shows are left out.
#[inline(always)]
pub fn swell(l: &Live, x: f32, z: f32, size: f32) -> (f32, f32, f32) {
    let (mut h, mut sx, mut sz) = (0.0, 0.0, 0.0);
    let mut k = 0;
    while k < l.n4 + 1 {
        let q = l.swell[k as usize];
        let a = q[0] * x + q[1] * z - q[3];
        let keep = q[2] * sat(1.6 - size * (abs(q[0]) + abs(q[1])) * 0.55);
        let (s, c) = (gpu_sin(a), gpu_cos(a));
        // Crests are sharper than troughs.
        h += keep * (s - 0.20 * (1.0 - 2.0 * s * s));
        let e = keep * (c + 0.80 * s * c);
        sx += e * q[0];
        sz += e * q[1];
        k += 1;
    }
    (h, sx, sz)
}
/// Where a ray that meets the flat sea at `t` meets the swell.
#[inline(always)]
pub fn meet(l: &Live, d: V3, t: f32, fine: f32, r: f32, high: f32) -> f32 {
    let fall = max(-d.y, 0.010);
    let (o, bend, size) = (l.cam.t, ROUND * (1.0 - d.y * d.y), t * fine / fall);
    let from = max(t - min(high * 1.15 / fall, 460.0), t * 0.35);
    let step = (t + min(high / fall, 300.0) - from) * (1.0 / 13.0);
    let above = |t: f32| o.y + d.y * t + t * t * bend - swell(l, o.x + d.x * t, o.z + d.z * t, size).0;
    let (mut a, mut ha) = (from, above(from));
    let mut k = 0;
    while k < l.n8 as i32 + 5 {
        let b = from + step * (k as f32 + 0.5 + 0.5 * r);
        let hb = above(b);
        if hb < 0.0 {
            let m = a + (b - a) * (max(ha, 0.0) / (max(ha, 0.0) - hb));
            let hm = above(m);
            return if hm < 0.0 { a + (m - a) * (max(ha, 0.0) / max(max(ha, 0.0) - hm, 1e-4)) } else { m + (b - m) * (hm / (hm - hb)) };
        }
        (a, ha) = (b, hb);
        k += 1;
    }
    a
}
/// The water that ships have stirred up: how much foam lies there, and the slopes of the waves that spread from them.
#[inline(always)]
pub fn wake(l: &Live, x: f32, z: f32, size: f32) -> (f32, f32, f32) {
    let (mut foam, mut sx, mut sz) = (0.0, 0.0, 0.0);
    let mut k = 0;
    while k < l.nwakes {
        let (a, b) = (l.wakes[(k * 2) as usize], l.wakes[(k * 2 + 1) as usize]);
        k += 1;
        let (dx, dz) = (x - a[0], z - a[1]);
        let along = dx * a[2] + dz * a[3];
        let over = dz * a[2] - dx * a[3];
        let side = abs(over);
        // Counted from the bow backwards.
        let back = b[0] - along;
        if back < -12.0 || back > 4200.0 || side > 40.0 + back * 0.42 {
            continue;
        }
        let gone = back - 2.0 * b[0];
        let hull = b[1] * if gone < 0.0 { smooth(0.0, 0.90 * b[0], back).sqrt() } else { 0.7 };
        let near = side - hull;
        let mut f = 0.0;
        if gone < 0.0 {
            f = smooth(b[1] * 0.42 + 3.0, 0.0, near) * (0.45 + 0.55 * smooth(b[0], 0.0, back));
        } else {
            let wide = b[1] * 0.9 + gone * 0.040;
            f = smooth(wide, wide * 0.40, side) * gpu_exp(-gone * (1.0 / 900.0));
        }
        let arm = abs(side - 2.0 - back * 0.30);
        let strong = gpu_exp(-back * (1.0 / 620.0));
        f = max(f, smooth(5.0 + back * 0.035 + size, 0.0, arm) * strong * 0.85);
        foam = max(foam, f * b[3]);
        // Waves across its way and along the arms.
        let q = 9.81 / max(b[2] * b[2], 20.0);
        let inside = smooth(back * 0.36 + 6.0, back * 0.26, side) * smooth(0.0, 40.0, back) * b[3] * sat(1.4 - size * q) * gpu_exp(-back * (1.0 / 1500.0));
        let (e, g) = (0.085 * inside * gpu_cos(back * q), 0.12 * inside * strong * gpu_cos((back * 0.62 + side * 2.0) * q * 1.5));
        let across = if over > 0.0 { g } else { -g };
        sx += -(e + g * 0.3) * a[2] - across * a[3];
        sz += -(e + g * 0.3) * a[3] + across * a[2];
    }
    (foam, sx, sz)
}

//! The sea: waves of a wind sea by Tessendorf's sum. The processor draws their lot once, and the card turns them into
//! slopes for every picture.

use crate::gpu::*;
use crate::World;
use crate::kern::Pix;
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

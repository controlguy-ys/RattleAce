//! The sea: waves of a wind sea by Tessendorf's sum, turned into slopes for every picture on the processor.

use crate::gpu::*;
use crate::math::*;

pub const M: usize = 128;
pub const TILES: [f32; 3] = [613.0, 109.0, 23.0];

#[repr(C, align(16))]
pub struct Sea {
    /// Slopes at the four corners of each cell: along x in the first number and along z in the second.
    pub slope: [[[u32; 2]; M * M]; 3],
    /// The greatest slope that a byte stands for, and the spread of slopes in each tile.
    pub scale: [[f32; 4]; 3],
}
#[repr(C)]
pub struct Swell {
    pub h0: [[[f32; 2]; M * M]; 3],
    pub re: [f32; M * M],
    pub im: [f32; M * M],
    pub bits: [u32; M],
    pub cs: [[f32; 2]; M],
}

fn wave(i: usize) -> f32 {
    if i < M / 2 { i as f32 } else { i as f32 - M as f32 }
}

impl Swell {
    /// Draws the lot of every wave once.
    #[inline(never)]
    pub fn start(&mut self, sea: &mut Sea, wind: f32) {
        let mut rng = Rng::new(4242);
        for i in 0..M {
            let mut r = 0;
            for b in 0..7 {
                r |= (i >> b & 1) << (6 - b);
            }
            self.bits[i] = r as u32;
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
                    let (kx, kz) = (wave(i) * dk, wave(j) * dk);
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
            sea.scale[t] = [max(rms * 4.2, 1e-3), rms * rms, 1.0 / l, 0.0];
        }
    }
    fn turn(&mut self, at: usize, step: usize) {
        for i in 0..M {
            let j = self.bits[i] as usize;
            if j > i {
                let (a, b) = (at + i * step, at + j * step);
                let (x, y) = (self.re[a], self.im[a]);
                (self.re[a], self.im[a]) = (self.re[b], self.im[b]);
                (self.re[b], self.im[b]) = (x, y);
            }
        }
        let mut n = 2;
        while n <= M {
            let (half, jump) = (n / 2, M / n);
            let mut g = 0;
            while g < M {
                for k in 0..half {
                    let [c, s] = self.cs[k * jump];
                    let (a, b) = (at + (g + k) * step, at + (g + k + half) * step);
                    let (x, y) = (self.re[b] * c - self.im[b] * s, self.re[b] * s + self.im[b] * c);
                    let (p, q) = (self.re[a], self.im[a]);
                    (self.re[b], self.im[b]) = (p - x, q - y);
                    (self.re[a], self.im[a]) = (p + x, q + y);
                }
                g += n;
            }
            n *= 2;
        }
    }
    /// One of the three tiles at a time of day.
    #[inline(never)]
    pub fn roll(&mut self, sea: &mut Sea, t: usize, time: f32) {
        let dk = TAU / TILES[t];
        for j in 0..M {
            for i in 0..M {
                let (kx, kz) = (wave(i) * dk, wave(j) * dk);
                let k = (kx * kx + kz * kz).sqrt();
                let a = self.h0[t][j * M + i];
                let b = self.h0[t][((M - j) & (M - 1)) * M + ((M - i) & (M - 1))];
                let w = (9.81 * k).sqrt() * time;
                let (c, s) = (cos(w), sin(w));
                // h = a e^iw + conj(b) e^-iw
                let hr = a[0] * c - a[1] * s + b[0] * c - b[1] * s;
                let hi = a[0] * s + a[1] * c - b[0] * s - b[1] * c;
                // Both slopes at once: i kx h + i (i kz h)
                let q = j * M + i;
                self.re[q] = -kx * hi - kz * hr;
                self.im[q] = kx * hr - kz * hi;
            }
        }
        for j in 0..M {
            self.turn(j * M, 1);
        }
        for i in 0..M {
            self.turn(i, M);
        }
        let k = 127.0 / sea.scale[t][0];
        let b = |v: f32| clamp(v * k, -127.0, 127.0) as i32 as u32 & 255;
        for j in 0..M {
            for i in 0..M {
                let (n, r, d) = (j * M + i, j * M + ((i + 1) & (M - 1)), ((j + 1) & (M - 1)) * M);
                let (p, q) = (d + i, d + ((i + 1) & (M - 1)));
                sea.slope[t][n] = [
                    b(self.re[n]) | b(self.re[r]) << 8 | b(self.re[p]) << 16 | b(self.re[q]) << 24,
                    b(self.im[n]) | b(self.im[r]) << 8 | b(self.im[p]) << 16 | b(self.im[q]) << 24,
                ];
            }
        }
    }
}

/// The slope of the water at a place, and how much more it varies within `size` metres.
#[inline(always)]
pub fn slope(sea: &Sea, x: f32, z: f32, size: f32) -> (f32, f32, f32) {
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
            let w = sea.slope[t][k];
            let (a, b) = (gpu_sq(w[0], u - i, v - j) * q[0] * keep, gpu_sq(w[1], u - i, v - j) * q[0] * keep);
            sx += a * c - b * s;
            sz += a * s + b * c;
        }
        rough += q[1] * (1.0 - keep * keep);
        t += 1;
    }
    (sx, sz, rough)
}

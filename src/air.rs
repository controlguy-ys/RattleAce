//! The air: how it scatters sunlight. After Hillaire, "A Scalable and Production Ready Sky and Atmosphere
//! Rendering Technique". Lengths here are kilometres.

use crate::gpu::*;
use crate::math::*;

pub const GROUND: f32 = 6360.0;
const TOP: f32 = 6460.0;
pub const TW: usize = 256;
pub const TH: usize = 64;
pub const MN: usize = 32;
/// Sunlight above the air.
pub const SUN: V3 = V3 { x: 16.0, y: 15.2, z: 14.4 };

#[repr(C, align(16))]
pub struct Tables {
    pub clear: [[f32; 4]; TW * TH],
    pub again: [[f32; 4]; MN * MN],
}

/// Scattering by air and by haze, and what is lost, at height `h`.
#[inline(always)]
pub fn matter(h: f32, haze: f32) -> (V3, f32, V3) {
    let r = gpu_exp(-h * (1.0 / 8.0));
    let m = gpu_exp(-h * (1.0 / 1.2)) * haze;
    let o = max(0.0, 1.0 - abs(h - 25.0) * (1.0 / 15.0));
    let air = v3(5.802e-3, 13.558e-3, 33.1e-3) * r;
    let mie = 3.996e-3 * m;
    (air, mie, air + v3(1.0, 1.0, 1.0) * (4.44e-3 * m) + v3(0.650e-3, 1.881e-3, 0.085e-3) * o)
}
/// How far a ray from radius `r` goes until it leaves the air, or meets the ground.
#[inline(always)]
fn reach(r: f32, mu: f32, ball: f32) -> f32 {
    let q = r * r * (mu * mu - 1.0) + ball * ball;
    if q < 0.0 { -1.0 } else { -r * mu + q.sqrt() }
}
#[inline(always)]
pub fn hits_ground(r: f32, mu: f32) -> f32 {
    let q = r * r * (mu * mu - 1.0) + GROUND * GROUND;
    if q < 0.0 || mu >= 0.0 { -1.0 } else { -r * mu - q.sqrt() }
}

fn read(t: &[[f32; 4]], w: usize, h: usize, u: f32, v: f32) -> V3 {
    let (x, y) = (clamp(u, 0.0, 1.0) * (w - 1) as i32 as f32, clamp(v, 0.0, 1.0) * (h - 1) as i32 as f32);
    let (i, j) = (min(x, (w - 2) as i32 as f32) as i32 as usize, min(y, (h - 2) as i32 as f32) as i32 as usize);
    let (fx, fy) = (x - i as i32 as f32, y - j as i32 as f32);
    let at = |k: usize| {
        let q = &t[k];
        v3(q[0], q[1], q[2])
    };
    mix3(mix3(at(j * w + i), at(j * w + i + 1), fx), mix3(at((j + 1) * w + i), at((j + 1) * w + i + 1), fx), fy)
}
/// The share of sunlight that comes through the air to radius `r`, when the sun stands at `mu`.
#[inline(always)]
pub fn through(t: &Tables, r: f32, mu: f32) -> V3 {
    let h = (TOP * TOP - GROUND * GROUND).sqrt();
    let rho = max(r * r - GROUND * GROUND, 0.0).sqrt();
    let d = max(reach(r, mu, TOP), 0.0);
    let (d0, d1) = (TOP - r, rho + h);
    read(&t.clear, TW, TH, (d - d0) / (d1 - d0), rho / h)
}
/// The same, and none when the ground is in the way, with a soft edge as wide as the sun.
#[inline(always)]
pub fn sunlight(t: &Tables, r: f32, mu: f32) -> V3 {
    let s = GROUND / r;
    let edge = -max(1.0 - s * s, 0.0).sqrt();
    through(t, r, max(mu, edge)) * smooth(-0.0065, 0.0065, mu - edge)
}
#[inline(always)]
pub fn again(t: &Tables, h: f32, mu: f32) -> V3 {
    read(&t.again, MN, MN, mu * 0.5 + 0.5, h * 0.01)
}
#[inline(always)]
pub fn phase_air(c: f32) -> f32 {
    0.0596831 * (1.0 + c * c)
}
#[inline(always)]
pub fn phase_haze(c: f32) -> f32 {
    let g = 0.80;
    let k = 1.0 + g * g - 2.0 * g * c;
    0.1193662 * (1.0 - g * g) * (1.0 + c * c) / ((2.0 + g * g) * k * max(k, 1e-4).sqrt())
}

/// Light that the air sends along a ray of length `far`, and what comes through it. `shade` tells how much of the
/// sun reaches a place that far along the ray.
#[inline(always)]
pub fn along(t: &Tables, r: f32, d: V3, sun: V3, far: f32, steps: u32, haze: f32, start: f32, shade: impl Fn(f32) -> f32) -> (V3, V3) {
    let c = d.dot(sun);
    let (pr, pm) = (phase_air(c), phase_haze(c));
    let (mut light, mut left) = (ZERO, ONE);
    let mut k = 0;
    let mut before = 0.0;
    while k < steps {
        // Short steps near the eye, where the air is thickest.
        let u = (k + 1) as i32 as f32 / steps as i32 as f32;
        let next = far * u * u;
        let s = before + (next - before) * start;
        let dt = next - before;
        before = next;
        k += 1;
        let q = v3(d.x * s, r + d.y * s, d.z * s);
        let l = q.len();
        let h = max(l - GROUND, 0.0);
        let (a, m, lost) = matter(h, haze);
        let mu = q.dot(sun) / l;
        let s_t = sunlight(t, l, mu) * shade(s);
        let glow = s_t * (a * pr + v3(m, m, m) * pm) + again(t, h, mu) * (a + v3(m, m, m));
        let gone = v3(gpu_exp(-lost.x * dt), gpu_exp(-lost.y * dt), gpu_exp(-lost.z * dt));
        let part = v3((1.0 - gone.x) / max(lost.x, 1e-9), (1.0 - gone.y) / max(lost.y, 1e-9), (1.0 - gone.z) / max(lost.z, 1e-9));
        light = light + left * glow * part;
        left = left * gone;
    }
    (light * SUN, left)
}

impl Tables {
    /// Makes both tables. Once is enough, unless the haze changes.
    #[inline(never)]
    pub fn fill(&mut self, haze: f32) {
        let hh = (TOP * TOP - GROUND * GROUND).sqrt();
        for j in 0..TH {
            for i in 0..TW {
                let (u, v) = (i as f32 / (TW - 1) as f32, j as f32 / (TH - 1) as f32);
                let rho = hh * v;
                let r = (rho * rho + GROUND * GROUND).sqrt();
                let (d0, d1) = (TOP - r, rho + hh);
                let d = d0 + u * (d1 - d0);
                let mu = if d < 1e-4 { 1.0 } else { clamp((hh * hh - rho * rho - d * d) / (2.0 * r * d), -1.0, 1.0) };
                let mut sum = ZERO;
                let n = 48;
                for k in 0..n {
                    let s = d * (k as f32 + 0.5) / n as f32;
                    let l = (r * r + s * s + 2.0 * r * mu * s).sqrt();
                    sum = sum + matter(max(l - GROUND, 0.0), haze).2 * (d / n as f32);
                }
                self.clear[j * TW + i] = [gpu_exp(-sum.x), gpu_exp(-sum.y), gpu_exp(-sum.z), 0.0];
            }
        }
        for j in 0..MN {
            for i in 0..MN {
                let mu = i as f32 / (MN - 1) as f32 * 2.0 - 1.0;
                let r = GROUND + max(j as f32 / (MN - 1) as f32 * 100.0, 0.01);
                let sun = v3((1.0 - mu * mu).max(0.0).sqrt(), mu, 0.0);
                let (mut l2, mut f) = (ZERO, ZERO);
                let n = 8;
                for a in 0..n {
                    for b in 0..n {
                        let (y, p) = (1.0 - 2.0 * (a as f32 + 0.5) / n as f32, TAU * (b as f32 + 0.5) / n as f32);
                        let q = (1.0 - y * y).sqrt();
                        let d = v3(q * cos(p), y, q * sin(p));
                        let floor = hits_ground(r, d.y);
                        let far = if floor > 0.0 { floor } else { reach(r, d.y, TOP) };
                        let mut left = ONE;
                        let m = 20;
                        for k in 0..m {
                            let s = far * (k as f32 + 0.3) / m as f32;
                            let e = v3(d.x * s, r + d.y * s, d.z * s);
                            let l = e.len();
                            let (air, mie, lost) = matter(max(l - GROUND, 0.0), haze);
                            let all = air + v3(mie, mie, mie);
                            let st = sunlight(self, l, e.dot(sun) / l);
                            let dt = far / m as f32;
                            let gone = v3(gpu_exp(-lost.x * dt), gpu_exp(-lost.y * dt), gpu_exp(-lost.z * dt));
                            let part = v3((1.0 - gone.x) / lost.x.max(1e-9), (1.0 - gone.y) / lost.y.max(1e-9), (1.0 - gone.z) / lost.z.max(1e-9));
                            l2 = l2 + left * all * st * part * (1.0 / (4.0 * PI));
                            f = f + left * all * part;
                            left = left * gone;
                        }
                        if floor > 0.0 {
                            let e = v3(d.x * floor, r + d.y * floor, d.z * floor).norm();
                            l2 = l2 + left * sunlight(self, GROUND + 0.001, e.dot(sun)) * (max(e.dot(sun), 0.0) * 0.12 / PI);
                        }
                    }
                }
                let k = 1.0 / (n * n) as f32;
                let (l2, f) = (l2 * k, f * k);
                let q = v3(l2.x / (1.0 - f.x), l2.y / (1.0 - f.y), l2.z / (1.0 - f.z));
                self.again[j * MN + i] = [q.x, q.y, q.z, 0.0];
            }
        }
    }
}

/// How far a ray goes through the air from `h` kilometres up.
#[inline(always)]
pub fn extent(r: f32, mu: f32) -> f32 {
    let floor = hits_ground(r, mu);
    if floor > 0.0 { floor } else { max(reach(r, mu, TOP), 0.0) }
}

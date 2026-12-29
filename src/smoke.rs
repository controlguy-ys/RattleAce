//! Balls of smoke and fire. The processor works out how they shade and light one another; the card follows the ray
//! through each of them.

use crate::World;
use crate::cloud;
use crate::film::{ember, puff};
use crate::frame::*;
use crate::gpu::*;
use crate::kern::*;
use crate::math::*;

const CELLS: usize = 8192;
/// Edges of the cells that smoke is counted in, for small balls, middling ones and great ones.
const EDGE: [f32; 3] = [7.0, 21.0, 63.0];

/// How much smoke and heat there is around, in cells that are found by their place.
#[repr(C)]
pub struct Murk {
    key: [u32; CELLS],
    /// How much light gets lost in it, and how hot it is.
    much: [[f32; 2]; CELLS],
}

impl Murk {
    fn slot(i: i32, j: i32, k: i32, level: usize) -> (usize, u32) {
        let h = hash2(i.wrapping_mul(73) ^ level as i32, j.wrapping_mul(1009) ^ k);
        ((h as usize) & (CELLS - 1), h | 1)
    }
    fn put(&mut self, p: V3, level: usize, a: f32, heat: f32) {
        let q = p * (1.0 / EDGE[level]);
        let (i, j, k) = (q.x.floor(), q.y.floor(), q.z.floor());
        let (u, v, w) = (q.x - i, q.y - j, q.z - k);
        for n in 0..8 {
            let (x, y, z) = (n & 1, n >> 1 & 1, n >> 2);
            let part = (if x == 1 { u } else { 1.0 - u }) * (if y == 1 { v } else { 1.0 - v }) * if z == 1 { w } else { 1.0 - w };
            let (s, tag) = Self::slot(i as i32 + x, j as i32 + y, k as i32 + z, level);
            if self.key[s] == 0 {
                self.key[s] = tag;
                self.much[s] = [0.0, 0.0];
            }
            // Two cells seldom want the same slot; the later one then goes without.
            if self.key[s] == tag {
                self.much[s][0] += a * part;
                self.much[s][1] += heat * part;
            }
        }
    }
    fn get(&self, p: V3, level: usize) -> (f32, f32) {
        let q = p * (1.0 / EDGE[level]);
        let (i, j, k) = (q.x.floor(), q.y.floor(), q.z.floor());
        let (u, v, w) = (q.x - i, q.y - j, q.z - k);
        let (mut a, mut heat) = (0.0, 0.0);
        for n in 0..8 {
            let (x, y, z) = (n & 1, n >> 1 & 1, n >> 2);
            let (s, tag) = Self::slot(i as i32 + x, j as i32 + y, k as i32 + z, level);
            if self.key[s] == tag {
                let part = (if x == 1 { u } else { 1.0 - u }) * (if y == 1 { v } else { 1.0 - v }) * if z == 1 { w } else { 1.0 - w };
                a += self.much[s][0] * part;
                heat += self.much[s][1] * part;
            }
        }
        (a, heat)
    }
    /// Tells each ball how much sun and sky the others leave it, and how much of their fire falls on it.
    pub fn shade(&mut self, puffs: &mut [Puff], eye: V3, sun: V3) {
        let ball = |q: &Puff| q.kind == puff::SMOKE || q.kind == puff::FIRE;
        self.key = [0; CELLS];
        for q in puffs.iter() {
            if ball(q) {
                for level in 0..3 {
                    let r = q.size / EDGE[level];
                    let full = min(r * r * 2.2, 1.0) * q.alpha;
                    if full > 0.004 {
                        self.put(eye + q.p, level, full, full * q.heat);
                    }
                }
            }
        }
        for q in puffs.iter_mut() {
            if !ball(q) {
                continue;
            }
            let level = if q.size < 5.0 { 0 } else if q.size < 15.0 { 1 } else { 2 };
            let (p, e) = (eye + q.p, EDGE[level]);
            let way = self.get(p + sun * (e * 0.8), level).0 + self.get(p + sun * (e * 1.9), level).0;
            let up = self.get(p + UP * (e * 0.9), level).0;
            let (here, heat) = self.get(p, level);
            q.to = v3(exp_neg(way * 0.85), 0.30 + 0.70 * exp_neg(up * 0.5 + here * 0.18), min(max(heat - q.heat * q.alpha * 0.3, 0.0), 1.6));
        }
    }
}

/// One ray through a ball of smoke, from the front to the back. It is thick where its billows are, the sun has to
/// come through the rest of it, and where it is hot it glows by itself.
#[inline(always)]
pub fn billow(w: &World, x: f32, y: f32, u: f32, v: f32, nth: u32, scene: f32, far: f32, size: f32, alpha: f32, heat: f32, c: V3) -> [u32; 2] {
    let l = &w.live;
    let round = u * u + v * v;
    if round >= 1.0 {
        return [0, 0];
    }
    let q = &l.puffs[nth as usize];
    let h = (1.0 - round).sqrt();
    // Small in the picture, it needs fewer looks.
    let wide = size / far * fl(l.h) / l.tall;
    let n = if wide > 130.0 { 7 } else if wide > 40.0 { 5 } else { 3 };
    let (r, _) = dice(x as i32 as u32 >> 1, y as i32 as u32 >> 1, l.count, 11);
    let step = 2.0 * h / n as f32;
    let (sx, sy, sz) = (q.seed * 0.37, q.seed * 0.71 - l.time * 0.010, q.seed * 0.53 + l.time * 0.004);
    let to = max(-l.cam.z.dot(l.sun), 0.0);
    let shine = l.sunny * (q.to.x * (0.17 + 0.30 * to * to * to * to));
    let near = smooth(0.4, 5.0, far);
    let gone = (1.0 - alpha) * 0.55;
    let mut sum = ZERO;
    let mut left = 1.0;
    let mut k = 0;
    while k < n {
        let s = h - step * (k as f32 + r);
        k += 1;
        let o = l.cam.x * u + l.cam.y * v + l.cam.z * s;
        let r2 = round + s * s;
        let (px, py, pz) = (o.x * 0.180 + sx, o.y * 0.180 + sy, o.z * 0.180 + sz);
        let (b, m) = cloud::noise(w, px, py, pz);
        let (f, _) = cloud::noise(w, px * 3.7, py * 3.7, pz * 3.7);
        let b = b + (f - 0.5) * 0.36;
        let body = 1.0 - r2;
        let d = body * 1.30 + (b - 0.5) * 2.1 + (m - 0.5) * 0.7 - 0.42 - gone;
        if d > 0.0 {
            let d = min(d * 3.2, 1.0);
            let free = sat((scene - (far - s * size)) / (step * size) + 0.5);
            let a = 1.0 - gpu_exp(-d * step * 7.0 * free * near);
            // The way of the sun through the ball, and what stands in it.
            let e = o.dot(l.sun);
            let way = (e * e + body).sqrt() - e;
            let (g, _) = cloud::noise(w, px + l.sun.x * 0.045, py + l.sun.y * 0.045, pz + l.sun.z * 0.045);
            let thick = way * (0.25 + 2.6 * sat(g * 1.3 - 0.35 + body * 0.35));
            let sun = 0.78 * gpu_exp(-thick * 2.4) + 0.22 * gpu_exp(-thick * 0.45);
            let sky = mix3(l.sky_low, l.sky_up, 0.5 + 0.5 * o.y) * (q.to.y * (0.42 + 0.58 * (1.0 - body)));
            let mut e = c * (shine * sun + sky + v3(1.5, 0.52, 0.13) * (q.to.z * (0.5 + 0.5 * b)));
            // Billows cool from the outside; the fire is seen between them.
            let t = heat * (0.55 + 0.70 * body) - (b - 0.30) * 1.25;
            if t > 0.0 {
                let t = min(t, 1.10);
                e = e * (1.0 - sat(t * 1.6)) + ember(t) * (t * 7.5);
            }
            sum = sum + e * (left * a);
            left *= 1.0 - a;
        }
    }
    put(sum * sat(alpha * 6.0), (1.0 - left) * sat(alpha * 6.0))
}

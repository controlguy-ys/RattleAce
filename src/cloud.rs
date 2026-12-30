//! Clouds with a volume of their own: noise carved once on the graphics card, then followed by every ray.

use crate::World;
use crate::gpu::*;
use crate::kern::Pix;
use crate::math::*;

pub const V: u32 = 128;
const CELLS: usize = 128 * 128 * 128;
const SMALL: usize = 32 * 32 * 32;
/// The layer that clouds lie in, in metres.
pub const FLOOR: f32 = 1650.0;
pub const ROOF: f32 = 4300.0;

#[repr(C, align(16))]
pub struct Sky {
    /// The eight corners of each cell: billows in the first two numbers, bubbles in the others.
    pub vol: [[u32; 4]; CELLS],
    pub small: [[u32; 4]; SMALL],
}
/// Where the card carves, in a buffer that is thrown away afterwards.
#[repr(C, align(16))]
pub struct Bake {
    pub raw: [u32; CELLS + SMALL],
    /// Keeps `vol` at a multiple of 16 bytes, since the page finds it by counting back from the end.
    pub pad: [u32; 4],
    pub vol: [[u32; 4]; CELLS + SMALL],
}

fn hash3(x: u32, y: u32, z: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E3779B1) ^ y.wrapping_mul(0x85EBCA77) ^ z.wrapping_mul(0xC2B2AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A2D39);
    h ^ h >> 15
}
/// Distance to the nearest of points strewn one to a cell, repeating after `n` cells. One at a point.
fn bubbles(p: V3, n: u32) -> f32 {
    let k = n as i32 as f32;
    let q = p * k;
    let (cx, cy, cz) = (q.x.floor(), q.y.floor(), q.z.floor());
    let mut best = 1.0;
    let mut i = 0;
    while i < 27 {
        let (dx, dy, dz) = ((i % 3) as i32 as f32 - 1.0, (i / 3 % 3) as i32 as f32 - 1.0, (i / 9) as i32 as f32 - 1.0);
        let (x, y, z) = (cx + dx, cy + dy, cz + dz);
        let wrap = |v: f32| (v - (v / k).floor() * k) as i32 as u32;
        let h = hash3(wrap(x), wrap(y), wrap(z) + n * 71);
        let e = v3(x + (h & 1023) as i32 as f32 * (1.0 / 1023.0), y + (h >> 10 & 1023) as i32 as f32 * (1.0 / 1023.0), z + (h >> 20 & 1023) as i32 as f32 * (1.0 / 1023.0)) - q;
        best = min(best, e.dot(e));
        i += 1;
    }
    1.0 - best.sqrt()
}
fn grain(p: V3, n: u32) -> f32 {
    let k = n as i32 as f32;
    let q = p * k;
    let c = v3(q.x.floor(), q.y.floor(), q.z.floor());
    let f = q - c;
    let u = v3(f.x * f.x * f.x * (f.x * (f.x * 6.0 - 15.0) + 10.0), f.y * f.y * f.y * (f.y * (f.y * 6.0 - 15.0) + 10.0), f.z * f.z * f.z * (f.z * (f.z * 6.0 - 15.0) + 10.0));
    let mut s = 0.0;
    let mut i = 0u32;
    while i < 8 {
        let (dx, dy, dz) = ((i & 1) as i32 as f32, (i >> 1 & 1) as i32 as f32, (i >> 2) as i32 as f32);
        let wrap = |v: f32| (v - (v / k).floor() * k) as i32 as u32;
        let h = hash3(wrap(c.x + dx), wrap(c.y + dy), wrap(c.z + dz) + n * 131);
        // One of sixteen ways that the noise climbs.
        let g = v3((h & 255) as i32 as f32 - 127.5, (h >> 8 & 255) as i32 as f32 - 127.5, (h >> 16 & 255) as i32 as f32 - 127.5).norm();
        let w = (if dx > 0.5 { u.x } else { 1.0 - u.x }) * (if dy > 0.5 { u.y } else { 1.0 - u.y }) * if dz > 0.5 { u.z } else { 1.0 - u.z };
        s += w * g.dot(f - v3(dx, dy, dz));
        i += 1;
    }
    s
}
#[inline(always)]
fn remap(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    c + (x - a) / (b - a) * (d - c)
}

/// One cell of the volumes, before the corners are gathered.
#[inline(always)]
pub fn carve(_w: &World, b: &mut Bake, x: u32, y: u32) {
    let k = y * 2048 + x;
    if k >= (CELLS + SMALL) as u32 {
        return;
    }
    let small = k >= CELLS as u32;
    let q = if small { k - CELLS as u32 } else { k };
    let (n, bits) = if small { (32.0, 5) } else { (128.0, 7) };
    let m = (1u32 << bits) - 1;
    let p = v3((q & m) as i32 as f32, (q >> bits & m) as i32 as f32, (q >> (bits * 2)) as i32 as f32) * (1.0 / n);
    let (mut shape, mut fine) = (0.0, 0.0);
    // One loop for both, so that the card has each piece of code once.
    let mut i = 0;
    let mut a = 0.5;
    while i < 3 {
        let f = if small { 2u32 << i } else { 6u32 << i };
        fine += bubbles(p, f) * a;
        a *= 0.5;
        i += 1;
    }
    fine = sat(fine * 1.15);
    if !small {
        let mut i = 0;
        let mut a = 1.0;
        while i < 6 {
            shape += grain(p, 4u32 << i) * a;
            a *= 0.55;
            i += 1;
        }
        shape = sat(shape * 0.62 + 0.5);
        shape = sat(remap(shape, 0.0, 1.0, fine * 0.92, 1.0));
    }
    b.raw[k as usize] = (shape * 255.0 + 0.5) as i32 as u32 | ((fine * 255.0 + 0.5) as i32 as u32) << 8;
}
#[inline(always)]
pub fn gather(_w: &World, b: &mut Bake, x: u32, y: u32) {
    let k = y * 2048 + x;
    if k >= (CELLS + SMALL) as u32 {
        return;
    }
    let small = k >= CELLS as u32;
    let base = if small { CELLS as u32 } else { 0 };
    let q = k - base;
    let bits = if small { 5 } else { 7 };
    let m = (1u32 << bits) - 1;
    let (i, j, l) = (q & m, q >> bits & m, q >> (bits * 2));
    let (mut a, mut c, mut e, mut f) = (0u32, 0u32, 0u32, 0u32);
    let mut n = 0;
    while n < 4 {
        let (u, v) = ((i + (n & 1)) & m, (j + (n >> 1)) & m);
        let near = b.raw[(base + (l << (bits * 2) | v << bits | u)) as usize];
        let far = b.raw[(base + (((l + 1) & m) << (bits * 2) | v << bits | u)) as usize];
        a |= (near & 255) << (n * 8);
        c |= (far & 255) << (n * 8);
        e |= (near >> 8) << (n * 8);
        f |= (far >> 8) << (n * 8);
        n += 1;
    }
    b.vol[k as usize] = [a, c, e, f];
}

/// Bubbles and billows at a place, which repeat after one.
#[inline(always)]
pub fn noise(w: &World, x: f32, y: f32, z: f32) -> (f32, f32) {
    let (x, y, z) = (x * 128.0, y * 128.0, z * 128.0);
    let (i, j, k) = (x.floor(), y.floor(), z.floor());
    let q = w.sky.vol[((k as i32 as u32 & 127) << 14 | (j as i32 as u32 & 127) << 7 | i as i32 as u32 & 127) as usize];
    (gpu_tri(q[2], q[3], x - i, y - j, z - k), gpu_tri(q[0], q[1], x - i, y - j, z - k))
}
#[inline(always)]
fn bulges(w: &World, x: f32, y: f32, z: f32) -> f32 {
    let (x, y, z) = (x * 128.0, y * 128.0, z * 128.0);
    let (i, j, k) = (x.floor(), y.floor(), z.floor());
    let q = w.sky.vol[((k as i32 as u32 & 127) << 14 | (j as i32 as u32 & 127) << 7 | i as i32 as u32 & 127) as usize];
    gpu_tri(q[2], q[3], x - i, y - j, z - k)
}
#[inline(always)]
fn wisps(w: &World, x: f32, y: f32, z: f32) -> f32 {
    let (x, y, z) = (x * 32.0, y * 32.0, z * 32.0);
    let (i, j, k) = (x.floor(), y.floor(), z.floor());
    let q = w.sky.small[((k as i32 as u32 & 31) << 10 | (j as i32 as u32 & 31) << 5 | i as i32 as u32 & 31) as usize];
    gpu_tri(q[2], q[3], x - i, y - j, z - k)
}

/// How thick the clouds are at a place in the world, `h` of the way up in their layer.
#[inline(always)]
pub fn density(w: &World, p: V3, h: f32, fine: bool, close: f32) -> f32 {
    if h <= 0.0 || h >= 1.0 {
        return 0.0;
    }
    let x = p.x + w.live.wind.x * w.live.time + h * 340.0;
    let z = p.z + w.live.wind.z * w.live.time;
    // The weather: where clouds gather, and how high they grow.
    let a = bulges(w, x * (1.0 / 41000.0) + 0.37, 0.21, z * (1.0 / 41000.0));
    let b = bulges(w, x * (1.0 / 15500.0), 0.63, z * (1.0 / 15500.0) + 0.11);
    let cover = sat((a * 0.62 + b * 0.50 - 0.520 + 0.022 * w.live.wet) * 3.0 + w.live.cover * 2.5);
    if cover <= 0.01 {
        return 0.0;
    }
    // Rain clouds lie flat and close, so that there is a sky above them.
    let up = h / mix(0.20 + 0.78 * smooth(0.10, 0.80, cover), 0.40, w.live.wet);
    let body = smooth(0.0, 0.05, h) * sat(1.12 - up * up * 0.9);
    let (c, s) = noise(w, x * (1.0 / 6100.0), p.y * (1.0 / 5200.0), z * (1.0 / 6100.0));
    // Where the weather ends, clouds thin out to nothing before they are cut off.
    let cut = 0.64 - cover * 0.44 + 0.22 * (1.0 - smooth(0.0, 0.24, cover));
    let d = ((c * 0.80 + s * 0.30) * body - cut) / (1.0 - cut);
    if d <= 0.0 {
        return 0.0;
    }
    if !fine {
        // About what the gaps leave of it, for shadows and for clouds far away.
        let d = sat(d * 2.4 - mix(0.24, 0.10, w.live.wet));
        return d * mix(0.4, 1.0, smooth(0.0, 0.4, h)) + 0.001;
    }
    // Lumps upon lumps. The two sizes lie askew, so that nobody sees them repeat.
    let m = bulges(w, x * (1.0 / 2300.0) + z * (1.0 / 5200.0), p.y * (1.0 / 2300.0), z * (1.0 / 2300.0) - x * (1.0 / 5200.0));
    let n = wisps(w, (x * 0.80 + z * 0.60) * (1.0 / 460.0), (p.y + x * 0.2) * (1.0 / 460.0) - w.live.time * 0.003, (z * 0.80 - x * 0.60) * (1.0 / 460.0));
    let e = (1.0 - m) * 0.60 + (1.0 - n) * 0.40;
    // Wispy below, and round like cauliflower above.
    let e = mix((1.0 - e) * 0.8, e, smooth(0.02, 0.16, h));
    // They eat deep into it, so that light and sky come through between the heaps. Only rain clouds stay closed.
    let mut d = d - sat((e - 0.30) * 1.8) * mix(0.60, 0.38, w.live.wet) * (1.0 - sat(d * 1.25) * 0.72);
    if close > 0.0 && d > 0.0 && d < 0.40 {
        // Near the eye the rim frays out into shreds, drawn along by the lumps.
        let g = wisps(w, (x * 0.62 - z * 0.78) * (1.0 / 126.0) + n * 0.9, p.y * (1.0 / 104.0) + m * 0.8, (z * 0.62 + x * 0.78) * (1.0 / 126.0) + n * 0.6);
        d -= (1.0 - g) * 0.26 * close * smooth(0.40, 0.03, d);
    }
    // Thin at the rim, and only well inside as thick as it gets.
    let d = sat(d * mix(2.2, 3.2, smooth(0.03, 0.18, h)) * (1.0 + 1.2 * w.live.wet));
    d * mix(0.16 + 0.84 * d, 1.5, w.live.wet) * (0.62 + 0.38 * n) * mix(0.4, 1.0, smooth(0.0, 0.4, h))
}
const THICK: f32 = 0.040;

/// The share of sunlight that clouds let through to a place in the world.
#[inline(always)]
pub fn overcast(w: &World, p: V3) -> f32 {
    let s = w.live.sun;
    if s.y < 0.02 || p.y > ROOF || w.live.mode & 8 != 0 {
        return 1.0;
    }
    let (mut sum, mut k) = (0.0, 0);
    while k < 3 {
        let h = 0.14 + 0.20 * k as f32;
        let y = FLOOR + (ROOF - FLOOR) * h;
        if y > p.y {
            sum += density(w, p + s * ((y - p.y) / s.y), h, false, 0.0);
        }
        k += 1;
    }
    let far = (ROOF - FLOOR) * 0.20 / max(s.y, 0.18);
    0.08 + 0.92 * gpu_exp(-sum * far * THICK * 0.60)
}

#[inline(always)]
fn lobe(c: f32, g: f32) -> f32 {
    let k = 1.0 + g * g - 2.0 * g * c;
    0.0795775 * (1.0 - g * g) / (k * k.sqrt())
}

/// The clouds along a ray from the eye: their light, what comes through, and how far away they are on average.
#[inline(always)]
pub fn follow(w: &World, d: V3, far: f32, dice: f32, steps: u32) -> (V3, f32, f32) {
    let eye = w.live.cam.t;
    let none = (ZERO, 1.0, 60000.0);
    if w.live.mode & 8 != 0 {
        return none;
    }
    let (lo, hi) = ((FLOOR - eye.y) / if abs(d.y) < 1e-5 { 1e-5 } else { d.y }, (ROOF - eye.y) / if abs(d.y) < 1e-5 { 1e-5 } else { d.y });
    let mut t0 = max(min(lo, hi), 0.0);
    let mut t1 = min(max(lo, hi), min(far, 52000.0));
    if (eye.y < FLOOR && d.y <= 0.0) || (eye.y > ROOF && d.y >= 0.0) || t0 >= t1 {
        return none;
    }
    if eye.y > FLOOR && eye.y < ROOF {
        t0 = 0.0;
    }
    let sun = w.live.sun;
    let c = d.dot(sun);
    let mut light = ZERO;
    let (mut left, mut sum, mut weight) = (1.0, 0.0, 0.0);
    let mut k = 0;
    let mut t = t0;
    // A short way, to something close by in a cloud, is cut in three; a long one gets longer steps farther out.
    let short = t1 - t0 < 160.0;
    let third = (t1 - t0) * 0.34;
    let step = |t: f32| if short { third } else { 17.0 + t * 0.0085 };
    // As far as a long step, or the steps would show as ripples.
    t += step(t) * dice * if short { 1.0 } else { 5.0 };
    // How many more short steps it takes before it dares long ones again.
    let mut inside = if short { 9 } else { 0 };
    while k < steps {
        if t >= t1 || left < 0.02 {
            break;
        }
        k += 1;
        let dt = step(t);
        let p = eye + d * t;
        let y = p.y + t * t * crate::land::ROUND;
        let h = (y - FLOOR) / (ROOF - FLOOR);
        if inside == 0 {
            if density(w, v3(p.x, y, p.z), h, false, 0.0) > 0.0 {
                // Back to where the cloud may have begun.
                inside = 8;
                t = max(t - dt * 4.4, t0);
            } else {
                t += dt * 5.0;
            }
            continue;
        }
        // Close to the eye it is thinner than it should be, so that nobody loses sight of his own wings.
        let v = density(w, v3(p.x, y, p.z), h, t < 26000.0, smooth(5200.0, 1800.0, t)) * mix(0.30, 1.0, smooth(8.0, 150.0, t));
        if v > 0.004 {
            // How much cloud lies between here and the sun.
            let (mut deep, mut j, mut reach) = (0.0, 0, 38.0);
            let mut q = p;
            while j < 5 {
                q = q + sun * reach;
                deep += density(w, q, (q.y + t * t * crate::land::ROUND - FLOOR) / (ROOF - FLOOR), j < 2 && t < 9000.0, 0.0) * reach;
                reach *= 1.95;
                j += 1;
            }
            let deep = deep * THICK * 1.25;
            // Light that has bounced once, twice and three times.
            let glow = gpu_exp(-deep) * (lobe(c, 0.80) * 0.45 + lobe(c, -0.18) * 0.55) + gpu_exp(-deep * 0.20) * (lobe(c * 0.9, 0.42) * 0.42 + 0.0795775 * 0.14) + 0.0795775 * 0.62 / (1.0 + deep * 0.085);
            let dark = 1.0 - 0.46 * gpu_exp(-v * 26.0 - deep * 2.0);
            let s = w.live.sunny * (glow * dark * 2.2) + (w.live.sky_up * (0.40 + 0.60 * h) + w.live.sky_low * (0.50 * (1.0 - h))) * (0.52 * (0.50 + 0.50 * gpu_exp(-deep * 0.12)));
            let gone = gpu_exp(-v * dt * THICK);
            light = light + s * (left * (1.0 - gone));
            weight += left * (1.0 - gone);
            sum += t * left * (1.0 - gone);
            left *= gone;
            inside = 5;
            t += dt;
        } else {
            inside -= 1;
            t += dt;
        }
    }
    if left < 0.02 {
        left = 0.0;
    }
    (light, left, if weight > 0.0 { sum / weight } else { 60000.0 })
}

/// Thin ice clouds, high above everything: how much of the sky they veil.
#[inline(always)]
pub fn veil(w: &World, d: V3) -> f32 {
    if d.y < 0.02 {
        return 0.0;
    }
    let t = (9800.0 - w.live.cam.t.y) / d.y;
    if t < 0.0 {
        return 0.0;
    }
    let (x, z) = (w.live.cam.t.x + d.x * t + w.live.time * 14.0, w.live.cam.t.z + d.z * t);
    let (a, _) = noise(w, x * (1.0 / 52000.0), 0.35, z * (1.0 / 31000.0));
    let (b, c) = noise(w, x * (1.0 / 17000.0) + a * 0.35, 0.8, z * (1.0 / 8200.0) + a * 0.5);
    let (e, _) = noise(w, x * (1.0 / 5300.0) + b * 0.3, 0.1, z * (1.0 / 2600.0) + a * 0.4);
    let s = smooth(0.52, 1.0, a * 0.80 + b * 0.32) * (0.45 + 0.55 * b) * (0.65 + 0.35 * e) * (0.7 + 0.3 * c);
    s * smooth(0.02, 0.20, d.y) * 0.60
}
#[allow(dead_code)]
fn unused(_: &Pix) {}

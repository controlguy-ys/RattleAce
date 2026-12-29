//! What things are made of: paint, metal, cloth and screens, and the ground with its fields, woods, rock and snow.

use crate::World;
use crate::cloud::noise;
use crate::frame::*;
use crate::gpu::*;
use crate::land::*;
use crate::leaves::Crown;
use crate::math::*;
use crate::mesh::*;
use crate::jet::MOST;
use crate::places::*;

pub const SKIN_W: usize = 2048;
pub const SKIN_H: usize = 1024;
pub const PIT: usize = 1024;
pub const SCREEN_W: usize = 1024;
pub const SCREEN_H: usize = 512;

/// Pictures that the page paints when it starts: aircraft and the cockpit's lettering.
#[repr(C, align(16))]
pub struct Paint {
    pub skin: [[u32; SKIN_W * SKIN_H]; 3],
    pub pit: [u32; PIT * PIT],
    /// Friends who fly other types, half as large.
    pub more: [[u32; SKIN_W * SKIN_H / 4]; MOST - 3],
    /// By how much each aircraft is shrunk to fit its picture.
    pub fit: [f32; 12],
}

/// A place on a surface and what it is like there. Colors are light, not numbers for a screen.
#[derive(Clone, Copy)]
pub struct Spot {
    pub n: V3,
    pub color: V3,
    pub rough: f32,
    pub metal: f32,
    /// Light of its own, in units of its color.
    pub glow: f32,
    /// How much of the sky it sees past what is close to it.
    pub open: f32,
}
#[inline(always)]
pub fn square(c: V3) -> V3 {
    c * c
}
#[inline(always)]
pub fn tone(c: u32) -> V3 {
    square(unpack(c))
}
const fn h(c: u32) -> V3 {
    let (r, g, b) = ((c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0);
    V3 { x: r * r, y: g * g, z: b * b }
}

/// Four points of a picture, mixed. The last number comes out of 0..1 as well.
#[inline(always)]
fn blend4(a: u32, b: u32, c: u32, d: u32, u: f32, v: f32) -> (V3, f32) {
    let k = 1.0 / 255.0;
    let w = (((1.0 - u) * (1.0 - v)) * k, (u * (1.0 - v)) * k, ((1.0 - u) * v) * k, (u * v) * k);
    let q = |s: u32| (a >> s & 255) as i32 as f32 * w.0 + (b >> s & 255) as i32 as f32 * w.1 + (c >> s & 255) as i32 as f32 * w.2 + (d >> s & 255) as i32 as f32 * w.3;
    (square(v3(q(0), q(8), q(16))), q(24))
}
#[inline(always)]
pub fn lit_picture(px: &[u32], w: u32, hh: u32, x: f32, y: f32) -> (V3, f32) {
    let (x, y) = (clamp(x - 0.5, 0.0, w as i32 as f32 - 1.01), clamp(y - 0.5, 0.0, hh as i32 as f32 - 1.01));
    let (i, j) = (x.floor(), y.floor());
    let k = j as i32 as u32 * w + i as i32 as u32;
    blend4(px[k as usize], px[(k + 1) as usize], px[(k + w) as usize], px[(k + w + 1) as usize], x - i, y - j)
}

/// A point of one of the pictures: three aircraft, the cockpit, its screens, and then the friends' aircraft.
#[inline(always)]
fn ink(w: &World, who: u32, k: u32) -> u32 {
    if who < 3 {
        w.paint.skin[who as usize][k as usize]
    } else if who == 3 {
        w.paint.pit[k as usize]
    } else if who == 4 {
        w.screens[k as usize]
    } else {
        w.paint.more[who as usize - 5][k as usize]
    }
}

/// The thing that a ray met. `size` is how large a point of the picture is there.
#[inline(always)]
pub fn thing(w: &World, id: u32, tri: u32, u: f32, v: f32, d: V3, size: f32) -> Spot {
    let q = &w.live.things[id as usize];
    let (t, f) = (&w.shapes.tris[tri as usize], &w.shapes.faces[tri as usize]);
    let c = 1.0 - u - v;
    let mut ln = unfold(f.n[0]) * c + unfold(f.n[1]) * u + unfold(f.n[2]) * v;
    let turn = |l: V3| v3(q.rx[0] * l.x + q.ry[0] * l.y + q.rz[0] * l.z, q.rx[1] * l.x + q.ry[1] * l.y + q.rz[1] * l.z, q.rx[2] * l.x + q.ry[2] * l.y + q.rz[2] * l.z).norm();
    let mut n = turn(ln);
    let g = turn(t.e.cross(t.f));
    let g = if g.dot(d) > 0.0 { -g } else { g };
    // Seen from behind, it is the other side that shows.
    if n.dot(g) < 0.0 {
        n = -n;
        ln = -ln;
    }
    // A normal that leans away from the eye would make black rims.
    let away = n.dot(d);
    if away > -0.02 {
        n = (n - d * (away + 0.02)).norm();
    }
    let p = t.p + t.e * u + t.f * v;
    let mut s = Spot { n, color: tone(f.color), rough: 0.5, metal: 0.0, glow: 0.0, open: 1.0 };
    let pu = gpu_half_a(f.uv[0]) * c + gpu_half_a(f.uv[1]) * u + gpu_half_a(f.uv[2]) * v;
    let pv = gpu_half_b(f.uv[0]) * c + gpu_half_b(f.uv[1]) * u + gpu_half_b(f.uv[2]) * v;
    let m = t.mat;
    // Pictures are read in one place, whichever it is.
    let painted = m == mat::PAINT || m == mat::SKIN2 || m >= mat::SKIN3 && m < mat::STEEL;
    if painted || m == mat::LABEL || m == mat::SCREEN {
        let mut at = (0u32, 0.0, 0.0);
        if painted {
            let who = if m == mat::PAINT { 0u32 } else if m == mat::SKIN2 { 1 } else { m - mat::SKIN3 + 2 };
            let k = 51.2 * w.paint.fit[who as usize];
            let row = p.z * k + 512.0;
            let col = if ln.y > 0.55 {
                p.x * k + 384.0
            } else if ln.y < -0.55 {
                p.x * k + 1152.0
            } else {
                clamp((p.y + 1.2) * k, 1.0, 254.0) + if ln.x > 0.0 { 1536.0 } else { 1792.0 }
            };
            at = if who < 3 { (who, col, row) } else { (who + 2, col * 0.5, row * 0.5) };
        } else if m == mat::LABEL {
            at = (3, pu * PIT as f32, pv * PIT as f32);
        } else {
            at = (4, pu * SCREEN_W as f32, pv * SCREEN_H as f32);
        }
        let (wide, high) = if at.0 < 3 { (SKIN_W as u32, SKIN_H as u32) } else if at.0 > 4 { (SKIN_W as u32 / 2, SKIN_H as u32 / 2) } else if at.0 == 3 { (PIT as u32, PIT as u32) } else { (SCREEN_W as u32, SCREEN_H as u32) };
        let (x, y) = (clamp(at.1 - 0.5, 0.0, wide as i32 as f32 - 1.01), clamp(at.2 - 0.5, 0.0, high as i32 as f32 - 1.01));
        let (i, j) = (x.floor(), y.floor());
        let k = j as i32 as u32 * wide + i as i32 as u32;
        let who = at.0;
        let (c, a) = blend4(ink(w, who, k), ink(w, who, k + 1), ink(w, who, k + wide), ink(w, who, k + wide + 1), x - i, y - j);
        s.color = c;
        if painted {
            let (e, b) = noise(w, p.x * 0.19, p.y * 0.19 + 0.3, p.z * 0.07);
            s.rough = mix(0.30, 0.62, a) + (b - 0.5) * 0.12;
            s.color = s.color * (0.90 + 0.20 * e);
        } else if m == mat::LABEL {
            s.rough = 0.52;
            // Lettering glows faintly.
            s.glow = (1.0 - a) * 1.5;
        } else {
            s.rough = 0.10;
            s.glow = 2.6 * w.live.focus;
        }
    }
    if m == mat::METAL || m == mat::PIPE {
        let (e, b) = noise(w, p.x * 0.7, p.y * 0.7 + 0.3, p.z * 0.23);
        s.metal = 1.0;
        s.rough = 0.30 + 0.25 * b;
        s.color = s.color * (0.75 + 0.45 * e);
        if m == mat::PIPE {
            s.rough = 0.55;
            // Deep in the pipe it is hottest.
            s.metal = 0.6;
            let hot = q.glow;
            if hot > 0.01 {
                s.color = mix3(s.color, v3(1.0, 0.36, 0.10), min(hot, 1.0));
                s.glow = hot * hot * 14.0;
            }
        }
    }
    if m == mat::RUBBER {
        s.rough = 0.82;
    }
    if m == mat::PLASTIC {
        // The grain of cast parts, where the eye is near enough to see it.
        let (_, b) = noise(w, p.x * 9.0, p.y * 9.0, p.z * 9.0);
        s.rough = 0.48 + 0.22 * b;
        s.color = s.color * (0.88 + 0.24 * b);
    }
    if m == mat::CLOTH {
        let (e, b) = noise(w, p.x * 6.0, p.y * 6.0, p.z * 6.0);
        s.rough = 0.92;
        s.color = s.color * (0.70 + 0.35 * e + 0.25 * b);
    }
    if m == mat::LEAF {
        let (e, b) = noise(w, p.x * 0.27, p.y * 0.27, p.z * 0.27);
        s.rough = 0.80;
        // Bunches lie every way, each with a green of its own, and the sun shines through them.
        let q = p * 2.3;
        let h = hash2(q.x.floor() as i32 ^ (q.z.floor() as i32) << 8, q.y.floor() as i32);
        let k = smooth(0.50, 0.12, size);
        let (r0, r1, r2) = ((h >> 24) as i32 as f32 * 0.0039 - 0.5, (h >> 4 & 255) as i32 as f32 * 0.0039 - 0.5, (h >> 12 & 255) as i32 as f32 * 0.0039 - 0.5);
        s.color = s.color * ((0.50 + 0.70 * e + 0.40 * b) * (1.0 + 0.55 * k * r0));
        s.n = (s.n + v3(e - 0.5, 0.35, b - 0.5) * 0.8 + v3(r1, r0, r2) * (1.1 * k)).norm();
        let back = max(-n.dot(w.live.sun), 0.0) * max(d.dot(w.live.sun), 0.0);
        s.glow = back * w.live.sunny.y * 0.22;
        s.open = 0.55 + 0.45 * sat(ln.y * 0.5 + 0.5);
    }
    if m == mat::LAMP {
        s.glow = 2.0 + 9.0 * w.live.night;
        s.rough = 0.2;
    }
    if m == mat::MIRROR {
        s.metal = 1.0;
        s.rough = 0.0;
        s.color = v3(0.86, 0.88, 0.88);
    }
    if m == mat::STEEL || m == mat::ALLOY {
        let e = plates(w, &mut s, p, ln, size, m == mat::ALLOY);
        if e.dot(e) > 1e-6 {
            s.n = (s.n + turn(e) * e.len()).norm();
        }
    }
    if m == mat::HULL {
        let (e, b) = noise(w, p.x * 0.05, p.y * 0.012 + 0.3, p.z * 0.05);
        s.rough = 0.45 + 0.2 * b;
        s.color = s.color * (0.72 + 0.4 * e);
        // Plates, and rust that runs down from their edges.
        let seam = max(smooth(0.02, 0.0, abs(fract(p.z * 0.125) - 0.5) * 8.0), smooth(0.02, 0.0, abs(fract(p.y * 0.4) - 0.5) * 2.5));
        s.color = s.color * (1.0 - 0.35 * seam * smooth(0.5, 0.02, size));
    }
    if m == mat::STONE {
        let (e, b) = noise(w, p.x * 0.07, p.y * 0.05, p.z * 0.07);
        s.rough = 0.85;
        s.color = s.color * (0.75 + 0.30 * e + 0.15 * b);
    }
    if m == mat::ROAD {
        // A bridge: lanes along it, counted from the middle of its street.
        let u = p.x + 1600.0 - ((p.x + 1600.0) * (1.0 / BLOCK) + 0.5).floor() * BLOCK;
        let (_, b) = noise(w, p.x * 0.4, p.y * 0.4, p.z * 0.4);
        s.rough = 0.88;
        s.color = mix3(s.color * (0.8 + 0.3 * b), h(0xd8d8d0), lines(u, 15.0, p.z, max(size * 0.6, 0.12)) * smooth(1.2, 0.2, size));
        s.glow = w.live.night * 0.5;
    }
    // How long and how high the wall is, and where on it this is.
    let (long, high) = ((t.e.x * t.e.x + t.e.z * t.e.z).sqrt(), max(abs(t.f.y), abs(t.e.y)));
    if m == mat::SIGN {
        let c = shown(w, f.color, pu * long, pv * high, long, high, size);
        let k = 0.16 + 0.84 * w.live.night;
        s.color = c + v3(0.004, 0.004, 0.005);
        s.glow = 1.3 * k;
        s.rough = 0.5;
    }
    if m == mat::WATER {
        // Small waves that run with the wind.
        let t = w.live.time;
        let (_, a) = noise(w, p.x * 0.013 + t * 0.02, 0.4, p.z * 0.013);
        let (_, b) = noise(w, p.x * 0.09, 0.2 + t * 0.05, p.z * 0.09 + t * 0.06);
        let near = smooth(3.0, 0.3, size);
        s.n = v3((a - 0.5) * 0.05 + (b - 0.5) * 0.10 * near, 1.0, (b - 0.5) * 0.04 + (a - 0.5) * 0.09 * near).norm();
        s.color = v3(0.010, 0.040, 0.046);
        s.rough = 0.03 + 0.05 * (1.0 - near);
    }
    if m == mat::STREET {
        let (x, z) = (p.x + 1600.0, p.z + 12000.0);
        let (a4, _) = noise(w, x * (1.0 / 23.0), 0.5, z * (1.0 / 23.0));
        let (_, b2) = noise(w, x * (1.0 / 310.0), 0.5, z * (1.0 / 310.0));
        let (_, b3) = noise(w, x * (1.0 / 95.0), 0.5, z * (1.0 / 95.0));
        let (c, r, g) = pavement(w, x, z, size, a4, b2, b3);
        (s.color, s.rough) = (c, r);
        // The lamps are warm.
        s.color = mix3(s.color, s.color * v3(1.5, 1.0, 0.55), min(g, 1.0));
        s.glow = g * 2.2;
    }
    // Real houses stand at any angle.
    let turned = w.land.chart.real != 0;
    if m == mat::TOWER {
        let across = if turned { p.x * ln.z - p.z * ln.x } else if abs(ln.x) > abs(ln.z) { p.z } else { p.x };
        let (u, v) = (across * (1.0 / 1.8), p.y * (1.0 / 4.2));
        let (fu, fv) = (fract(u), fract(v));
        let near = smooth(0.9, 0.2, size);
        let r = hash2(u.floor() as i32, v.floor() as i32 * 7 + f.color as i32);
        // Each pane hangs a little askew, so that what they mirror is broken.
        let (e1, e2) = ((r & 255) as i32 as f32 * 0.0039 - 0.5, (r >> 8 & 255) as i32 as f32 * 0.0039 - 0.5);
        s.n = (s.n + v3(e1, e2 * 0.7, e2 - e1 * 0.4) * (0.012 * near)).norm();
        s.metal = 0.62;
        s.rough = mix(0.10, 0.03, near);
        s.color = s.color * 3.4 * (0.86 + 0.28 * ((r >> 16 & 255) as i32 as f32 * 0.0039));
        let frame = max(smooth(0.06, 0.03, min(fu, 1.0 - fu)), smooth(0.20, 0.17, fv)) * near;
        s.color = mix3(s.color, v3(0.05, 0.053, 0.058), frame);
        s.rough = mix(s.rough, 0.45, frame);
        s.metal = mix(s.metal, 0.2, frame);
        // At night some floors work late, each office with its own light.
        let late = hash2(v.floor() as i32, (across * 0.11).floor() as i32 + f.color as i32);
        if w.live.night > 0.0 && late % 9 < 2 {
            let k = (1.0 - frame) * w.live.night * (0.25 + 0.75 * ((late >> 8 & 255) as i32 as f32 * 0.0039));
            let warm = if late >> 16 & 7 < 5 { v3(1.0, 0.70, 0.40) } else if late >> 16 & 7 == 5 { v3(0.45, 0.80, 1.0) } else { v3(1.0, 0.35, 0.65) };
            s.color = mix3(s.color, warm * 0.55, 0.75 * k);
            s.glow = k * 0.9;
            s.metal = s.metal * (1.0 - 0.6 * k);
        }
    }
    if m == mat::HOUSE {
        // Floors and windows, for each house its own. The corner's color picks one of the faces.
        let own = f.color ^ f.color >> 9;
        let across = if turned { p.x * ln.z - p.z * ln.x } else if abs(ln.x) > 0.5 { p.z } else { p.x };
        let (wide, tall) = (2.3 + (own & 3) as i32 as f32 * 0.55, 3.1 + (own >> 2 & 3) as i32 as f32 * 0.25);
        let (fx, fy) = (fract(across / wide), fract(p.y / tall));
        if abs(ln.y) < 0.5 {
            let fade = smooth(1.6, 0.4, size);
            let rim = 0.06 + (own >> 4 & 3) as i32 as f32 * 0.05;
            let glass = smooth(rim, rim + 0.04, fx) * smooth(1.0 - rim, 0.96 - rim, fx) * smooth(0.24, 0.28, fy) * smooth(0.86, 0.82, fy);
            let glass = mix(0.45, glass, fade);
            s.color = mix3(s.color, v3(0.018, 0.026, 0.032), glass * 0.92);
            s.rough = mix(0.8, 0.12, glass);
            let r = hash2((across / wide).floor() as i32, (p.y / tall).floor() as i32 + f.color as i32);
            let floor = hash2((p.y / tall).floor() as i32, f.color as i32) >> 5 & 7;
            if w.live.night > 0.0 && r & 15 < if floor == 0 { 13 } else { 3 } {
                let k = glass * w.live.night * (0.25 + 0.75 * ((r >> 8 & 255) as i32 as f32 * 0.0039));
                let warm = if r >> 16 & 15 < 11 { v3(1.0, 0.60, 0.27) } else if r >> 16 & 15 < 14 { v3(0.60, 0.85, 1.0) } else { neon(r >> 20) };
                s.glow = k * 0.95;
                s.color = mix3(s.color, warm * 0.6, 0.8 * k);
            }
        } else {
            s.rough = 0.9;
            s.color = s.color * 0.55;
        }
    }
    if q.flags & flag::TOWN != 0 && (m == mat::HOUSE || m == mat::TOWER) && abs(ln.y) < 0.5 && long > 7.0 && w.live.night > 0.0 {
        // Tubes of light along the corners and the upper edges of some, and bright shops at the foot.
        let own = hash2(f.color as i32, (high * 8.0) as i32);
        let half = max(0.30, size * 0.55);
        let (du, dv) = (min(pu, 1.0 - pu) * long, (1.0 - pv) * high);
        let tube = max(if own & 7 < 3 { smooth(half * 1.6, half * 0.6, du) } else { 0.0 }, if own >> 3 & 7 < 4 { smooth(half * 1.6, half * 0.6, dv) } else { 0.0 }) * min(1.0, 0.30 / half + 0.10);
        let shop = smooth(20.5, 20.0, p.y) * smooth(15.0, 15.4, p.y);
        let cell = hash2((pu * long * 0.14).floor() as i32, own as i32);
        let c = neon(own >> 6);
        let k = max(tube, 0.0) * w.live.night;
        s.color = mix3(s.color, c, k);
        s.glow = max(s.glow * (1.0 - k), k * 1.6);
        s.metal = s.metal * (1.0 - k);
        if shop > 0.0 && cell & 3 != 0 {
            let k = shop * w.live.night * smooth(0.03, 0.06, min(fract(pu * long * 0.14), 1.0 - fract(pu * long * 0.14)));
            s.color = mix3(s.color, mix3(neon(cell >> 3), v3(1.0, 0.8, 0.55), (cell >> 9 & 3) as i32 as f32 * 0.3), k * 0.9);
            s.glow = max(s.glow, k * 1.1);
        }
    }
    if q.flags & flag::TOWN != 0 {
        // Soot and embers where something hit.
        let at = p + v3(1600.0, 0.0, 12000.0);
        let mut k = 0;
        while k < SCARS as u32 {
            let e = w.live.scars[k as usize];
            if e[3] > 0.0 {
                let d = (at - v3(e[0], e[1], e[2])).len() / e[3];
                if d < 1.3 {
                    let (a, b) = noise(w, at.x * 0.09, at.y * 0.09, at.z * 0.09);
                    let soot = smooth(1.0, 0.45, d + (a - 0.5) * 0.7);
                    s.color = mix3(s.color, v3(0.014, 0.013, 0.012), soot * 0.95);
                    s.rough = mix(s.rough, 0.9, soot);
                    s.metal = s.metal * (1.0 - soot);
                    let hot = smooth(0.55, 0.15, d + (b - 0.5) * 0.6);
                    s.color = mix3(s.color, v3(1.0, 0.32, 0.06), hot * 0.8);
                    s.glow = max(s.glow * (1.0 - soot), hot * 5.0);
                }
            }
            k += 1;
        }
    }
    // Rain makes things dark and smooth. On level ground it stands in puddles.
    let wet = w.live.wet * (1.0 - w.live.snow) * (1.0 - w.live.indoors);
    if wet > 0.0 && m != mat::LAMP && m != mat::SIGN && m != mat::SCREEN && m != mat::LABEL && m != mat::WATER && m != mat::PIPE {
        let flat = smooth(0.80, 0.97, ln.y);
        if m == mat::STREET || m == mat::ROAD {
            let (e, b) = noise(w, p.x * (1.0 / 41.0), 0.5, p.z * (1.0 / 41.0));
            let pool = smooth(0.38, 0.53, e * 0.65 + b * 0.35) * flat;
            s.color = s.color * mix(0.58, 0.34, pool);
            // More of a mirror than water is, or the signs would hardly show in it.
            let shine = pool * w.live.night;
            s.color = mix3(s.color, v3(0.40, 0.41, 0.44), shine * 0.55);
            s.metal = max(s.metal, 0.62 * shine);
            s.rough = mix(0.46, 0.045, smooth(0.25, 0.6, pool));
            s.n = mix3(s.n, UP, pool * 0.9).norm();
        } else {
            let k = wet * if painted { 0.45 } else { 0.35 + 0.65 * flat };
            s.color = s.color * (1.0 - 0.30 * k * (1.0 - s.metal));
            // Only what is painted or metal shows a picture then; following rays from every wall would cost too much.
            s.rough = mix(s.rough, min(s.rough, if painted { 0.24 } else { 0.46 }), k);
        }
    }
    if q.flags & flag::BURNT != 0 {
        let (e, b) = noise(w, p.x * 0.3, p.y * 0.3, p.z * 0.3);
        let (e2, b2) = noise(w, p.x * 0.031, p.y * 0.031 + 0.4, p.z * 0.031);
        let k = smooth(0.38, 0.62, e * 0.45 + e2 * 0.55);
        s.color = mix3(v3(0.014, 0.013, 0.012), s.color * 0.55, k);
        s.rough = 0.85;
        s.metal = 0.0;
        // Embers in some places only, and the rest is soot.
        let hot = smooth(0.72, 0.92, b * 0.50 + b2 * 0.62) * sat(q.glow * 1.5);
        if hot > 0.0 {
            s.color = mix3(s.color, v3(1.0, 0.27 + 0.20 * hot, 0.05), hot);
            s.glow = hot * hot * 2.2;
        }
    }
    s
}

/// The skin of something huge: plate beside plate, each of a slightly different color, with seams, rivets and hatches, and
/// the dirt of years drawn out along it. All of it has the size that it would have, so that one sees how large the rest
/// is. Gives which way the surface leans, in the frame of the thing.
#[inline(always)]
fn plates(w: &World, s: &mut Spot, p: V3, ln: V3, size: f32, air: bool) -> V3 {
    let (ax, ay, az) = (abs(ln.x), abs(ln.y), abs(ln.z));
    let top = ay > max(ax, az) * 1.1;
    let side = !top && ax > az;
    // Along the plates and across them.
    let (a, b) = if top { (p.z, p.x) } else if side { (p.z, p.y) } else { (p.x, p.y) };
    let (la, lb) = if air { (5.6, 2.1) } else { (7.2, 2.6) };
    let row = (b / lb).floor();
    let r = hash2(row as i32, if top { 5 } else if side { 11 } else { 23 });
    let a1 = a / la + unit(r);
    let col = a1.floor();
    let h = hash2(col as i32, row as i32 ^ 77);
    let (u, v) = ((a1 - col - 0.5) * la, (b / lb - row - 0.5) * lb);
    let one = unit(h);
    // From far away all of this is one color.
    let show = smooth(1.8, 0.5, size);
    let mut k = 1.0 + (one - 0.5) * if air { 0.15 } else { 0.30 } * show;
    if h & 31 == 7 {
        k *= 1.0 + 0.32 * show;
    }
    let (du, dv) = (la * 0.5 - abs(u), lb * 0.5 - abs(v));
    let e = max(size * 0.75, 0.035);
    let thin = min(0.045 / e, 1.0);
    let seam = (1.0 - smooth(0.4, 1.5, min(du, dv) / e)) * thin;
    k *= 1.0 - 0.62 * seam;
    // The rim of a plate is bent, and catches the light.
    let bent = smooth(0.16, 0.04, size) * 0.20;
    let lean = v3(if du < 0.14 { (if u > 0.0 { 1.0 } else { -1.0 }) * bent } else { 0.0 }, if dv < 0.14 { (if v > 0.0 { 1.0 } else { -1.0 }) * bent } else { 0.0 }, 0.0);
    if size < 0.11 {
        let (x, y) = if dv < du { (fract(u * 3.0) - 0.5, (dv - 0.15) * 3.0) } else { (fract(v * 3.0) - 0.5, (du - 0.15) * 3.0) };
        let q = (x * x + y * y).sqrt();
        k *= 1.0 + (0.30 * smooth(0.20, 0.10, q) - 0.34 * smooth(0.13, 0.0, abs(q - 0.22))) * smooth(0.11, 0.05, size);
    }
    // Some plates have a hatch, some a grating.
    let kind = h >> 5 & 15;
    if kind < 3 {
        let (hu, hv) = (la * (0.16 + 0.12 * one), lb * 0.30);
        let d = max(abs(u) - hu, abs(v) - hv);
        let rim = (1.0 - smooth(0.4, 1.4, abs(d) / max(e, 0.05))) * min(0.07 / e, 1.0);
        k *= 1.0 - 0.60 * rim;
        if d < 0.0 {
            if kind == 0 {
                k *= mix(0.62, 0.30 + 0.70 * smooth(0.25, 0.75, abs(fract(v * 5.0) - 0.5) * 2.0), smooth(0.14, 0.06, size));
            } else {
                k *= 1.0 + 0.16 * show;
            }
        }
    }
    let (m, n) = noise(w, p.x * 0.013, p.y * 0.021 + 0.3, p.z * 0.013);
    let mut c = s.color * (k * (0.80 + 0.28 * m + 0.12 * n));
    s.rough = 0.40 + 0.22 * n + 0.10 * (one - 0.5);
    if air {
        // Soot and oil, drawn back by the wind.
        let (g, q) = noise(w, p.x * 0.310, p.y * 0.310 + 0.7, p.z * 0.012);
        let dirt = smooth(0.48, 0.82, g * 0.55 + q * 0.45);
        c = c * (1.0 - 0.30 * dirt);
        s.metal = 0.35;
        s.rough = mix(s.rough * 0.85, 0.62, dirt);
    } else {
        // Rust that runs down, and salt on what lies flat.
        let (g, q) = noise(w, a * 0.060, if top { b * 0.060 } else { b * 0.0065 }, 0.31);
        let rust = smooth(0.50, 0.80, g * 0.60 + q * 0.42) * if top { 0.35 } else { 0.75 };
        c = mix3(c, v3(0.105, 0.042, 0.018), rust * (0.55 + 0.45 * seam));
        s.rough = mix(s.rough, 0.88, rust);
        if side && row as i32 & 3 == 1 && h >> 9 & 3 != 0 && size < 0.6 {
            // A porthole, with somebody behind it now and then.
            let q = (u * u + v * v).sqrt();
            let glass = smooth(0.36 + e, 0.36 - e * 0.2, q);
            c = c * (1.0 - 0.45 * smooth(e + 0.09, 0.0, abs(q - 0.44)));
            let on = h >> 12 & 1 == 0;
            c = mix3(c, if on { v3(1.0, 0.62, 0.26) } else { v3(0.010, 0.013, 0.016) }, glass);
            s.rough = mix(s.rough, 0.10, glass);
            s.glow = if on { glass * (0.5 + 3.0 * w.live.night) } else { 0.0 };
        }
    }
    s.color = c;
    if top { v3(lean.y, 0.0, lean.x) } else if side { v3(0.0, lean.y, lean.x) } else { v3(lean.x, lean.y, 0.0) }
}
/// Where a place lies in the frame of an airfield: along the runway and across it, in metres.
#[inline(always)]
fn within(q: &Place, x: f32, z: f32) -> (f32, f32) {
    let (s, c) = (gpu_sin(q.turn), gpu_cos(q.turn));
    let (dx, dz) = (x - q.x * 1000.0, z - q.z * 1000.0);
    (dx * s - dz * c, dx * c + dz * s)
}
#[inline(always)]
fn e_of(size: f32) -> f32 {
    max(size * 0.6, 0.15)
}
/// One where `|x|` is below `a`, with an edge as soft as a point of the picture.
#[inline(always)]
fn band(x: f32, a: f32, soft: f32) -> f32 {
    smooth(a + soft, a - soft, abs(x))
}

/// White lines of a road that is `half` wide to each side: `u` across it and `v` along it.
#[inline(always)]
fn lines(u: f32, half: f32, v: f32, e: f32) -> f32 {
    let gap = smooth(0.62, 0.58, fract(v * (1.0 / 9.0)));
    let a = abs(u);
    let edge = band(a - half + 0.5, 0.10, e);
    if half < 8.0 {
        return max(band(a, 0.10, e) * gap, 0.0);
    }
    let k = a * (1.0 / 3.5);
    max(edge, band((k - (k + 0.5).floor()) * 3.5, 0.09, e) * gap * smooth(half - 1.5, half - 2.0, a))
}
/// Across a street at `x`: how far from the middle of the nearest one, and how wide its road is to each side.
#[inline(always)]
fn street(x: f32) -> (f32, f32) {
    let i = (x * (1.0 / BLOCK) + 0.5).floor();
    let k = i as i32 as u32;
    (x - i * BLOCK, if k & 7 == 0 { 24.0 } else if k & 3 == 0 { 15.0 } else { 5.5 })
}

/// The ground of the city: its color, how dull it is, and the light of its lamps.
#[inline(always)]
fn pavement(w: &World, x: f32, z: f32, size: f32, a4: f32, b2: f32, b3: f32) -> (V3, f32, f32) {
    let ((u, hu), (v, hv)) = (street(x), street(z));
    let e = max(size * 0.6, 0.12);
    let (ru, rv) = (band(u, hu, e), band(v, hv, e));
    let road = max(ru, rv);
    let walk = max(band(u, hu + 4.5, e), band(v, hv + 4.5, e));
    let lots = mix3(mix3(h(0x6a6864), h(0x55604a), smooth(0.40, 0.55, b3)), h(0x46484a), smooth(0.5, 0.55, b2));
    let fine = smooth(1.2, 0.2, size);
    let mut t = mix3(lots, h(0x7d7b76), walk);
    t = mix3(t, h(0x2c2e31), road);
    // Paint, but not where two roads meet; there people cross.
    let paint = max(lines(u, hu, z, e) * ru * (1.0 - band(v, hv + 7.0, e)), lines(v, hv, x, e) * rv * (1.0 - band(u, hu + 7.0, e)));
    let bars = max(ru * band(abs(v) - hv - 4.0, 1.7, e) * smooth(0.30, 0.20, abs(fract(x) - 0.5)), rv * band(abs(u) - hu - 4.0, 1.7, e) * smooth(0.30, 0.20, abs(fract(z) - 0.5)));
    t = mix3(t, h(0xd8d8d0), max(paint, bars * smooth(0.5, 0.2, size)) * fine * 0.8);
    // Grass along the middle of the boulevards.
    let green = max(band(u, 2.4, e) * smooth(20.0, 21.0, hu) * (1.0 - band(v, hv + 7.0, e)), band(v, 2.4, e) * smooth(20.0, 21.0, hv) * (1.0 - band(u, hu + 7.0, e)));
    t = mix3(t, h(0x3d5528), green);
    // Street lamps every 32 metres.
    let lamp = max(ru * smooth(17.0, 1.0, abs(fract(z * (1.0 / 32.0)) - 0.5) * 32.0), rv * smooth(17.0, 1.0, abs(fract(x * (1.0 / 32.0)) - 0.5) * 32.0));
    // At night it has rained: the roads shine, most of all where water stands.
    let pool = smooth(0.42, 0.62, b2 * 0.6 + b3 * 0.4 + (a4 - 0.5) * 0.25);
    let wet = w.live.night * max(road, walk * 0.7) * (1.0 - green);
    (t * (0.75 + 0.35 * a4) * (1.0 - 0.45 * wet), mix(0.86, mix(0.34, 0.05, pool), wet), max(lamp, walk * 0.25) * w.live.night * 0.55)
}
/// The colors of neon.
#[inline(always)]
fn neon(k: u32) -> V3 {
    let k = k % 7;
    if k == 0 { v3(0.04, 0.72, 1.0) } else if k == 1 { v3(1.0, 0.05, 0.42) } else if k == 2 { v3(0.40, 0.10, 1.0) } else if k == 3 { v3(1.0, 0.40, 0.04) } else if k == 4 { v3(0.06, 1.0, 0.55) } else if k == 5 { v3(1.0, 0.07, 0.05) } else { v3(0.50, 0.80, 1.0) }
}
/// Something like a letter: strokes in a field of five by five. `x` and `y` run from 0 to 1.
#[inline(always)]
fn letter(q: u32, x: f32, y: f32) -> f32 {
    let (a, b) = ((clamp(x, 0.0, 0.999) * 5.0) as i32 as u32, (clamp(y, 0.0, 0.999) * 5.0) as i32 as u32);
    let row = b & 1 == 0 && (q >> (b * 2 + a / 3)) & 1 == 1;
    let col = a & 1 == 0 && (q >> (12 + a * 2 + b / 3)) & 1 == 1;
    if (row || col) && x > 0.0 && x < 1.0 && y > 0.0 && y < 1.0 { 1.0 } else { 0.0 }
}
/// A sign or a screen, `u` along and `v` up in metres of `long` and `high`: its light.
#[inline(always)]
fn shown(w: &World, id: u32, u: f32, v: f32, long: f32, high: f32, size: f32) -> V3 {
    let time = w.live.time;
    let own = hash2(id as i32, 77);
    let (a, b) = (neon(own), neon(own >> 5));
    if min(long, high) < 2.7 {
        return a;
    }
    let edge = min(min(u, long - u), min(v, high - v));
    let rim = smooth(0.42 + size, 0.22, edge);
    if high > long * 1.9 {
        // Letters below each other.
        let cell = long;
        let k = ((high - v) / cell).floor();
        let (x, y) = ((u / long - 0.5) * 1.35 + 0.5, (1.0 - fract((high - v) / cell) - 0.5) * 1.35 + 0.5);
        let ink = mix(letter(hash2(k as i32, own as i32), x, y), 0.42, smooth(0.25, 1.2, size));
        // One in many flickers.
        let dim = if own >> 12 & 7 == 0 && hash2((time * 11.0) as i32, own as i32) & 3 == 0 { 0.25 } else { 1.0 };
        return (a * (ink * 1.1) + b * rim + a * 0.05) * dim;
    }
    // A screen: waves of two colors, with words that change every few seconds.
    let turn = (time * 0.23 + (own >> 8 & 15) as i32 as f32 * 0.37).floor();
    let q = hash2(turn as i32, own as i32);
    let (a, b) = (neon(q), neon(q >> 4));
    let wave = 0.5 + 0.5 * gpu_sin(u * 0.16 + v * (0.10 + (q >> 9 & 3) as i32 as f32 * 0.12) + time * 1.7 + gpu_sin(v * 0.21 - time * 0.9) * 1.4);
    let mut c = mix3(a, b, wave) * (0.20 + 0.45 * wave);
    let cell = high * (0.26 + (q >> 12 & 3) as i32 as f32 * 0.07);
    let at = (v - high * (0.22 + 0.3 * ((q >> 16 & 255) as i32 as f32 * 0.0039))) / cell;
    if at > 0.0 && at < 1.0 {
        let k = (u / cell).floor();
        let ink = mix(letter(hash2(k as i32 + turn as i32 * 9, own as i32), (fract(u / cell) - 0.5) * 1.3 + 0.5, at), 0.42, smooth(0.25, 1.2, size));
        c = mix3(c, v3(1.0, 1.0, 1.0), ink * 0.9);
    }
    // Rows of lamps, where the eye is near.
    let near = smooth(0.12, 0.03, size);
    c * (1.0 - 0.35 * near * smooth(0.2, 0.5, abs(fract(v * 4.0) - 0.5))) + b * (rim * 0.8)
}

/// An airfield's concrete and paint: how much of it there is, its color.
#[inline(always)]
fn airfield(q: &Place, x: f32, z: f32, size: f32) -> (f32, V3) {
    let (a, b) = within(q, x, z);
    let half = q.long * 850.0;
    let e = max(size * 0.7, 0.08);
    let run = band(a, half, e) * band(b, 30.0, e);
    let taxi = max(band(a, half, e) * band(b - 210.0, 12.0, e), 0.0);
    let mut links = 0.0;
    let mut k = 0;
    while k < 5 {
        links = max(links, band(a - half * (k as f32 * 0.5 - 1.0) * 0.985, 13.0, e) * band(b - 110.0, 100.0, e));
        k += 1;
    }
    let apron = band(a + half * 0.15, half * 0.55, e) * band(b - 330.0, 110.0, e);
    let on = max(max(run, taxi), max(links, apron));
    if on <= 0.0 {
        return (0.0, ZERO);
    }
    let mut c = mix3(h(0x56585a), h(0x9a9890), max(apron, links * 0.6));
    // Slabs of the apron, and tyre marks where aircraft touch down.
    let slab = max(band(fract(a * 0.1333) - 0.5, 0.012 + e * 0.13, e * 0.13), band(fract(b * 0.1333) - 0.5, 0.012 + e * 0.13, e * 0.13)) * apron * smooth(2.0, 0.3, size);
    c = c * (1.0 - 0.35 * slab);
    let touch = smooth(260.0, 0.0, abs(abs(a) - half + 420.0)) * band(b, 9.0, 5.0) * run;
    c = c * (1.0 - 0.55 * touch);
    let middle = band(b, 0.45, e) * band(fract(a * 0.0166) - 0.5, 0.30, e * 0.0166) * band(a, half - 90.0, e);
    let sides = band(abs(b) - 28.0, 0.45, e) * band(a, half - 6.0, e);
    let bars = band(abs(a) - half + 28.0, 15.0, e) * band(fract(b * 0.2778) - 0.5, 0.25, e * 0.2778) * band(b, 25.0, e);
    let aim = band(abs(a) - half + 330.0, 25.0, e) * band(abs(b) - 11.0, 3.6, e);
    c = mix3(c, h(0xe8e8e2), max(max(middle, sides), max(bars, aim)) * run * 0.9);
    let yellow = max(band(b - 210.0, 0.2, e) * taxi, band(b - 262.0, 0.2, e) * apron);
    (on, mix3(c, h(0xd8a020), yellow * 0.8))
}

/// The runway of a real airport: how much of it there is, its color, and its lamps.
#[inline(always)]
fn strip(q: &Place, x: f32, z: f32, size: f32) -> (f32, V3, f32) {
    let (a, b) = within(q, x, z);
    let half = q.long * 1000.0;
    let e = max(size * 0.7, 0.08);
    let on = band(a, half, e) * band(b, 26.0, e);
    if on <= 0.0 {
        return (0.0, ZERO, 0.0);
    }
    let touch = smooth(260.0, 0.0, abs(abs(a) - half + 420.0)) * band(b, 9.0, 5.0);
    let c = h(0x56585a) * (1.0 - 0.5 * touch);
    let middle = band(b, 0.45, e) * band(fract(a * 0.0166) - 0.5, 0.30, e * 0.0166) * band(a, half - 90.0, e);
    let sides = band(abs(b) - 22.5, 0.45, e) * band(a, half - 6.0, e);
    let bars = band(abs(a) - half + 28.0, 15.0, e) * band(fract(b * 0.2778) - 0.5, 0.25, e * 0.2778) * band(b, 20.0, e);
    let aim = band(abs(a) - half + 330.0, 25.0, e) * band(abs(b) - 9.0, 3.0, e);
    // A lamp every sixty metres along both sides.
    let r = max(0.5, size * 0.7);
    let lamp = band(abs(b) - 24.5, r, e) * band((fract(a * (1.0 / 60.0)) - 0.5) * 60.0, r, e) * min(1.0, 1.6 / r);
    (on, mix3(c, h(0xe8e8e2), max(max(middle, sides), max(bars, aim)) * 0.9), lamp)
}

/// The ground at a place in the world, seen from `far` away; `size` is how large a point of the picture is there.
#[inline(always)]
pub fn ground(w: &World, p: V3, far: f32, size: f32, crown: &Crown) -> Spot {
    let land = &w.land;
    let (x, z) = (p.x, p.z);
    let wide = max(20.0, size * 1.5);
    let mut n = upward(land, x, z, wide);
    let y = p.y;
    let wet = wetness(land, x, z);
    let (a1, b1) = noise(w, x * (1.0 / 2600.0), 0.17, z * (1.0 / 2600.0));
    let (a2, b2) = noise(w, x * (1.0 / 520.0), y * (1.0 / 700.0), z * (1.0 / 520.0));
    let (a3, b3) = noise(w, x * (1.0 / 96.0), y * (1.0 / 80.0), z * (1.0 / 96.0));
    let near = smooth(5000.0, 400.0, far);
    // What is smaller than a point of the picture counts with its mean.
    let (mut a4, mut b4) = (0.5, 0.5);
    if size < 14.0 {
        let (e, f) = noise(w, x * (1.0 / 17.0), y * (1.0 / 15.0), z * (1.0 / 17.0));
        let k = smooth(14.0, 7.0, size);
        (a4, b4) = (mix(0.5, e, k), mix(0.5, f, k));
    }
    let close = smooth(900.0, 60.0, far);
    let steep = 1.0 - n.y;
    // Bumps from the slopes of the noise.
    if near > 0.0 && size < 9.0 {
        let (a5, b5) = noise(w, (x + 3.0) * (1.0 / 96.0), y * (1.0 / 80.0), z * (1.0 / 96.0));
        let (a6, b6) = noise(w, x * (1.0 / 96.0), y * (1.0 / 80.0), (z + 3.0) * (1.0 / 96.0));
        let k = (0.8 + 3.2 * smooth(0.10, 0.45, steep)) * near * smooth(9.0, 2.0, size);
        n = (n + v3(a3 - a5 + (b3 - b5) * 0.6, 0.0, a3 - a6 + (b3 - b6) * 0.6) * k).norm();
    }
    // How deep the place lies among its neighbors.
    let r = 170.0;
    let mean = (height(land, x + r, z) + height(land, x - r, z) + height(land, x, z + r) + height(land, x, z - r)) * 0.25;
    let open = clamp(1.0 - (mean - y) * (1.0 / 150.0), 0.35, 1.0) * (0.62 + 0.38 * n.y);

    // Meadows, dry and lush.
    let mut c = mix3(h(0x6f7a42), h(0x8f8a54), smooth(0.35, 0.75, a1 * 0.6 + b2 * 0.4));
    c = mix3(c, h(0x55682f), smooth(0.4, 0.7, b1) * 0.7);
    let (cold, dry) = (land.chart.cold, land.chart.dry);
    let real = land.chart.real != 0;
    // How far up it is for trees and bare rock, which on the earth depends on where one is.
    let up = if real { y + cold + 250.0 } else { y };
    let built = if real { smooth(0.08, 0.36, wet) * smooth(0.80, 0.66, wet) } else { 0.0 };
    c = mix3(c, mix3(h(0xa87f52), h(0xcbab78), smooth(0.3, 0.7, a1 * 0.5 + b2 * 0.5)), dry);
    c = c * (0.72 + 0.35 * a3 + 0.30 * (b4 - 0.3) * near);
    let mut rough = 0.92;
    let mut glow = 0.0;
    // Tufts, clods and pebbles, where the eye is near enough.
    let (mut tuft, mut speck) = (0.5, 0.5);
    let small = smooth(0.55, 0.16, size);
    if small > 0.0 {
        let k = 1.0 / 5.2;
        let (e0, f0) = noise(w, x * k, y * k, z * k);
        let (e1, _) = noise(w, (x + 0.10) * k, y * k, z * k);
        let (e2, _) = noise(w, x * k, y * k, (z + 0.10) * k);
        let (g0, _) = noise(w, x * 0.93, y * 0.93, z * 0.93);
        (tuft, speck) = (mix(0.5, e0 * 0.7 + f0 * 0.3, small), mix(0.5, g0, small));
        n = (n + v3(e0 - e1, 0.0, e0 - e2) * (2.6 * small)).norm();
    }

    // Fields on level ground: strips with hedges between, turned a little from district to district.
    let level = smooth(0.030, 0.010, steep) * smooth(190.0, 130.0, y) * smooth(3.0, 9.0, y);
    let (dx, dz) = ((x * (1.0 / 1900.0)).floor(), (z * (1.0 / 1700.0)).floor());
    if level > 0.0 && size < 160.0 {
        let q = hash2(dx as i32, dz as i32);
        let t = (q & 255) as i32 as f32 * 0.0061;
        let (s, k) = (gpu_sin(t), gpu_cos(t));
        let (u, v) = ((x * k + z * s) * (1.0 / 235.0), (z * k - x * s) * (1.0 / 128.0));
        let u = u + (hash2(v.floor() as i32, q as i32) & 255) as i32 as f32 * 0.0039;
        let g = hash2(u.floor() as i32 + (q >> 16) as i32, v.floor() as i32);
        let (fu, fv) = (fract(u), fract(v));
        let kind = g % 7;
        let mut f = if kind == 0 { h(0xb8a25c) } else if kind == 1 { h(0x7d9440) } else if kind == 2 { h(0x5e7b34) } else if kind == 3 { h(0x7a6242) } else if kind == 4 { h(0x93a04a) } else if kind == 5 { h(0xc4b268) } else { h(0x4f6a30) };
        f = f * (0.80 + 0.25 * a3 + 0.15 * b4);
        // Rows of the plough.
        f = f * (1.0 - 0.22 * near * smooth(1.6, 0.3, size) * smooth(0.3, 0.7, abs(fract(fv * 42.0) - 0.5) * 2.0));
        let e = max(size * 0.5, 0.4);
        let hedge = max(smooth(3.4 + e, 3.4 - e, min(fu, 1.0 - fu) * 235.0), smooth(3.0 + e, 3.0 - e, min(fv, 1.0 - fv) * 128.0)) * smooth(26.0, 5.0, size);
        f = mix3(f, h(0x2c3d1e), hedge * smooth(0.25, 0.45, b3));
        let farm = level * if real { smooth(600.0, 100.0, cold) } else { 1.0 } * smooth(0.36, 0.46, b1 + (a2 - 0.5) * 0.3 - 0.22 * dry);
        c = mix3(c, f, farm);
        // Lanes between districts.
        let lane = max(smooth(4.0 + e, 4.0 - e, abs(x - (dx + 0.5) * 1900.0 + (a1 - 0.5) * 220.0)), smooth(4.0 + e, 4.0 - e, abs(z - (dz + 0.5) * 1700.0 + (b1 - 0.5) * 180.0))) * smooth(30.0, 6.0, size);
        c = mix3(c, h(0x86827a), lane * level);
    }

    // Woods: crowns that catch the light one by one.
    let grown = smooth(0.505, 0.565, woods(x, z) - level * 0.13 + smooth(0.02, 0.12, steep) * 0.10);
    let wood = grown * smooth(1250.0, 950.0, up + (a2 - 0.5) * 350.0) * (1.0 - built) * smooth(0.52, 0.36, steep) * smooth(6.0, 16.0, y) * (1.0 - 0.94 * dry);
    if wood > 0.0 && size >= 9.0 {
        // From far away a wood is a dark blanket.
        let leaf = mix3(h(0x485e27), h(0x24381f), smooth(350.0, 750.0, up + (a2 - 0.5) * 400.0));
        c = mix3(c, leaf * (0.62 * (0.80 + 0.4 * a3)), wood);
        rough = mix(rough, 0.98, wood);
    } else if wood > 0.0 && crown.part < 0.5 {
        let k = 1.0 / 7.5;
        let (u, v) = (x * k, z * k);
        let (iu, iv) = (u.floor(), v.floor());
        let (mut best, mut to, mut pick) = (9.0, (0.0, 0.0), 0u32);
        let mut i = 0;
        while i < 9 {
            let (gx, gz) = (iu + (i % 3) as f32 - 1.0, iv + (i / 3) as f32 - 1.0);
            let q = hash2(gx as i32, gz as i32);
            let (ex, ez) = (gx + (q & 255) as i32 as f32 * 0.0039 - u, gz + (q >> 8 & 255) as i32 as f32 * 0.0039 - v);
            let l = ex * ex + ez * ez;
            if l < best {
                (best, to, pick) = (l, (ex, ez), q);
            }
            i += 1;
        }
        // Close by, real trees stand there, and the ground between them is moss and old leaves.
        let show = smooth(9.0, 2.5, size) * smooth(0.10, 0.42, size);
        let floor = mix3(h(0x3c4424), h(0x5a5434), b4) * (0.55 + 0.5 * a4);
        let dome = sat(1.0 - best * 1.5);
        let firs = smooth(350.0, 750.0, up + (a2 - 0.5) * 400.0);
        let leaf = mix3(mix3(h(0x3a5122), h(0x566b2c), (pick >> 16 & 255) as i32 as f32 * 0.0039), h(0x24381f), firs);
        let leaf = leaf * mix(0.62, 0.35 + 0.85 * dome, show) * (0.80 + 0.4 * a3);
        let leaf = mix3(floor, leaf, smooth(0.10, 0.42, size));
        c = mix3(c, leaf, wood);
        n = (n + v3(-to.0, 0.0, -to.1) * (0.85 * wood * show * (1.0 - crown.part))).norm();
        rough = mix(rough, 0.98, wood);
    }
    if crown.part > 0.0 {
        // Crowns that stand up, light on top and dark between them, or the floor below.
        let tone = (crown.pick >> 16 & 255) as i32 as f32 * 0.0039;
        let firs = smooth(350.0, 750.0, up);
        let leaf = mix3(mix3(h(0x2f4a1f), h(0x587230), tone * 0.8 + a3 * 0.2), mix3(h(0x1f3320), h(0x3a4f2c), tone), firs);
        let leaf = leaf * (0.30 + 0.95 * crown.lift) * (0.70 + 0.6 * b4);
        let leaf = if crown.lift >= 0.0 { leaf } else { mix3(h(0x2c3318), h(0x413a24), b4) * 0.42 };
        c = mix3(c, leaf, min(crown.part * 2.0, 1.0));
        if crown.lift >= 0.0 {
            n = crown.n;
            if size < 1.2 {
                // Branches and bunches of leaves on it.
                let k = 1.0 / 9.0;
                let (e, f) = noise(w, x * k, y * k, z * k);
                let (e1, _) = noise(w, (x + 0.3) * k, y * k, z * k);
                let (e2, _) = noise(w, x * k, (y + 0.3) * k, z * k);
                let on = smooth(1.2, 0.4, size);
                n = (n + v3(e - e1, e - e2, e1 - e2) * (5.0 * on)).norm();
                c = c * mix(1.0, 0.45 + 0.85 * e + 0.25 * f, on);
            }
        }
        rough = 0.97;
    }

    c = c * ((0.42 + 1.16 * tuft) * (0.70 + 0.60 * speck));
    // Rock where it is steep or high, in layers.
    let stone = max(smooth(0.17, 0.33, steep + (a2 - 0.5) * 0.12), smooth(1050.0, 1500.0, up + (a1 - 0.5) * 500.0) * 0.85);
    let stone = stone * (1.0 - crown.part);
    let seam = noise(w, x * (1.0 / 900.0), y * (1.0 / 95.0), z * (1.0 / 900.0)).0;
    let rock = mix3(h(0x6d665d), h(0x9a9084), seam) * (0.55 + 0.45 * a3 + 0.40 * (b4 - 0.35) * near);
    let rock = mix3(rock, h(0x4d4a47), smooth(0.45, 0.75, b2) * 0.6);
    let rock = rock * mix3(ONE, v3(1.45, 0.92, 0.62), dry) * ((0.55 + 0.90 * tuft) * (0.80 + 0.40 * speck));
    c = mix3(c, rock, stone);
    // Gravel and water where streams run.
    let bed = smooth(0.66, 0.80, wet + (b3 - 0.5) * 0.10) * smooth(0.20, 0.08, steep) * if real { 0.0 } else { 1.0 };
    c = mix3(c, h(0x8d877c) * (0.6 + 0.6 * a4), bed * 0.75);
    let water = smooth(0.86, 0.90, wet - 0.05 * dry) * smooth(0.10, 0.04, steep);
    c = mix3(c, h(0x223238), water);
    rough = mix(rough, 0.12, water);
    if water > 0.5 {
        n = v3(n.x * 0.1, 1.0, n.z * 0.1).norm();
    }
    // Snow lies where it is high and not too steep.
    let white = smooth(1180.0, 1620.0, y + cold + (a1 - 0.5) * 520.0 + (a3 - 0.5) * 160.0 - n.z * 240.0) * smooth(0.46, 0.30, steep + (a3 - 0.5) * 0.14);
    // Trees stand out of it.
    let white = white * (1.0 - 0.40 * wood * smooth(0.0, 600.0, cold));
    c = mix3(c, v3(0.80, 0.83, 0.88) * (0.90 + 0.14 * a3), white);
    rough = mix(rough, 0.62, white);
    // Beaches.
    let sand = (1.0 - built) * smooth(7.5, 2.5, y + if real { 3.0 } else { 0.0 } + (a2 - 0.5) * 5.0) * smooth(0.16, 0.06, steep) * smooth(1500.0, 1000.0, cold);
    c = mix3(c, h(0xc9b88e) * (0.8 + 0.3 * a4), sand);
    c = mix3(c, h(0x6b6350), smooth(1.6, 0.2, y) * 0.7);
    rough = mix(rough, 0.35, smooth(1.4, 0.2, y));

    // Roads through the country.
    if y > 2.0 && y < 460.0 && size < 9.0 {
        // They bend a little, as the ground wants it.
        let (kx, kz) = ((x + (a1 - 0.5) * 420.0) * 0.001, (z + (b1 - 0.5) * 420.0) * 0.001);
        let mut near = 1e9;
        let mut k = 0;
        while k < w.land.chart.nroads {
            let q = &w.land.chart.roads[k as usize];
            let (dx, dz) = (q[2] - q[0], q[3] - q[1]);
            let t = clamp(((kx - q[0]) * dx + (kz - q[1]) * dz) / (dx * dx + dz * dz), 0.0, 1.0);
            let (ex, ez) = (kx - q[0] - dx * t, kz - q[1] - dz * t);
            near = min(near, ex * ex + ez * ez);
            k += 1;
        }
        let d = near.sqrt() * 1000.0;
        let e = max(size * 0.6, 0.25);
        let dry = smooth(0.30, 0.18, steep);
        c = mix3(c, h(0x8a8064) * (0.8 + 0.3 * a4), band(d, 8.5, e + 1.5) * 0.7 * dry);
        c = mix3(c, h(0x4a4b4c) * (0.85 + 0.25 * a4), band(d, 5.0, e) * dry);
        c = mix3(c, h(0xd0cfc4), band(d, 0.14, e) * smooth(0.7, 0.15, size) * dry * 0.8);
    }
    // Gravel and concrete under what has been built.
    let mut k = if real { 8 } else { 5 };
    while k < 8 {
        let q = &w.land.chart.places[k as usize];
        let (a, b) = within(q, x, z);
        let on = smooth(40.0, -30.0, max(abs(a) - q.long * 900.0, abs(b) - q.wide * 900.0) + (a3 - 0.5) * 90.0);
        let grid = max(band(fract(a * (1.0 / 130.0)) - 0.5, 0.030, e_of(size) * 0.008), band(fract(b * (1.0 / 130.0)) - 0.5, 0.030, e_of(size) * 0.008));
        let gravel = mix3(h(0x8f8a7c), h(0x6f7058), b3) * (0.75 + 0.35 * a4);
        c = mix3(c, mix3(gravel, h(0x5a5b5c), grid), on * if k == 7 { 0.45 } else { 0.85 });
        k += 1;
    }

    if built > 0.0 {
        // Roofs, yards and streets of a real town, turned a little from district to district, with lamps at night.
        let q = hash2((x * (1.0 / 900.0) + a1).floor() as i32, (z * (1.0 / 900.0) + b1).floor() as i32);
        let t = (q & 255) as i32 as f32 * 0.0061;
        let (s, k) = (gpu_sin(t), gpu_cos(t));
        let (u, v) = ((x * k + z * s) * (1.0 / 62.0), (z * k - x * s) * (1.0 / 44.0));
        let e = max(size * 0.5, 0.3);
        let (fu, fv) = (fract(u), fract(v));
        let way = max(smooth(5.0 + e, 5.0 - e, min(fu, 1.0 - fu) * 62.0), smooth(3.5 + e, 3.5 - e, min(fv, 1.0 - fv) * 44.0));
        let way = mix(0.28, way, smooth(40.0, 14.0, size));
        let r = hash2(u.floor() as i32 + (q >> 12) as i32, v.floor() as i32);
        let tone = mix(0.5, (r >> 8 & 255) as i32 as f32 * 0.0039, smooth(60.0, 20.0, size));
        let yard = mix3(mix3(h(0x7d7a74), h(0xa39c90), tone), mix3(h(0x8a6a58), h(0x55663a), b3), 0.30 * b2 + 0.12 * (r & 3) as i32 as f32 * smooth(60.0, 20.0, size));
        let t = mix3(yard * (0.70 + 0.35 * a4), h(0x4b4c4e), way * 0.85);
        c = mix3(c, t, built);
        rough = mix(rough, 0.88, built);
        n = mix3(n, UP, built * 0.5).norm();
        let lamp = if r >> 20 & 3 == 0 { 0.5 } else { 0.16 };
        glow = built * w.live.night * way * lamp;
    }
    // Where people live and fly.
    let q = &PLACES[CITY];
    let (cx, cz) = (abs(x - q.x * 1000.0) - q.wide * 1000.0, abs(z - q.z * 1000.0) - q.long * 1000.0);
    let town = if real { 0.0 } else { 1.0 } * smooth(60.0, -340.0, max(cx, cz) + (a2 - 0.5) * 900.0) * smooth(5.0, 9.0, y);
    if town > 0.0 {
        let (t, _, lamp) = pavement(w, x, z, size, a4, b2, b3);
        c = mix3(c, t, town);
        rough = mix(rough, 0.86, town);
        glow = town * lamp;
        n = mix3(n, UP, town).norm();
    }
    let mut k = if real { 2 } else { 0 };
    while k < 2 {
        let q = &PLACES[k as usize * 2];
        let (dx, dz) = (abs(x - q.x * 1000.0), abs(z - q.z * 1000.0));
        if max(dx, dz) < 2600.0 {
            let (on, flat) = airfield(q, x, z, size);
            c = mix3(c, flat * (0.86 + 0.18 * a4 + 0.10 * a3), on);
            rough = mix(rough, 0.75, on);
            n = mix3(n, UP, on).norm();
        }
        k += 1;
    }
    let mut k = if real { 0 } else { 8 };
    while k < 8 {
        let q = &w.land.chart.places[k as usize];
        if q.long > 0.0 {
            let (on, flat, lamp) = strip(q, x, z, size);
            let lit = lamp * w.live.night;
            c = mix3(c, mix3(flat * (0.86 + 0.18 * a4 + 0.10 * a3), v3(1.0, 0.85, 0.6), lit), on);
            rough = mix(rough, 0.75, on);
            glow = mix(glow, lit * 3.0, on);
            n = mix3(n, UP, on).norm();
        }
        k += 1;
    }
    // Quays of the harbor.
    let q = &PLACES[PORT];
    let (pa, pb) = within(q, x, z);
    let quay = band(pa, 620.0, max(size, 0.5)) * band(pb, 300.0, max(size, 0.5)) * smooth(1.0, 2.0, y) * if real { 0.0 } else { 1.0 };
    c = mix3(c, h(0x8e8b84) * (0.8 + 0.25 * a4), quay);
    // Rain darkens the soil, and gathers where it is level.
    let wet = w.live.wet * (1.0 - w.live.snow);
    if wet > 0.0 {
        let pool = smooth(0.60, 0.74, b3 * 0.6 + a4 * 0.4) * smooth(0.020, 0.004, steep) * smooth(6.0, 1.5, size);
        c = c * mix(0.66, 0.30, pool);
        rough = mix(min(rough, 0.55), 0.06, pool);
        n = mix3(n, UP, pool).norm();
    }
    // Sand, blades and pebbles where the eye is close.
    if size < 0.35 {
        let (a5, b5) = noise(w, x * (1.0 / 2.3), y * 0.4, z * (1.0 / 2.3));
        let (_, b6) = noise(w, x * 2.9, y, z * 2.9);
        let k = close * smooth(0.35, 0.05, size);
        c = c * mix(1.0, 0.62 + 0.40 * a5 + 0.38 * b6 + 0.12 * b5, k);
    }
    Spot { n, color: c, rough, metal: 0.0, glow, open }
}

/// The ground as mirrors show it: cheap, and without detail.
#[inline(always)]
pub fn far_ground(w: &World, p: V3) -> Spot {
    let n = upward(&w.land, p.x, p.z, 48.0);
    let steep = 1.0 - n.y;
    let (cold, dry) = (w.land.chart.cold, w.land.chart.dry);
    let c = mix3(mix3(h(0x5b6a38), h(0xb8935f), dry), h(0x7a7268), max(smooth(0.17, 0.33, steep), smooth(1050.0, 1500.0, p.y)));
    let c = mix3(c, v3(0.8, 0.83, 0.88), smooth(1250.0, 1600.0, p.y + cold) * smooth(0.46, 0.30, steep));
    Spot { n, color: c, rough: 1.0, metal: 0.0, glow: 0.0, open: 0.9 }
}

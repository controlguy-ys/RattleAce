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

/// The thing that a ray met. `size` is how large a point of the picture is there. What only mirrors and light see, not
/// `FULL`, does without the finer points.
#[inline(always)]
pub fn thing<const FULL: bool>(w: &World, id: u32, tri: u32, u: f32, v: f32, d: V3, size: f32) -> Spot {
    let q = &w.live.things[id as usize];
    skin::<FULL>(w, v3(q.rx[0], q.rx[1], q.rx[2]), v3(q.ry[0], q.ry[1], q.ry[2]), v3(q.rz[0], q.rz[1], q.rz[2]), q.glow, q.flags, tri, u, v, d, size)
}
/// The same for anything whose axes are known.
#[inline(always)]
pub fn skin<const FULL: bool>(w: &World, rx: V3, ry: V3, rz: V3, lit: f32, flags: u32, tri: u32, u: f32, v: f32, d: V3, size: f32) -> Spot {
    let (t, f) = (&w.shapes.tris[tri as usize], &w.shapes.faces[tri as usize]);
    let c = 1.0 - u - v;
    let mut ln = unfold(f.n[0]) * c + unfold(f.n[1]) * u + unfold(f.n[2]) * v;
    let turn = |l: V3| (rx * l.x + ry * l.y + rz * l.z).norm();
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
            let hot = lit;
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
        if FULL {
            let e = plates(w, &mut s, p, ln, size, m == mat::ALLOY);
            if e.dot(e) > 1e-6 {
                s.n = (s.n + turn(e) * e.len()).norm();
            }
        } else {
            s.color = s.color * 0.85;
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
    if m == mat::WORK {
        let (e, b) = noise(w, p.x * 0.05, p.y * 0.04, p.z * 0.05);
        s.rough = 0.62;
        s.color = s.color * (0.80 + 0.22 * e + 0.10 * b);
        s.color = mix3(s.color, s.color * v3(1.30, 1.0, 0.62), w.live.night);
        s.glow = w.live.night * (0.14 + 0.16 * e);
    }
    if m == mat::ROAD {
        // A bridge: lanes along it, counted from the middle of its street.
        let u = if w.land.chart.real != 0 {
            // Of a real bridge the picture's place tells how far across it is.
            let (e, g) = (t.e.len(), t.f.len());
            (pu - 0.5) * if g > e { e } else { max(e * e - g * g, 0.0).sqrt() }
        } else {
            p.x + 1600.0 - ((p.x + 1600.0) * (1.0 / BLOCK) + 0.5).floor() * BLOCK
        };
        let (_, b) = noise(w, p.x * 0.4, p.y * 0.4, p.z * 0.4);
        s.rough = 0.88;
        s.color = mix3(s.color * (0.8 + 0.3 * b), h(0xd8d8d0), lines(u, 15.0, p.z, max(size * 0.6, 0.12)) * smooth(1.2, 0.2, size));
        s.glow = w.live.night * 0.5;
        if w.land.chart.real != 0 {
            s.color = mix3(s.color, s.color * SODIUM, w.live.night);
            s.glow = s.glow * pools(p.x, p.z, size);
        }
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
    if m == mat::TOWER || m == mat::HOUSE {
        // Along the wall, whichever way it stands. A round one counts as flat from edge to edge.
        let k = t.e.cross(t.f).norm();
        let k = if k.dot(ln) < 0.0 { -k } else { k };
        let across = if abs(k.x) > 0.999 { p.z } else if abs(k.z) > 0.999 { p.x } else { p.x * k.z - p.z * k.x };
        if !FULL {
            wall_far(w, &mut s, f.color, across, p, abs(ln.y) > 0.5, m == mat::TOWER);
        } else if abs(ln.y) > 0.5 && m == mat::HOUSE {
            roof(w, &mut s, p, f, t, pu, pv, size);
        } else if m == mat::HOUSE {
            facade(w, &mut s, f.color, across, p, (1.0 - pv) * high, size);
        } else {
            curtain(w, &mut s, f.color, across, p, size);
        }
    }
    if flags & flag::TOWN != 0 && (m == mat::HOUSE || m == mat::TOWER) && abs(ln.y) < 0.5 && long > 7.0 && w.live.night > 0.0 {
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
    if flags & flag::TOWN != 0 {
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
    if flags & flag::BURNT != 0 {
        let (e, b) = noise(w, p.x * 0.3, p.y * 0.3, p.z * 0.3);
        let (e2, b2) = noise(w, p.x * 0.031, p.y * 0.031 + 0.4, p.z * 0.031);
        let k = smooth(0.38, 0.62, e * 0.45 + e2 * 0.55);
        s.color = mix3(v3(0.014, 0.013, 0.012), s.color * 0.55, k);
        s.rough = 0.85;
        s.metal = 0.0;
        // Embers in some places only, and the rest is soot.
        let hot = smooth(0.72, 0.92, b * 0.50 + b2 * 0.62) * sat(lit * 1.5);
        if hot > 0.0 {
            s.color = mix3(s.color, v3(1.0, 0.27 + 0.20 * hot, 0.05), hot);
            s.glow = hot * hot * 2.2;
        }
    }
    s
}

/// A wall as a mirror shows it: how dark its windows make it, and which of them are lit.
#[inline(always)]
fn wall_far(w: &World, s: &mut Spot, color: u32, across: f32, p: V3, flat: bool, glassy: bool) {
    s.rough = 0.8;
    if flat {
        s.color = s.color * 0.55;
        return;
    }
    let (u, v) = (across * (1.0 / 3.0), p.y * (1.0 / 3.6));
    let (fu, fv) = (fract(u), fract(v));
    let r = hash2(u.floor() as i32, v.floor() as i32 + color as i32);
    if glassy {
        (s.metal, s.rough) = (0.62, 0.10);
        s.color = s.color * (2.9 + (r & 255) as i32 as f32 * 0.0030);
    } else {
        s.color = mix3(s.color * 0.85, v3(0.018, 0.026, 0.032), if min(fu, 1.0 - fu) > 0.2 && fv > 0.25 && fv < 0.85 { 0.9 } else { 0.0 });
    }
    let floor = hash2(v.floor() as i32, color as i32) >> 5 & 7;
    if w.live.night > 0.0 && r >> 4 & 15 < if floor == 0 { 13 } else { 3 } && min(fu, 1.0 - fu) > 0.2 && fv > 0.25 && fv < 0.85 {
        let k = w.live.night * (0.25 + 0.75 * ((r >> 8 & 255) as i32 as f32 * 0.0039));
        s.color = mix3(s.color, if r >> 16 & 15 < 11 { v3(1.0, 0.60, 0.27) } else { v3(0.60, 0.80, 1.0) } * 0.6, 0.8 * k);
        s.glow = k * 0.95;
        s.metal = s.metal * (1.0 - 0.6 * k);
    }
}
/// A wall with windows. Every house has a rhythm of its own, and breaks it here and there: by a stair without windows, a
/// floor of machines, shutters and blinds.
#[inline(always)]
fn facade(w: &World, s: &mut Spot, color: u32, across: f32, p: V3, below: f32, size: f32) {
    let own = hash2(color as i32, 5);
    let style = own % 7;
    let (wide, tall) = (2.2 + (own >> 4 & 7) as i32 as f32 * 0.24, 3.0 + (own >> 8 & 3) as i32 as f32 * 0.27);
    let (cu, cv) = (across / wide, p.y / tall);
    let (iu, iv) = (cu.floor(), cv.floor());
    let (fx, fy) = (cu - iu, cv - iv);
    let r = hash2(iu as i32, iv as i32 + color as i32);
    let column = hash2(iu as i32, color as i32);
    let show = smooth(1.6, 0.4, size);
    let e = clamp(size / wide * 0.7, 0.02, 0.2);
    let slot = |x: f32, a: f32, b: f32| smooth(a - e, a + e, x) * smooth(b + e, b - e, x);
    let odd = iu as i32 & 1 == 1;
    let rim = 0.08 + (own >> 10 & 3) as i32 as f32 * 0.055;
    let mut glass = 0.0;
    let mut mean = 0.45;
    let mut deep = 0.0;
    if style == 0 {
        glass = slot(fx, rim, 1.0 - rim) * slot(fy, 0.25, 0.84);
    } else if style == 1 {
        // Bands of glass from pier to pier.
        let pier = 4 + (own >> 12 & 3) as i32;
        glass = slot(fy, 0.34, 0.86) * if (iu as i32).rem_euclid(pier) == 0 { slot(fx, 0.34, 1.2) } else { 1.0 - 0.5 * smooth(0.05, 0.0, fx) * show };
        mean = 0.48;
    } else if style == 2 {
        // Tall slots, one above the other.
        glass = slot(fx, 0.26, 0.76) * (1.0 - 0.75 * smooth(0.16, 0.12, fy));
    } else if style == 3 && odd {
        // Balconies: a rail before a deep shadow.
        deep = slot(fx, 0.05, 0.95) * slot(fy, 0.10, 0.90);
        glass = deep * smooth(0.36, 0.40, fy);
        mean = 0.55;
    } else if style == 4 {
        // Two and two.
        glass = if odd { slot(fx, 0.02, 0.62) } else { slot(fx, 0.38, 0.98) } * slot(fy, 0.22, 0.82);
        mean = 0.36;
    } else if style == 5 {
        // Large panes with a cross in each.
        glass = slot(fx, 0.05, 0.95) * slot(fy, 0.14, 0.92) * (1.0 - 0.8 * show * max(smooth(0.03, 0.01, abs(fx - 0.5)), smooth(0.03, 0.01, abs(fy - 0.62))));
        mean = 0.66;
    } else {
        // Narrow ones and wide ones by turns.
        let k = column >> 4 & 3;
        glass = slot(fx, 0.30 - 0.08 * k as i32 as f32, 0.70 + 0.08 * k as i32 as f32) * slot(fy, 0.24, 0.80);
        mean = 0.30;
    }
    // Where the rhythm breaks.
    let far = smooth(4.5, 1.5, size);
    let mut blank = 0.0;
    if column & 15 == 0 || (iv as i32).rem_euclid(9 + (own >> 14 & 7) as i32) == 3 && own >> 17 & 3 != 0 || below < 1.6 {
        blank = far;
    }
    if r >> 20 & 15 == 0 {
        blank = max(blank, 0.85 * show);
    }
    let group = (hash2((cu * 0.21).floor() as i32, (cv * 0.27).floor() as i32 + color as i32) & 255) as i32 as f32 * 0.0039 - 0.5;
    let glass = mix(mean * (1.0 + 0.5 * group * smooth(12.0, 4.0, size)), glass, show) * (1.0 - blank);
    // The wall itself: weather from above, and dirt that runs down below the sills.
    let (mut n, mut m, mut d) = (0.5, 0.5, 0.5);
    if size < 7.0 {
        (n, m) = noise(w, across * 0.031, p.y * 0.013, color as i32 as f32 * 0.0137);
        d = noise(w, across * 0.29, p.y * 0.017, 0.4).0;
    }
    let wall = s.color * ((0.72 + 0.42 * n + 0.16 * m) * (1.0 - 0.26 * smooth(0.45, 0.80, d) * far) * (1.0 - 0.18 * smooth(6.0, 0.0, below)));
    let wall = wall * (1.0 - 0.35 * show * smooth(0.05, 0.02, fy) * (own >> 19 & 1) as i32 as f32);
    // Behind the glass it is dark, or a blind hangs down to somewhere.
    let blind = if r >> 24 & 3 == 0 { smooth(0.95 - (r >> 12 & 255) as i32 as f32 * 0.0028, 0.97 - (r >> 12 & 255) as i32 as f32 * 0.0028, fy) * show } else { 0.0 };
    let inside = mix3(v3(0.018, 0.026, 0.032), v3(0.16, 0.155, 0.14) * (0.5 + (r >> 8 & 15) as i32 as f32 * 0.05), blind);
    s.color = mix3(wall, inside, glass * 0.92);
    if deep > glass {
        s.color = mix3(s.color, wall * 1.25, (deep - glass) * show);
    }
    s.rough = mix(0.8, 0.12 + 0.3 * blind, glass);
    let floor = hash2(iv as i32, color as i32) >> 5 & 7;
    if w.live.night > 0.0 && r & 15 < if floor == 0 { 13 } else { 3 } {
        let k = glass * w.live.night * (0.25 + 0.75 * ((r >> 8 & 255) as i32 as f32 * 0.0039));
        let warm = if r >> 16 & 15 < 11 { v3(1.0, 0.60, 0.27) } else if r >> 16 & 15 < 14 { v3(0.60, 0.85, 1.0) } else { neon(r >> 20) };
        s.glow = k * 0.95;
        s.color = mix3(s.color, warm * 0.6, 0.8 * k);
    }
}
/// A wall all of glass, with frames, floors and panes that differ from tower to tower.
#[inline(always)]
fn curtain(w: &World, s: &mut Spot, color: u32, across: f32, p: V3, size: f32) {
    let own = hash2(color as i32, 9);
    let (wide, tall) = (1.4 + (own & 7) as i32 as f32 * 0.27, 3.5 + (own >> 3 & 3) as i32 as f32 * 0.36);
    let (u, v) = (across / wide, p.y / tall);
    let (iu, iv) = (u.floor(), v.floor());
    let (fu, fv) = (u - iu, v - iv);
    let near = smooth(0.9, 0.2, size);
    let r = hash2(iu as i32, iv as i32 * 7 + color as i32);
    // Each pane hangs a little askew, so that what they mirror is broken.
    let (e1, e2) = ((r & 255) as i32 as f32 * 0.0039 - 0.5, (r >> 8 & 255) as i32 as f32 * 0.0039 - 0.5);
    s.n = (s.n + v3(e1, e2 * 0.7, e2 - e1 * 0.4) * (0.012 * near)).norm();
    s.metal = 0.62;
    s.rough = mix(0.10, 0.03, near);
    // Whole offices have their blinds down or up, which one sees from far away.
    let part = hash2((u * 0.17).floor() as i32, (v * 0.34).floor() as i32 + color as i32);
    let tone = 0.80 + 0.40 * ((part & 255) as i32 as f32 * 0.0039);
    s.color = s.color * 3.4 * mix(1.0, tone, smooth(8.0, 2.5, size)) * (0.88 + 0.24 * ((r >> 16 & 255) as i32 as f32 * 0.0039));
    let sill = 0.12 + (own >> 5 & 3) as i32 as f32 * 0.09;
    let post = if own >> 7 & 3 == 0 { 0.0 } else { smooth(0.07, 0.03, min(fu, 1.0 - fu)) };
    let fin = if own >> 9 & 3 == 0 && (iu as i32).rem_euclid(4) == 0 { smooth(0.30, 0.24, fu) } else { 0.0 };
    let frame = max(max(post, fin), smooth(sill + 0.03, sill, fv)) * near;
    // Every so often a floor without glass.
    let plant = if (iv as i32).rem_euclid(13 + (own >> 11 & 7) as i32) == 5 { smooth(5.0, 2.0, size) * (0.6 + 0.4 * smooth(0.3, 0.6, abs(fract(fv * 6.0) - 0.5) * 2.0)) } else { 0.0 };
    let frame = max(frame, plant);
    s.color = mix3(s.color, if own >> 13 & 3 == 0 { v3(0.20, 0.20, 0.19) } else { v3(0.05, 0.053, 0.058) }, frame);
    s.rough = mix(s.rough, 0.45, frame);
    s.metal = mix(s.metal, 0.2, frame);
    // At night some floors work late, each office with its own light.
    let late = hash2(iv as i32, (u * if own >> 15 & 1 == 0 { 0.25 } else { 0.5 }).floor() as i32 + color as i32);
    if w.live.night > 0.0 && late % 9 < 2 {
        // In each a few lamps are off, and the ceiling is brighter than the desks.
        let lamp = if r >> 20 & 3 == 0 { 0.12 } else { 0.45 + (r >> 24) as i32 as f32 * 0.0022 };
        let k = (1.0 - frame) * w.live.night * (0.20 + 0.55 * ((late >> 8 & 255) as i32 as f32 * 0.0039)) * lamp * mix(1.0, 0.55 + 0.75 * fv, near) * (1.0 - 0.6 * near * smooth(0.05, 0.02, min(fu, 1.0 - fu)));
        let warm = if late >> 16 & 7 < 5 { v3(1.0, 0.70, 0.40) } else if late >> 16 & 7 == 5 { v3(0.45, 0.80, 1.0) } else { v3(1.0, 0.35, 0.65) };
        s.color = mix3(s.color, warm * 0.55, 0.75 * k);
        s.glow = k * 0.9;
        s.metal = s.metal * (1.0 - 0.6 * k);
    }
}
/// A flat roof: gravel, tar, paint or tin, with a wall around it, patches and puddles.
#[inline(always)]
fn roof(w: &World, s: &mut Spot, p: V3, f: &Face, t: &Tri, pu: f32, pv: f32, size: f32) {
    let own = hash2(f.color as i32, 13);
    let (e, g) = ((t.e.x * t.e.x + t.e.z * t.e.z).sqrt(), (t.f.x * t.f.x + t.f.z * t.f.z).sqrt());
    let slant = max(e * e - g * g, g * g - e * e).sqrt();
    let (lu, lv) = if g > e { (e, slant) } else { (slant, g) };
    // Roofs over an outline do not know where their edge is.
    let d = if pu == 0.5 && pv == 0.5 { 9.0 } else { min(min(pu, 1.0 - pu) * lu, min(pv, 1.0 - pv) * lv) };
    let (mut a, mut b, mut n) = (0.5, 0.5, 0.5);
    if size < 7.0 {
        (a, b) = noise(w, p.x * 0.041, 0.3, p.z * 0.041);
        n = noise(w, p.x * 0.33, 0.6, p.z * 0.33).0;
    }
    let kind = own & 7;
    let c = if kind < 2 { s.color * 0.55 } else if kind < 4 { v3(0.045, 0.046, 0.050) } else if kind == 4 { v3(0.30, 0.29, 0.27) } else if kind == 5 { v3(0.055, 0.125, 0.080) } else if kind == 6 { v3(0.17, 0.085, 0.055) } else { v3(0.12, 0.125, 0.13) };
    let mut c = c * (0.62 + 0.45 * a + 0.35 * n);
    // Sheets of tar or tin, laid side by side.
    let q = if own >> 3 & 1 == 0 { p.x } else { p.z } * (1.0 / 4.6);
    c = c * (1.0 - 0.25 * smooth(0.04, 0.02, abs(fract(q) - 0.5)) * smooth(0.5, 0.15, size) * (kind & 1) as i32 as f32);
    c = c * (1.0 - 0.35 * smooth(0.55, 0.72, b));
    let soft = max(size * 0.6, 0.06);
    let wall = smooth(0.45 + soft, 0.45 - soft, d) * min(1.0, 0.7 / soft);
    let shade = smooth(1.5 + soft, 0.4, d) * (1.0 - wall);
    c = c * (1.0 - 0.45 * shade);
    s.color = mix3(c, mix3(s.color, v3(0.36, 0.35, 0.33), 0.4), wall * smooth(5.0, 1.0, size));
    s.rough = 0.92;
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
    let face = if top { 5u32 } else if side { 11 } else { 23 };
    // Long strakes of a ship, and the smaller skins of an aircraft, none laid like bricks.
    let l = if air { parcel(a, b, 11.0, 6.4, face, w.live.n4 as i32, 1.1, 0.0) } else { parcel(a, b, 19.0, 7.8, face, w.live.n4 as i32, 1.7, 0.0) };
    let (h, u, v) = (l.id, l.du, l.dv);
    let (la, lb) = (l.hu * 2.0, l.hv * 2.0);
    let one = unit(h);
    // From far away all of this is one color.
    let show = smooth(1.8, 0.5, size);
    let mut k = 1.0 + (one - 0.5) * if air { 0.15 } else { 0.30 } * show;
    if h & 31 == 7 {
        k *= 1.0 + 0.32 * show;
    }
    let (du, dv) = (l.hu - abs(u), l.hv - abs(v));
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
        let row = (p.y * (1.0 / 5.2)).floor();
        let hole = hash2((a * (1.0 / 4.3)).floor() as i32, row as i32 ^ 77);
        if side && row as i32 & 1 == 1 && hole & 3 != 0 && hash2(row as i32, (a * (1.0 / 34.0)).floor() as i32) & 3 != 0 && size < 0.6 {
            // A porthole, with somebody behind it now and then.
            let (u, v) = ((fract(a * (1.0 / 4.3)) - 0.5) * 4.3, (fract(p.y * (1.0 / 5.2)) - 0.5) * 5.2);
            let q = (u * u + v * v).sqrt();
            let glass = smooth(0.36 + e, 0.36 - e * 0.2, q);
            c = c * (1.0 - 0.45 * smooth(e + 0.09, 0.0, abs(q - 0.44)));
            let on = hole >> 12 & 1 == 0;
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

/// One of the pieces that something was split into: how far a place is from its middle, half its sides, how far
/// it is to the nearest border, and its number.
#[derive(Clone, Copy)]
struct Piece {
    du: f32,
    dv: f32,
    hu: f32,
    hv: f32,
    edge: f32,
    id: u32,
}
/// Splits blocks of `w` by `h` again and again, never in the middle and not all of them equally often, so that a few large
/// pieces lie among many small ones. Nothing becomes much narrower than `least`. With `slant` the cuts are not all at right angles.
#[inline(always)]
fn parcel(u: f32, v: f32, w: f32, h: f32, seed: u32, deep: i32, least: f32, slant: f32) -> Piece {
    let j = (v / h).floor();
    let r = hash2(j as i32, seed as i32);
    let u = u / w + unit(r);
    let i = u.floor();
    let (x, y) = ((u - i) * w, v - j * h);
    let mut id = hash2(i as i32 ^ (r >> 7) as i32, j as i32 + 31);
    let (mut a0, mut a1, mut b0, mut b1) = (0.0, w, 0.0, h);
    let mut edge = min(min(x, w - x), min(y, h - y));
    let mut k = 0;
    while k < deep {
        let q = hash2(id as i32, k * 7 + 3);
        let (lu, lv) = (a1 - a0, b1 - b0);
        // Now and then it stays whole.
        if k > 0 && q & 7 == 0 || max(lu, lv) < least * 2.4 {
            break;
        }
        let at = 0.27 + (q >> 8 & 255) as i32 as f32 * 0.0018;
        let lean = 0.62 + (q >> 16 & 255) as i32 as f32 * 0.0030;
        let tilt = ((q >> 24) as i32 as f32 * 0.0078 - 1.0) * slant;
        let first = if lu * lean > lv {
            let m = mix(a0, a1, at);
            let to = x - m - (y - (b0 + b1) * 0.5) * tilt;
            edge = min(edge, abs(to));
            let f = to < 0.0;
            if f { a1 = m } else { a0 = m }
            f
        } else {
            let m = mix(b0, b1, at);
            let to = y - m - (x - (a0 + a1) * 0.5) * tilt;
            edge = min(edge, abs(to));
            let f = to < 0.0;
            if f { b1 = m } else { b0 = m }
            f
        };
        id = hash2(q as i32, if first { 1 } else { 2 });
        k += 1;
    }
    Piece { du: x - (a0 + a1) * 0.5, dv: y - (b0 + b1) * 0.5, hu: (a1 - a0) * 0.5, hv: (b1 - b0) * 0.5, edge, id }
}

/// The ground of a real town, from its map: roads with lanes and pavements, yards between the houses, lawns and pitches. In
/// `open` it tells how much of it there is.
#[inline(always)]
fn district(w: &World, s: &mut Spot, x: f32, z: f32, size: f32, a3: f32, a4: f32, b3: f32, b4: f32, built: f32) {
    let (edge, road, mid, lies) = paved(&w.land, x, z);
    let soft = clamp(size * 0.10, 0.045, 0.5);
    let on = smooth(0.5 - soft, 0.5 + soft, edge);
    // What lies between: courts, gardens, car parks, each with its own surface.
    let l = parcel(x, z, 61.0, 47.0, 17, w.live.n4 as i32, 7.0, 0.25);
    let near = smooth(16.0, 4.0, size);
    let tone = mix(0.5, (l.id >> 8 & 255) as i32 as f32 * 0.0039, near);
    let what = l.id & 15;
    let yard = if what < 2 { mix3(h(0x5f6a44), h(0x767c54), b3) } else if what < 7 { mix3(h(0x837e74), h(0x99938a), tone) } else if what < 8 { mix3(h(0x8a7768), h(0x958474), tone) } else { mix3(h(0x6c6c6c), h(0x827f7a), tone) };
    let yard = mix3(h(0x7c786f), yard, near * 0.8) * (0.60 + 0.40 * a4 + 0.22 * a3);
    let yard = yard * (1.0 - 0.22 * smooth(0.5, 0.1, l.edge) * smooth(1.2, 0.3, size));
    // In dry lands all of it is dusty.
    let dry = w.land.chart.dry;
    let dust = mix3(h(0xa08a68), h(0xb9a07a), a3) * (0.62 + 0.40 * a4);
    let yard = mix3(yard, dust, dry * 0.55);
    let (mut c, mut much, mut rough) = (yard, built, 0.88);
    if lies == 4 && built < 0.5 {
        // Gravel, weeds and trodden earth.
        c = mix3(mix3(h(0x837c6c), h(0x978b76), a4), h(0x6c7446), smooth(0.45, 0.62, b3 * 0.6 + b4 * 0.4)) * (0.66 + 0.4 * a3 + 0.2 * b4);
        c = mix3(c, dust, dry * 0.85);
    }
    if lies == 4 {
        much = 1.0;
    }
    if lies == 1 {
        (c, much) = (mix3(h(0x5c7434), h(0x7d8c48), a3 * 0.6 + b4 * 0.4) * (0.72 + 0.45 * a4), 1.0);
    } else if lies == 3 {
        let clay = (x * 0.004).floor() + (z * 0.004).floor();
        c = if hash2(clay as i32, 5) & 1 == 0 { h(0x4c8040) } else { h(0xa8694a) } * (0.85 + 0.2 * a4);
        much = 1.0;
    } else if lies == 2 {
        (c, much) = (mix3(h(0x3c4424), h(0x5a5434), b4) * (0.55 + 0.5 * a4), 0.8);
    }
    // Pavements, then the road with its worn tracks and lines.
    let walk = smooth(0.24, 0.34, edge) * (1.0 - on) * smooth(3.0, 0.8, size) * if road >= 6 { 1.0 } else { 0.0 };
    c = mix3(c, h(0x9c978c) * (0.8 + 0.25 * a4), walk * 0.85);
    let tar = if road == 5 { mix3(h(0x5f5448), h(0x77695a), a4) } else if road == 6 { h(0x5c5d5f) } else if road == 7 { h(0x515254) } else { h(0x47484b) };
    let mut tar = tar * (0.80 + 0.30 * a4 + 0.10 * a3);
    if road == 8 {
        // A strip in the middle, planted here and there. Lines would be finer than the picture of the streets.
        tar = mix3(tar, mix3(h(0x8d897f), h(0x5f6e3c), smooth(0.45, 0.6, b3)) * (0.75 + 0.4 * a4), smooth(0.70, 0.88, mid) * 0.8 * smooth(5.0, 1.2, size));
    }
    c = mix3(c, tar, on);
    much = max(much, max(on, walk));
    rough = mix(rough, 0.80, on);
    // Lamps along the roads, more of them on the large ones.
    let r = hash2((x * 0.031).floor() as i32, (z * 0.031).floor() as i32);
    let under = pools(x + 9.0 * a3, z + 9.0 * b3, size);
    let lamp = max(on * under * if road == 8 { 0.62 } else if road == 7 { 0.44 } else if road == 6 { 0.24 } else { 0.0 }, if r & 7 == 0 { 0.08 } else { 0.02 });
    c = mix3(c, c * SODIUM, on * w.live.night);
    (s.color, s.open, s.glow, s.rough) = (c, much, lamp, rough);
}
/// What the light of street lamps does to the color of what it falls on.
const SODIUM: V3 = V3 { x: 1.75, y: 0.98, z: 0.42 };
/// How bright it is under the lamps of a street, and between them.
#[inline(always)]
fn pools(x: f32, z: f32, size: f32) -> f32 {
    let k = gpu_sin(x * 0.11 + z * 0.05) * gpu_sin(z * 0.11 - x * 0.05);
    mix(0.8, 0.30 + 1.25 * k * k, smooth(18.0, 6.0, size))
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
    // Every pattern repeats after a while. Each is turned its own way and pushed about by the one above it, so that one
    // never sees it do so.
    let (x2, z2) = ((x * 0.825 - z * 0.565) * (1.0 / 520.0) + a1 * 0.35, (x * 0.565 + z * 0.825) * (1.0 / 520.0) + b1 * 0.35);
    let (a2, b2) = noise(w, x2, y * (1.0 / 700.0), z2);
    let (x3, z3) = ((x * 0.454 + z * 0.891) * (1.0 / 96.0) + a2 * 0.28, (z * 0.454 - x * 0.891) * (1.0 / 96.0) + b2 * 0.28);
    let (a3, b3) = noise(w, x3, y * (1.0 / 80.0), z3);
    let (x4, z4) = (x * 0.951 + z * 0.309, z * 0.951 - x * 0.309);
    let near = smooth(5000.0, 400.0, far);
    // What is smaller than a point of the picture counts with its mean.
    let (mut a4, mut b4) = (0.5, 0.5);
    if size < 14.0 {
        let (e, f) = noise(w, x4 * (1.0 / 17.0) + a3 * 0.24, y * (1.0 / 15.0), z4 * (1.0 / 17.0) + b3 * 0.24);
        let k = smooth(14.0, 7.0, size);
        (a4, b4) = (mix(0.5, e, k), mix(0.5, f, k));
    }
    let close = smooth(900.0, 60.0, far);
    let steep = 1.0 - n.y;
    // Bumps from the slopes of the noise.
    if near > 0.0 && size < 9.0 {
        let (a5, b5) = noise(w, x3 + 0.454 * (3.0 / 96.0), y * (1.0 / 80.0), z3 - 0.891 * (3.0 / 96.0));
        let (a6, b6) = noise(w, x3 + 0.891 * (3.0 / 96.0), y * (1.0 / 80.0), z3 + 0.454 * (3.0 / 96.0));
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
    let inner = real && max(abs(x), abs(z)) < TOWN - 8.0;
    c = mix3(c, mix3(h(0xa87f52), h(0xcbab78), smooth(0.3, 0.7, a1 * 0.5 + b2 * 0.5)), dry);
    c = c * (0.72 + 0.35 * a3 + 0.30 * (b4 - 0.3) * near);
    let mut rough = 0.92;
    let mut glow = 0.0;
    // Tufts, clods and pebbles, where the eye is near enough.
    let (mut tuft, mut speck) = (0.5, 0.5);
    let small = smooth(0.55, 0.16, size);
    if small > 0.0 {
        let k = 1.0 / 5.2;
        let (x5, z5) = (x * k + a4 * 0.30 + a3 * 0.5, z * k + b4 * 0.30 + b3 * 0.5);
        let (e0, f0) = noise(w, x5, y * k, z5);
        let (e1, _) = noise(w, x5 + 0.10 * k, y * k, z5);
        let (e2, _) = noise(w, x5, y * k, z5 + 0.10 * k);
        let (g0, _) = noise(w, x4 * 0.93 + e0 * 0.3, y * 0.93, z4 * 0.93 + f0 * 0.3);
        (tuft, speck) = (mix(0.5, e0 * 0.7 + f0 * 0.3, small), mix(0.5, g0, small));
        n = (n + v3(e0 - e1, 0.0, e0 - e2) * (2.6 * small)).norm();
    }

    // Fields on level ground. Each district lies its own way, and its land has been split by heirs again and again.
    let level = smooth(0.030, 0.010, steep) * smooth(190.0, 130.0, y) * smooth(3.0, 9.0, y);
    if level > 0.0 && size < 160.0 {
        // Borders bend with the land.
        let (wx, wz) = (x + 74.0 * gpu_sin(z * 0.0031 + 1.4 * gpu_sin(x * 0.0011)) + 17.0 * gpu_sin(z * 0.0110 + x * 0.0050), z + 74.0 * gpu_sin(x * 0.0027 + 1.4 * gpu_sin(z * 0.0013 + 2.0)) + 17.0 * gpu_sin(x * 0.0120 - z * 0.0040));
        let (du, dv) = (wx * (1.0 / 2300.0), wz * (1.0 / 2300.0));
        let (iu, iv) = ((du - 0.5).floor(), (dv - 0.5).floor());
        let (mut best, mut next, mut q, mut i) = (9.0, 9.0, 0u32, 0);
        while i < w.live.n4 as i32 {
            let (gx, gz) = (iu + (i & 1) as f32, iv + (i >> 1) as f32);
            let e = hash2(gx as i32, gz as i32);
            let (ex, ez) = (gx + 0.14 + (e & 255) as i32 as f32 * 0.0028 - du, gz + 0.14 + (e >> 8 & 255) as i32 as f32 * 0.0028 - dv);
            let l = (ex * ex + ez * ez).sqrt();
            if l < best {
                (next, best, q) = (best, l, e);
            } else if l < next {
                next = l;
            }
            i += 1;
        }
        let border = (next - best) * 1150.0;
        let t = (q >> 16 & 255) as i32 as f32 * 0.0123;
        let (s, k) = (gpu_sin(t), gpu_cos(t));
        let big = 0.70 + (q >> 24) as i32 as f32 * 0.0030;
        let (u, v) = (wx * k + wz * s, wz * k - wx * s);
        let l = parcel(u, v, 820.0 * big, 610.0 * big, q, w.live.n4 as i32 + 2, 62.0 * big, 0.30);
        let id = l.id;
        // A district grows mostly one or two things.
        let pick = if id >> 20 & 7 < 3 { q >> 3 } else if id >> 20 & 7 < 5 { q >> 9 } else { id } & 15;
        let mut f = if pick < 3 { h(0xb8a25c) } else if pick < 5 { h(0xc6b670) } else if pick < 7 { h(0x7d9440) } else if pick < 9 { h(0x5e7b34) } else if pick < 11 { h(0x93a04a) } else if pick < 12 { h(0x4f6a30) } else if pick < 14 { h(0x7a6242) } else if pick < 15 { h(0x93795a) } else { h(0xb3a734) };
        let (r0, r1) = ((id & 255) as i32 as f32 * 0.0039 - 0.5, (id >> 8 & 255) as i32 as f32 * 0.0039 - 0.5);
        f = v3(f.x * (1.0 + 0.30 * r0 + 0.22 * r1), f.y * (1.0 + 0.30 * r0), f.z * (1.0 + 0.30 * r0 - 0.30 * r1));
        // It never grows alike all over.
        f = f * (0.62 + 0.42 * a3 + 0.22 * b4 + 0.14 * b2);
        let e = max(size * 0.5, 0.4);
        let edge = l.edge + (b4 - 0.5) * 3.0;
        // Rows along the longer side, and the tracks of the tractor.
        let across = if l.hu > l.hv { l.dv } else { l.du };
        let gap = 2.2 + (id >> 12 & 3) as i32 as f32 * 1.3;
        f = f * (1.0 - 0.26 * near * smooth(gap * 0.6, gap * 0.12, size) * smooth(0.25, 0.7, abs(fract(across / gap) - 0.5) * 2.0));
        if id >> 14 & 3 != 0 {
            f = f * (1.0 - 0.24 * smooth(1.5 + e, 1.5 - e, abs(fract(across * (1.0 / 27.0)) - 0.5) * 27.0) * smooth(7.0, 2.0, size) * smooth(4.0, 9.0, edge));
        }
        // The rim is ploughed the other way.
        f = f * (1.0 - 0.13 * smooth(12.0 + e, 12.0 - e, edge) * smooth(20.0, 6.0, size));
        let use_ = id >> 16 & 15;
        if use_ < 3 || l.hu * l.hv < 900.0 {
            // Grass, with beasts' paths and wet spots.
            let g = mix3(h(0x6c8038), h(0x96994f), smooth(0.3, 0.7, a3 * 0.6 + b4 * 0.4));
            f = g * (0.75 + 0.45 * b3);
        } else if use_ == 3 {
            // An orchard: crowns in rows, no two alike.
            let k = 1.0 / 9.0;
            let (gu, gv) = ((l.du * k).floor(), (l.dv * k).floor());
            let o = hash2(gu as i32 + (id & 1023) as i32, gv as i32);
            let (ou, ov) = (l.du - (gu + 0.38 + (o & 255) as i32 as f32 * 0.0009) * 9.0, l.dv - (gv + 0.38 + (o >> 8 & 255) as i32 as f32 * 0.0009) * 9.0);
            let r = 2.2 + (o >> 16 & 255) as i32 as f32 * 0.0075;
            let on = mix(0.34, smooth(r + e, r - e, (ou * ou + ov * ov).sqrt()), smooth(5.0, 1.8, size)) * smooth(3.0, 7.0, edge);
            f = mix3(h(0x7d8a45) * (0.8 + 0.3 * a4), h(0x3f5826) * (0.8 + 0.5 * a4), on);
        } else if use_ == 4 && l.hu * l.hv > 14000.0 {
            // Watered from an arm that turns.
            let r = (l.du * l.du + l.dv * l.dv).sqrt();
            let on = smooth(2.0 + e, -2.0 - e, r - min(l.hu, l.hv) * 0.94);
            f = mix3(mix3(h(0x9a8a5c), h(0x7c8046), b3) * (0.75 + 0.4 * a4), f * (0.93 + 0.10 * smooth(0.2, 0.8, abs(fract(r * (1.0 / 31.0)) - 0.5) * 2.0)), on);
        }
        // Between fields there is a hedge with gaps, a strip of grass, or nothing but a furrow.
        let what = id >> 26 & 3;
        let wide = if what == 0 { 0.7 } else if what == 1 { 2.6 } else { 3.6 };
        let line = smooth(wide + e, wide - e, edge) * smooth(26.0, 5.0, size);
        let seam = if what < 2 { mix3(h(0x7f8446), h(0x6d6038), b3) } else { h(0x2c3d1e) * (0.7 + 0.6 * a4) };
        f = mix3(f, seam, line * if what > 1 { smooth(0.36, 0.52, b3 * 0.5 + a3 * 0.5) } else { 0.8 });
        let farm = level * if real { smooth(600.0, 100.0, cold) } else { 1.0 } * smooth(0.36, 0.46, b1 + (a2 - 0.5) * 0.3 - 0.22 * dry);
        c = mix3(c, f, farm);
        // Lanes between districts.
        c = mix3(c, h(0x86827a), smooth(3.6 + e, 3.6 - e, border) * smooth(30.0, 6.0, size) * level);
    }

    // Woods: crowns that catch the light one by one.
    let grown = smooth(0.505, 0.565, growth(land, x, z) - level * if real { 0.0 } else { 0.13 } + smooth(0.02, 0.12, steep) * 0.10);
    let wood = grown * smooth(1250.0, 950.0, up + (a2 - 0.5) * 350.0) * (1.0 - built * if inner { 0.0 } else { 1.0 }) * smooth(0.52, 0.36, steep) * smooth(6.0, 16.0, y) * (1.0 - 0.94 * dry);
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
        while i < w.live.n8 as i32 + 1 {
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

    if inner {
        let mut q = Spot { n: UP, color: c, rough, metal: 0.0, glow: 0.0, open: 0.0 };
        district(w, &mut q, x, z, size, a3, a4, b3, b4, built);
        // Nothing of it lies on water, and nothing but roads on a mountain.
        let on = q.open * smooth(0.90, 0.80, wet) * (1.0 - min(crown.part * 2.0, 1.0));
        c = mix3(c, q.color, on);
        rough = mix(rough, q.rough, on);
        n = mix3(n, UP, on * 0.6).norm();
        glow = on * w.live.night * q.glow;
    } else if built > 0.0 {
        // Roofs, yards and streets of a real town, turned a little from district to district, with lamps at night.
        // Its blocks are of all sizes, as they grew.
        let (wx, wz) = (x + 60.0 * gpu_sin(z * 0.0043 + 1.2 * gpu_sin(x * 0.0021)), z + 60.0 * gpu_sin(x * 0.0037 + 1.2 * gpu_sin(z * 0.0024)));
        let q = hash2((wx * (1.0 / 1100.0)).floor() as i32, (wz * (1.0 / 1100.0)).floor() as i32);
        let t = (q & 255) as i32 as f32 * 0.0061;
        let (s, k) = (gpu_sin(t), gpu_cos(t));
        let l = parcel(wx * k + wz * s, wz * k - wx * s, 290.0, 210.0, q, w.live.n4 as i32 + 1, 24.0, 0.16);
        let e = max(size * 0.5, 0.3);
        let broad = 2.4 + (q >> 8 & 3) as i32 as f32 * 0.7;
        let way = mix(0.24, smooth(broad + e, broad - e, l.edge), smooth(34.0, 11.0, size));
        let r = l.id;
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

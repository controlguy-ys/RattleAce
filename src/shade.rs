//! What things are made of: paint, metal, cloth and screens, and the ground with its fields, woods, rock and snow.

use crate::World;
use crate::cloud::noise;
use crate::frame::*;
use crate::gpu::*;
use crate::land::*;
use crate::math::*;
use crate::mesh::*;
use crate::places::*;

pub const SKIN_W: usize = 2048;
pub const SKIN_H: usize = 1024;
pub const PIT: usize = 1024;
pub const SCREEN_W: usize = 1024;
pub const SCREEN_H: usize = 512;

/// Pictures that the page paints when it starts: both aircraft and the cockpit's lettering.
#[repr(C, align(16))]
pub struct Paint {
    pub skin: [[u32; SKIN_W * SKIN_H]; 2],
    pub pit: [u32; PIT * PIT],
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
    let painted = m == mat::PAINT || m == mat::SKIN2;
    if painted || m == mat::LABEL || m == mat::SCREEN {
        let mut at = (0u32, 0.0, 0.0);
        if painted {
            let row = (p.z + 10.0) * 51.2;
            let col = if ln.y > 0.55 {
                (p.x + 7.5) * 51.2
            } else if ln.y < -0.55 {
                768.0 + (p.x + 7.5) * 51.2
            } else {
                clamp((p.y + 1.2) * 51.2, 1.0, 254.0) + if ln.x > 0.0 { 1536.0 } else { 1792.0 }
            };
            at = (if m == mat::PAINT { 0 } else { 1 }, col, row);
        } else if m == mat::LABEL {
            at = (2, pu * PIT as f32, pv * PIT as f32);
        } else {
            at = (3, pu * SCREEN_W as f32, pv * SCREEN_H as f32);
        }
        let (wide, high) = if at.0 < 2 { (SKIN_W as u32, SKIN_H as u32) } else if at.0 == 2 { (PIT as u32, PIT as u32) } else { (SCREEN_W as u32, SCREEN_H as u32) };
        let (x, y) = (clamp(at.1 - 0.5, 0.0, wide as i32 as f32 - 1.01), clamp(at.2 - 0.5, 0.0, high as i32 as f32 - 1.01));
        let (i, j) = (x.floor(), y.floor());
        let k = j as i32 as u32 * wide + i as i32 as u32;
        let read = |k: u32| if at.0 < 2 { w.paint.skin[at.0 as usize][k as usize] } else if at.0 == 2 { w.paint.pit[k as usize] } else { w.screens[k as usize] };
        let (c, a) = blend4(read(k), read(k + 1), read(k + wide), read(k + wide + 1), x - i, y - j);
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
    if m == mat::LAMP {
        s.glow = 2.0 + 9.0 * w.live.night;
        s.rough = 0.2;
    }
    if m == mat::MIRROR {
        s.metal = 1.0;
        s.rough = 0.0;
        s.color = v3(0.86, 0.88, 0.88);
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
    if m == mat::HOUSE {
        // Floors of 3.4 metres with a window every 2.6. The corner's color picks one of the faces.
        let across = if abs(ln.x) > 0.5 { p.z } else { p.x };
        let (fx, fy) = (fract(across * (1.0 / 2.6)), fract(p.y * (1.0 / 3.4)));
        if abs(ln.y) < 0.5 {
            let fade = smooth(1.6, 0.4, size);
            let glass = smooth(0.12, 0.16, fx) * smooth(0.88, 0.84, fx) * smooth(0.24, 0.28, fy) * smooth(0.86, 0.82, fy);
            let glass = mix(0.45, glass, fade);
            s.color = mix3(s.color, v3(0.018, 0.026, 0.032), glass * 0.92);
            s.rough = mix(0.8, 0.12, glass);
            let r = hash2((across * (1.0 / 2.6)).floor() as i32, (p.y * (1.0 / 3.4)).floor() as i32 + f.color as i32);
            if w.live.night > 0.0 && r & 7 < 3 {
                s.glow = glass * w.live.night * 3.0;
                s.color = mix3(s.color, v3(1.0, 0.62, 0.28), glass * w.live.night);
            }
        } else {
            s.rough = 0.9;
            s.color = s.color * 0.55;
        }
    }
    if q.flags & flag::BURNT != 0 {
        let (e, b) = noise(w, p.x * 0.3, p.y * 0.3, p.z * 0.3);
        let k = smooth(0.35, 0.6, e);
        s.color = mix3(v3(0.012, 0.011, 0.010), s.color * 0.5, k);
        s.rough = 0.85;
        s.metal = 0.0;
        if b > 0.62 {
            s.color = v3(1.0, 0.30, 0.05);
            s.glow = q.glow * (b - 0.62) * 40.0;
        }
    }
    s
}

/// Where a place lies in the frame of an airfield: along the runway and across it, in metres.
#[inline(always)]
fn within(q: &Place, x: f32, z: f32) -> (f32, f32) {
    let (s, c) = (gpu_sin(q.turn), gpu_cos(q.turn));
    let (dx, dz) = (x - q.x * 1000.0, z - q.z * 1000.0);
    (dx * s - dz * c, dx * c + dz * s)
}
/// One where `|x|` is below `a`, with an edge as soft as a point of the picture.
#[inline(always)]
fn band(x: f32, a: f32, soft: f32) -> f32 {
    smooth(a + soft, a - soft, abs(x))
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

/// The ground at a place in the world, seen from `far` away; `size` is how large a point of the picture is there.
#[inline(always)]
pub fn ground(w: &World, p: V3, far: f32, size: f32) -> Spot {
    let land = &w.land;
    let (x, z) = (p.x, p.z);
    let wide = max(20.0, size * 1.5);
    let mut n = upward(land, x, z, wide);
    let y = p.y;
    let wet = wetness(land, x, z);
    let (a1, b1) = noise(w, x * (1.0 / 2600.0), 0.17, z * (1.0 / 2600.0));
    let (a2, b2) = noise(w, x * (1.0 / 520.0), y * (1.0 / 700.0), z * (1.0 / 520.0));
    let (a3, b3) = noise(w, x * (1.0 / 96.0), y * (1.0 / 80.0), z * (1.0 / 96.0));
    let (a4, b4) = noise(w, x * (1.0 / 17.0), y * (1.0 / 15.0), z * (1.0 / 17.0));
    let near = smooth(5000.0, 400.0, far);
    let close = smooth(900.0, 60.0, far);
    let steep = 1.0 - n.y;
    // Bumps from the slopes of the noise.
    {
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
    c = c * (0.72 + 0.35 * a3 + 0.30 * (b4 - 0.3) * near);
    let mut rough = 0.92;
    let mut glow = 0.0;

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
        let farm = level * smooth(0.36, 0.46, b1 + (a2 - 0.5) * 0.3);
        c = mix3(c, f, farm);
        // Lanes between districts.
        let lane = max(smooth(4.0 + e, 4.0 - e, abs(x - (dx + 0.5) * 1900.0 + (a1 - 0.5) * 220.0)), smooth(4.0 + e, 4.0 - e, abs(z - (dz + 0.5) * 1700.0 + (b1 - 0.5) * 180.0))) * smooth(30.0, 6.0, size);
        c = mix3(c, h(0x86827a), lane * level);
    }

    // Woods: crowns that catch the light one by one.
    let grown = smooth(0.42, 0.50, a1 * 0.45 + b2 * 0.40 + a2 * 0.25 - level * 0.16 + smooth(0.02, 0.12, steep) * 0.10);
    let wood = grown * smooth(1250.0, 950.0, y + (a2 - 0.5) * 350.0) * smooth(0.52, 0.36, steep) * smooth(6.0, 16.0, y);
    if wood > 0.0 {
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
        let show = smooth(9.0, 2.5, size);
        let crown = sat(1.0 - best * 1.5);
        let firs = smooth(350.0, 750.0, y + (a2 - 0.5) * 400.0);
        let leaf = mix3(mix3(h(0x3a5122), h(0x566b2c), (pick >> 16 & 255) as i32 as f32 * 0.0039), h(0x24381f), firs);
        let leaf = leaf * mix(0.62, 0.35 + 0.85 * crown, show) * (0.80 + 0.4 * a3);
        c = mix3(c, leaf, wood);
        n = (n + v3(-to.0, 0.0, -to.1) * (0.85 * wood * show)).norm();
        rough = mix(rough, 0.98, wood);
    }

    // Rock where it is steep or high, in layers.
    let stone = max(smooth(0.17, 0.33, steep + (a2 - 0.5) * 0.12), smooth(1050.0, 1500.0, y + (a1 - 0.5) * 500.0) * 0.85);
    let seam = noise(w, x * (1.0 / 900.0), y * (1.0 / 95.0), z * (1.0 / 900.0)).0;
    let rock = mix3(h(0x6d665d), h(0x9a9084), seam) * (0.55 + 0.45 * a3 + 0.40 * (b4 - 0.35) * near);
    let rock = mix3(rock, h(0x4d4a47), smooth(0.45, 0.75, b2) * 0.6);
    c = mix3(c, rock, stone);
    // Gravel and water where streams run.
    let bed = smooth(0.66, 0.80, wet + (b3 - 0.5) * 0.10) * smooth(0.20, 0.08, steep);
    c = mix3(c, h(0x8d877c) * (0.6 + 0.6 * a4), bed * 0.75);
    let water = smooth(0.86, 0.90, wet) * smooth(0.10, 0.04, steep);
    c = mix3(c, h(0x223238), water);
    rough = mix(rough, 0.12, water);
    if water > 0.5 {
        n = v3(n.x * 0.1, 1.0, n.z * 0.1).norm();
    }
    // Snow lies where it is high and not too steep.
    let white = smooth(1180.0, 1620.0, y + (a1 - 0.5) * 520.0 + (a3 - 0.5) * 160.0 - n.z * 240.0) * smooth(0.46, 0.30, steep + (a3 - 0.5) * 0.14);
    c = mix3(c, v3(0.80, 0.83, 0.88) * (0.90 + 0.14 * a3), white);
    rough = mix(rough, 0.62, white);
    // Beaches.
    let sand = smooth(7.5, 2.5, y + (a2 - 0.5) * 5.0) * smooth(0.16, 0.06, steep);
    c = mix3(c, h(0xc9b88e) * (0.8 + 0.3 * a4), sand);
    c = mix3(c, h(0x6b6350), smooth(1.6, 0.2, y) * 0.7);
    rough = mix(rough, 0.35, smooth(1.4, 0.2, y));

    // Where people live and fly.
    let q = &PLACES[CITY];
    let (cx, cz) = (x - q.x * 1000.0, z - q.z * 1000.0);
    let town = smooth(2500.0, 1900.0, (cx * cx + cz * cz).sqrt() + (a2 - 0.5) * 900.0) * smooth(1.0, 6.0, y);
    if town > 0.0 {
        let (u, v) = (fract(x * (1.0 / 110.0)), fract(z * (1.0 / 80.0)));
        let e = max(size * 0.6, 0.15);
        let road = max(smooth(6.0 + e, 6.0 - e, min(u, 1.0 - u) * 110.0), smooth(6.0 + e, 6.0 - e, min(v, 1.0 - v) * 80.0));
        let lots = mix3(mix3(h(0x8d8a84), h(0x76806a), smooth(0.4, 0.6, b3)), h(0x4c4d50), smooth(0.5, 0.55, b2));
        c = mix3(c, mix3(lots, h(0x3c3e41), road) * (0.75 + 0.35 * a4), town);
        let dash = smooth(0.25 + e, 0.25 - e, min(u, 1.0 - u) * 110.0) * smooth(1.2, 0.2, size);
        c = mix3(c, h(0xd8d8d0), dash * town * road * 0.6);
        glow = town * road * w.live.night * 0.5;
        n = mix3(n, UP, town).norm();
    }
    let mut k = 0;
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
    // Quays of the harbor.
    let q = &PLACES[PORT];
    let (pa, pb) = within(q, x, z);
    let quay = band(pa, 620.0, max(size, 0.5)) * band(pb, 300.0, max(size, 0.5)) * smooth(1.0, 2.0, y);
    c = mix3(c, h(0x8e8b84) * (0.8 + 0.25 * a4), quay);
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
    let c = mix3(h(0x5b6a38), h(0x7a7268), max(smooth(0.17, 0.33, steep), smooth(1050.0, 1500.0, p.y)));
    let c = mix3(c, v3(0.8, 0.83, 0.88), smooth(1250.0, 1600.0, p.y) * smooth(0.46, 0.30, steep));
    Spot { n, color: c, rough: 1.0, metal: 0.0, glow: 0.0, open: 0.9 }
}

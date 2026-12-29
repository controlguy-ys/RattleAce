//! The cockpit: a panel with three displays, a head-up display, consoles with their switches, mirrors on the bow,
//! a seat, and a pilot whose hands move stick and throttle.

use crate::hangar::{HORNET, plan};
use crate::jet::{BOW, bow, sill};
use crate::math::*;
use crate::mesh::*;

pub const TUB: usize = 60;
pub const STICK: usize = 61;
pub const LEVER: usize = 62;
pub const GLASS: usize = 63;
pub const PEDAL: usize = 64;
pub const PILOT: usize = 65;
pub const ARM_R: usize = 66;
pub const ARM_L: usize = 67;
pub const EYE: V3 = V3 { x: 0.0, y: 0.925, z: -4.83 };
/// Where stick, throttle and pedals turn.
pub const STICK_AT: V3 = V3 { x: 0.300, y: 0.250, z: -5.20 };
pub const LEVER_AT: V3 = V3 { x: -0.320, y: 0.130, z: -5.10 };
pub const PEDAL_AT: V3 = V3 { x: 0.13, y: -0.02, z: -5.92 };
const ELBOW_R: V3 = V3 { x: 0.300, y: 0.350, z: -4.78 };
const ELBOW_L: V3 = V3 { x: -0.320, y: 0.330, z: -4.72 };

/// The panel lies in a plane of its own: `u` to the right and `v` up along it.
pub struct Board {
    o: V3,
    u: V3,
    v: V3,
    n: V3,
}
impl Board {
    fn at(&self, u: f32, v: f32, h: f32) -> V3 {
        self.o + self.u * u + self.v * v + self.n * h
    }
    fn frame(&self, u: f32, v: f32, h: f32) -> M34 {
        M34 { x: self.u, y: self.v, z: self.n, t: self.at(u, v, h) }
    }
}
pub fn board() -> Board {
    let v = v3(0.0, 0.966, -0.259);
    Board { o: v3(0.0, 0.425, -5.640), u: v3(1.0, 0.0, 0.0), v, n: v3(1.0, 0.0, 0.0).cross(v) }
}

fn knob(b: &mut Bench, m: &M34, r: f32, h: f32) {
    b.at(*m);
    b.ink(mat::PLASTIC, 0x17181a);
    b.lathe(&[(r * 1.15, 0.0), (r * 1.15, h * 0.22), (r, h * 0.28), (r * 0.92, h * 0.94), (r * 0.80, h), (0.0, h)], 18, false);
    b.ink(mat::PLASTIC, 0xd8d8d0);
    b.block(v3(0.0, r * 0.55, h), v3(r * 0.08, r * 0.38, 0.0006), 0.0002);
}
fn toggle(b: &mut Bench, m: &M34, up: bool, guard: bool) {
    b.at(*m);
    b.ink(mat::METAL, 0x8d9196);
    b.lathe(&[(0.0062, 0.0), (0.0062, 0.003), (0.0045, 0.004), (0.0, 0.004)], 6, true);
    let s = if up { 0.0055 } else { -0.0055 };
    b.ink(mat::METAL, 0xc9ccd0);
    b.rod(v3(0.0, 0.0, 0.003), v3(0.0, s, 0.0165), 0.0016, 0.0024, 8);
    b.ball(v3(0.0, s * 1.05, 0.0172), v3(0.0027, 0.0027, 0.0027), 5);
    if guard {
        b.ink(mat::PLASTIC, 0xb02318);
        b.block(v3(0.0, 0.004, 0.012), v3(0.0065, 0.0155, 0.0075), 0.0016);
    }
}
fn key(b: &mut Bench, m: &M34, w: f32, h: f32, d: f32, c: u32) {
    b.at(*m);
    b.ink(mat::PLASTIC, c);
    b.block(v3(0.0, 0.0, d * 0.5), v3(w, h, d * 0.5), min(w, h) * 0.22);
}
/// A display with its frame and the keys around it. `at` is its part of the picture that the displays are drawn in.
fn display(b: &mut Bench, p: &Board, u: f32, v: f32, r: f32, at: [f32; 4]) {
    let m = p.frame(u, v, 0.0);
    let e = r + 0.019;
    b.at(m);
    b.ink(mat::PLASTIC, 0x1d1f21);
    for (x, y, w, h) in [(0.0, (r + e) * 0.5, e, (e - r) * 0.5), (0.0, -(r + e) * 0.5, e, (e - r) * 0.5), ((r + e) * 0.5, 0.0, (e - r) * 0.5, r), (-(r + e) * 0.5, 0.0, (e - r) * 0.5, r)] {
        b.block(v3(x, y, 0.006), v3(w, h, 0.0075), 0.0022);
    }
    b.ink(mat::SCREEN, 0xffffff);
    b.card(v3(-r, -r, 0.0035), v3(r, -r, 0.0035), v3(r, r, 0.0035), v3(-r, r, 0.0035), at);
    for k in 0..5 {
        let s = (k as f32 - 2.0) * r * 0.36;
        for (x, y) in [(s, e - 0.0085), (s, -e + 0.0085), (e - 0.0085, s), (-e + 0.0085, s)] {
            key(b, &m.moved(v3(x, y, 0.0125)), 0.0068, 0.0058, 0.0042, 0x34373a);
        }
    }
    for (x, y) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        b.at(m.moved(v3(x * (e - 0.006), y * (e - 0.006), 0.0135)));
        b.ink(mat::METAL, 0x5b5f64);
        b.lathe(&[(0.0034, 0.0), (0.0030, 0.0012), (0.0, 0.0012)], 10, true);
    }
}
fn gauge(b: &mut Bench, p: &Board, u: f32, v: f32, r: f32, at: [f32; 4]) {
    let m = p.frame(u, v, 0.0);
    b.at(m);
    b.ink(mat::SCREEN, 0xffffff);
    b.card(v3(-r, -r, 0.002), v3(r, -r, 0.002), v3(r, r, 0.002), v3(-r, r, 0.002), at);
    b.ink(mat::PLASTIC, 0x17181a);
    b.lathe(&[(r * 1.5, 0.0), (r * 1.22, 0.0095), (r * 1.06, 0.0095), (r * 0.985, 0.0022)], 32, false);
}

/// The outline of a plate with round corners, `w` and `h` from its middle to its edges.
fn pane(w: f32, h: f32, r: f32) -> [(f32, f32); 20] {
    let mut o = [(0.0, 0.0); 20];
    for (k, q) in o.iter_mut().enumerate() {
        let corner = k / 5;
        let a = 0.5 * PI * (corner as f32 + (k % 5) as f32 * 0.25);
        let (x, y) = (if corner == 0 || corner == 3 { w - r } else { r - w }, if corner < 2 { h - r } else { r - h });
        *q = (x + r * cos(a), y + r * sin(a));
    }
    o
}
/// A gloved hand that closes around something at the origin which stands along y.
fn hand(b: &mut Bench, side: f32) {
    b.ink(mat::CLOTH, 0x4a5138);
    b.ball(v3(0.012 * side, 0.0, 0.034), v3(0.024, 0.043, 0.030), 9);
    for k in 0..4 {
        let y = 0.030 - 0.0195 * k as f32;
        let r = 0.0098 - 0.0007 * k as f32;
        b.tube(&[(v3(0.030 * side, y, 0.028), r), (v3(0.034 * side, y, 0.002), r * 1.02), (v3(0.022 * side, y, -0.022), r), (v3(-0.004 * side, y, -0.030), r * 0.95), (v3(-0.024 * side, y, -0.018), r * 0.82)], 9);
    }
    b.tube(&[(v3(-0.012 * side, 0.012, 0.040), 0.012), (v3(-0.026 * side, 0.030, 0.022), 0.0112), (v3(-0.022 * side, 0.044, -0.002), 0.0095)], 9);
}
fn sleeve(b: &mut Bench, from: V3, to: V3) {
    let d = to - from;
    b.ink(mat::CLOTH, 0x46503a);
    let q = |t: f32, r: f32| (from + d * t, r);
    b.tube(&[q(-0.12, 0.054), q(0.02, 0.056), q(0.16, 0.053), q(0.30, 0.055), q(0.44, 0.049), q(0.58, 0.050), q(0.72, 0.043), q(0.86, 0.041), q(0.93, 0.036)], 16);
    b.ink(mat::CLOTH, 0x2f3528);
    b.tube(&[q(0.88, 0.0385), q(0.95, 0.037), q(1.02, 0.030)], 14);
}

pub fn build(b: &mut Bench, s: &mut Shapes) {
    let p = board();
    b.begin();
    // The board itself, printed.
    let edge = [(-0.43f32, -0.20f32), (-0.20, -0.30), (0.20, -0.30), (0.43, -0.20), (0.445, 0.11), (0.36, 0.20), (-0.36, 0.20), (-0.445, 0.11)];
    b.ink(mat::LABEL, 0xffffff);
    for k in 0..8 {
        let (a, c) = (edge[k], edge[(k + 1) % 8]);
        let q = |e: (f32, f32)| corner(p.at(e.0, e.1, 0.0), p.n, (e.0 + 0.46) / 0.92, (0.30 - e.1) / 0.92);
        b.tri(q((0.0, 0.0)), q(a), q(c));
    }
    b.ink(mat::PLASTIC, 0x202224);
    for k in 0..8 {
        let (a, c) = (edge[k], edge[(k + 1) % 8]);
        b.flat(p.at(a.0, a.1, 0.0), p.at(c.0, c.1, 0.0), p.at(c.0 * 1.02, c.1 * 1.02, -0.10), p.at(a.0 * 1.02, a.1 * 1.02, -0.10));
    }
    let t = 1.0 / 3.0;
    let f = 341.0 / 512.0;
    let i = 0.004;
    display(b, &p, -0.262, -0.035, 0.098, [i, i, t - i, f - i]);
    display(b, &p, 0.262, -0.035, 0.098, [t + i, i, 2.0 * t - i, f - i]);
    display(b, &p, 0.0, -0.170, 0.088, [2.0 * t + i, i, 1.0 - i, f - i]);
    // Under the head-up display: a keypad with a line of text.
    b.at(p.frame(0.0, 0.045, 0.0));
    b.ink(mat::PLASTIC, 0x232628);
    b.block(v3(0.0, 0.0, 0.014), v3(0.108, 0.078, 0.016), 0.004);
    b.ink(mat::SCREEN, 0xffffff);
    b.card(v3(-0.092, 0.040, 0.0306), v3(0.092, 0.040, 0.0306), v3(0.092, 0.069, 0.0306), v3(-0.092, 0.069, 0.0306), [0.0, 0.680, 0.36, 0.760]);
    for r in 0..4 {
        for c in 0..5 {
            let m = p.frame(-0.072 + 0.036 * c as f32, 0.066 - 0.0265 * r as f32 - 0.045 + 0.045, 0.030);
            key(b, &m, 0.0132, 0.0092, 0.005, if c == 4 { 0x4d5358 } else { 0x3a3e42 });
        }
    }
    for x in [-0.130f32, 0.130] {
        for y in [0.012f32, 0.080] {
            knob(b, &p.frame(x, y, 0.0), 0.0085, 0.017);
        }
    }
    for (k, u) in [-0.395f32, 0.395].iter().enumerate() {
        gauge(b, &p, *u, 0.120, 0.028, [0.40 + 0.165 * k as f32, 0.675, 0.56 + 0.165 * k as f32, 0.995]);
    }
    gauge(b, &p, -0.175, 0.128, 0.028, [0.73, 0.675, 0.89, 0.995]);
    // Warning lamps along the top.
    for k in 0..6 {
        let u = 0.155 + 0.030 * k as f32;
        let m = p.frame(u, 0.150, 0.0);
        b.at(m);
        b.ink(mat::PLASTIC, 0x141516);
        b.block(v3(0.0, 0.0, 0.003), v3(0.0135, 0.0095, 0.004), 0.001);
        b.ink(mat::LABEL, 0xffffff);
        b.card(v3(-0.0115, -0.0075, 0.0074), v3(0.0115, -0.0075, 0.0074), v3(0.0115, 0.0075, 0.0074), v3(-0.0115, 0.0075, 0.0074), [0.55 + 0.07 * k as f32, 0.945, 0.61 + 0.07 * k as f32, 0.995]);
    }
    for k in 0..9 {
        let u = -0.110 + 0.0275 * k as f32;
        toggle(b, &p.frame(u, 0.158, 0.0), k % 3 != 1, k == 0);
    }
    for k in 0..4 {
        toggle(b, &p.frame(-0.395, 0.045 - 0.040 * k as f32, 0.0), k % 2 == 0, k == 3);
        toggle(b, &p.frame(0.395, 0.045 - 0.040 * k as f32, 0.0), k % 2 == 1, false);
    }
    b.at(IDENT);
    // The shield over the board keeps the sun off it.
    b.ink(mat::CLOTH, 0x1a1b1c);
    let hood = |i: i32, j: i32| {
        let a = PI * i as f32 / 24.0;
        let t = j as f32 / 8.0;
        let w = mix(0.455, 0.405, t);
        let z = mix(-5.555, -6.12, t) - 0.035 * sin(a);
        let e = sill(plan(HORNET), max(z, -6.2));
        let y0 = mix(0.545, e.y - 0.01, t);
        v3(cos(a) * min(w, e.x + 0.02), y0 + (0.125 - 0.04 * t) * crate::gpu::gpu_pow(max(sin(a), 0.0), 0.45), z)
    };
    b.sheet(24, 8, true, hood, |_| (0.0, 0.0));
    b.sheet(24, 8, false, |i, j| hood(i, j) - v3(0.0, 0.012, 0.0), |_| (0.0, 0.0));
    for i in 0..24 {
        let (a, c) = (hood(i, 0), hood(i + 1, 0));
        b.flat(a, c, c - v3(0.0, 0.012, 0.0), a - v3(0.0, 0.012, 0.0));
    }
    // The body of the head-up display, with its lens and the arms that hold the glass.
    b.ink(mat::PLASTIC, 0x25282b);
    b.block(v3(0.0, 0.655, -5.690), v3(0.088, 0.045, 0.115), 0.010);
    b.ink(mat::PLASTIC, 0x111213);
    b.block(v3(0.0, 0.703, -5.675), v3(0.066, 0.005, 0.070), 0.004);
    b.ink(mat::METAL, 0x1a2230);
    b.block(v3(0.0, 0.7075, -5.675), v3(0.058, 0.0015, 0.060), 0.001);
    b.ink(mat::PLASTIC, 0x25282b);
    for s in [-1.0f32, 1.0] {
        b.plate(v3(0.091 * s, 0.745, -5.665), v3(0.0, 0.0, 1.0), UP, &[(0.05, -0.06), (0.030, 0.125), (0.018, 0.128), (-0.075, -0.045), (-0.07, -0.06)], 0.0028, 0.001);
    }
    // A tub of floor, walls and bulkhead.
    b.ink(mat::PLASTIC, 0x3b4044);
    b.block(v3(0.0, -0.20, -5.2), v3(0.47, 0.02, 1.0), 0.004);
    b.block(v3(0.0, 0.18, -4.28), v3(0.47, 0.42, 0.02), 0.004);
    for s in [-1.0f32, 1.0] {
        let wall = |i: i32, j: i32| {
            let z = -6.25 + 2.0 * i as f32 / 20.0;
            let e = sill(plan(HORNET), z);
            let t = j as f32 / 6.0;
            v3(s * mix(e.x - 0.012, min(e.x + 0.0, 0.47), t), mix(e.y - 0.004, -0.20, t), z)
        };
        b.sheet(20, 6, s > 0.0, wall, |_| (0.0, 0.0));
    }
    // Consoles to both sides, printed, with rows of switches and knobs.
    for (n, s) in [-1.0f32, 1.0].iter().enumerate() {
        let top = 0.205;
        let (x0, x1) = (0.225, 0.440);
        b.at(IDENT);
        b.ink(mat::PLASTIC, 0x4a5054);
        b.block(v3(s * 0.335, 0.0, -4.93), v3(0.112, top - 0.004, 0.62), 0.006);
        b.ink(mat::LABEL, 0xffffff);
        let (a, c) = if *s < 0.0 { (-x1, -x0) } else { (x0, x1) };
        let u0 = 0.02 + 0.49 * n as f32;
        // Its length runs across the picture.
        let q = |x: f32, z: f32| corner(v3(x, top, z), UP, u0 + (z + 5.54) / 1.20 * 0.47, 0.700 + (c - x) / (c - a) * 0.10);
        b.quad(q(a, -4.34), q(c, -4.34), q(c, -5.54), q(a, -5.54));
        for k in 0..6 {
            for r in 0..3 {
                let h = hash2(k * 7 + n as i32 * 91, r * 13 + 5);
                let x = s * (0.262 + 0.070 * r as f32);
                let z = -5.46 + 0.19 * k as f32;
                // Room for the grip and the lever.
                if n == 1 && k < 3 && r < 3 || n == 0 && k > 0 && k < 4 && r > 0 {
                    continue;
                }
                let m = M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(x, top, z) };
                match h % 4 {
                    0 => knob(b, &m, 0.0125, 0.017),
                    1 => {
                        toggle(b, &m.moved(v3(-0.014, 0.0, 0.0)), h & 64 != 0, false);
                        toggle(b, &m.moved(v3(0.014, 0.0, 0.0)), h & 128 != 0, h & 256 != 0);
                    }
                    2 => {
                        for q in 0..3 {
                            key(b, &m.moved(v3(-0.018 + 0.018 * q as f32, 0.0, 0.0)), 0.0075, 0.0075, 0.007, if h >> q & 1 == 0 { 0x2a2d30 } else { 0x596066 });
                        }
                    }
                    _ => knob(b, &m, 0.009, 0.020),
                }
            }
        }
        b.at(IDENT);
    }
    // The stand of the side stick and its arm rest.
    b.ink(mat::PLASTIC, 0x2a2d30);
    b.block(v3(STICK_AT.x, 0.225, STICK_AT.z), v3(0.050, 0.030, 0.060), 0.010);
    b.ink(mat::RUBBER, 0x141415);
    b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(STICK_AT.x, 0.252, STICK_AT.z) });
    b.lathe(&[(0.038, 0.0), (0.034, 0.008), (0.036, 0.013), (0.029, 0.021), (0.031, 0.026), (0.022, 0.034), (0.0, 0.036)], 20, false);
    b.at(IDENT);
    b.ink(mat::CLOTH, 0x26292b);
    b.block(v3(0.330, 0.250, -4.80), v3(0.060, 0.022, 0.16), 0.016);
    // Mirrors on the pilot's side of the bow. Each follows its curve, and is turned so that he sees what is behind.
    for (a, w, h) in [(0.5 * PI, 0.060f32, 0.0185f32), (0.5 * PI - 0.92, 0.052, 0.0175), (0.5 * PI + 0.92, 0.052, 0.0175)] {
        let c = bow(plan(HORNET), a);
        let along = (bow(plan(HORNET), a - 0.05) - bow(plan(HORNET), a + 0.05)).norm();
        // Into the arch, square to the bow.
        let inward = v3(along.y, -along.x, 0.0).norm();
        let inward = if inward.y > 0.0 { -inward } else { inward };
        let at = c + inward * (BOW * 0.55 + h) + v3(0.0, 0.0, BOW + 0.010);
        let n = ((EYE - at).norm() + v3(c.x * 0.62, 0.115, 1.0).norm()).norm();
        let x = (along - n * along.dot(n)).norm();
        let m = M34 { x, y: n.cross(x), z: n, t: at };
        b.at(m);
        // A shell with round corners, and the glass set into it.
        b.ink(mat::PLASTIC, 0x1b1d1f);
        b.plate(v3(0.0, 0.0, -0.0065), v3(1.0, 0.0, 0.0), UP, &pane(w + 0.0045, h + 0.0045, 0.012), 0.0065, 0.003);
        b.ink(mat::MIRROR, 0xffffff);
        // It bulges a little, which shows more than a flat one would.
        let rim = pane(w, h, 0.009);
        let glass = |q: (f32, f32)| corner(v3(q.0, q.1, 0.0012), v3(q.0 / w * 0.150, q.1 / w * 0.150, 1.0).norm(), 0.0, 0.0);
        for k in 0..rim.len() {
            b.tri(glass((0.0, 0.0)), glass(rim[k]), glass(rim[(k + 1) % rim.len()]));
        }
        b.at(IDENT);
        // Two short feet hold it to the bow.
        b.ink(mat::PLASTIC, 0x24272a);
        for s in [-0.5f32, 0.5] {
            let q = bow(plan(HORNET), a - s * w / 0.30);
            b.rod(m.point(v3(s * w, h * 0.3, -0.012)), q, 0.0075, 0.0095, 8);
        }
    }
    // The seat.
    b.at(IDENT);
    b.ink(mat::PLASTIC, 0x26292b);
    b.block(v3(0.0, 0.30, -4.42), v3(0.20, 0.46, 0.055), 0.020);
    b.block(v3(0.0, 0.80, -4.45), v3(0.155, 0.115, 0.070), 0.030);
    for s in [-1.0f32, 1.0] {
        b.block(v3(0.205 * s, 0.30, -4.50), v3(0.018, 0.42, 0.095), 0.010);
        b.ink(mat::METAL, 0x9a9da0);
        b.rod(v3(0.17 * s, 0.70, -4.36), v3(0.17 * s, 1.00, -4.33), 0.020, 0.020, 12);
        b.ink(mat::PLASTIC, 0x26292b);
    }
    b.ink(mat::CLOTH, 0x3e4433);
    b.block(v3(0.0, 0.055, -4.70), v3(0.19, 0.055, 0.24), 0.030);
    b.block(v3(0.0, 0.81, -4.525), v3(0.12, 0.085, 0.020), 0.015);
    b.ink(mat::PLASTIC, 0xd9b010);
    b.tube(&[(v3(-0.045, 0.10, -4.955), 0.008), (v3(-0.04, 0.165, -4.965), 0.008), (v3(0.0, 0.18, -4.967), 0.008), (v3(0.04, 0.165, -4.965), 0.008), (v3(0.045, 0.10, -4.955), 0.008)], 10);
    b.finish(s, TUB);

    // The stick with a hand on it, about its foot.
    b.begin();
    b.ink(mat::PLASTIC, 0x141517);
    b.tube(&[(v3(0.0, 0.025, 0.0), 0.014), (v3(0.0, 0.060, 0.0), 0.0165), (v3(0.0, 0.085, 0.004), 0.0195), (v3(0.0, 0.115, 0.002), 0.0175), (v3(0.0, 0.145, -0.004), 0.0190), (v3(0.0, 0.170, -0.010), 0.0235), (v3(0.0, 0.186, -0.012), 0.0190)], 16);
    b.ink(mat::PLASTIC, 0xa01a12);
    b.ball(v3(-0.010, 0.186, 0.006), v3(0.0055, 0.0050, 0.0055), 6);
    b.ink(mat::METAL, 0x6d7176);
    b.ball(v3(0.009, 0.190, 0.000), v3(0.0065, 0.0055, 0.0065), 6);
    b.at(M34 { t: v3(0.0, 0.118, 0.0), ..M34::pitch(-0.10) });
    hand(b, 1.0);
    b.finish(s, STICK);

    b.begin();
    b.ink(mat::METAL, 0x70757a);
    b.block(v3(0.0, 0.075, 0.0), v3(0.007, 0.080, 0.014), 0.003);
    b.ink(mat::PLASTIC, 0x17191b);
    b.block(v3(0.012, 0.160, -0.004), v3(0.026, 0.034, 0.030), 0.012);
    b.ink(mat::METAL, 0x6d7176);
    b.ball(v3(0.030, 0.178, -0.024), v3(0.006, 0.006, 0.006), 6);
    b.at(M34 { t: v3(0.010, 0.172, 0.004), ..M34::pitch(-0.55) });
    hand(b, -1.0);
    b.finish(s, LEVER);

    b.begin();
    b.ink(mat::HUD, 0xffffff);
    b.at(M34 { t: v3(0.0, 0.800, -5.640), ..M34::pitch(0.52) });
    b.plate(ZERO, v3(1.0, 0.0, 0.0), UP, &[(-0.086, -0.075), (0.086, -0.075), (0.086, 0.060), (0.066, 0.080), (-0.066, 0.080), (-0.086, 0.060)], 0.0022, 0.0008);
    b.finish(s, GLASS);

    b.begin();
    b.ink(mat::METAL, 0x595d61);
    b.block(v3(0.0, 0.09, 0.0), v3(0.050, 0.075, 0.008), 0.004);
    b.block(v3(0.0, -0.05, 0.0), v3(0.010, 0.080, 0.006), 0.002);
    b.ink(mat::RUBBER, 0x18191a);
    // A boot stands on it.
    b.ball(v3(0.0, 0.05, 0.075), v3(0.046, 0.060, 0.10), 10);
    b.ball(v3(0.0, 0.135, 0.045), v3(0.042, 0.075, 0.045), 10);
    b.finish(s, PEDAL);

    // The pilot, without his forearms.
    b.begin();
    b.ink(mat::CLOTH, 0x46503a);
    b.ball(v3(0.0, 0.36, -4.63), v3(0.20, 0.30, 0.13), 14);
    b.ball(v3(0.0, 0.60, -4.62), v3(0.23, 0.10, 0.11), 12);
    b.ink(mat::CLOTH, 0x353b2c);
    b.ball(v3(0.0, 0.43, -4.70), v3(0.15, 0.20, 0.10), 12);
    for s in [-1.0f32, 1.0] {
        b.ink(mat::CLOTH, 0x46503a);
        let elbow = if s > 0.0 { ELBOW_R } else { ELBOW_L };
        b.tube(&[(v3(0.21 * s, 0.62, -4.62), 0.070), (mix3(v3(0.24 * s, 0.60, -4.62), elbow, 0.5), 0.062), (elbow, 0.055)], 14);
        b.tube(&[(v3(0.10 * s, 0.13, -4.72), 0.092), (v3(0.135 * s, 0.185, -4.95), 0.088), (v3(0.155 * s, 0.225, -5.20), 0.076), (v3(0.150 * s, 0.200, -5.33), 0.070), (v3(0.142 * s, 0.09, -5.52), 0.064), (v3(0.135 * s, 0.03, -5.80), 0.052)], 16);
        b.ink(mat::CLOTH, 0xd8d2c0);
        b.block(v3(0.150 * s, 0.312, -5.12), v3(0.052, 0.0025, 0.075), 0.001);
        // Straps.
        b.ink(mat::CLOTH, 0x6d6a55);
        b.tube(&[(v3(0.10 * s, 0.66, -4.55), 0.016), (v3(0.085 * s, 0.62, -4.745), 0.016), (v3(0.05 * s, 0.40, -4.795), 0.016), (v3(0.03 * s, 0.22, -4.80), 0.016)], 8);
    }
    // Helmet, visor and mask.
    b.ink(mat::PLASTIC, 0xc9ccc8);
    b.ball(v3(0.0, 0.935, -4.845), v3(0.128, 0.150, 0.158), 20);
    b.ink(mat::METAL, 0x6b4a12);
    b.ball(v3(0.0, 0.925, -4.895), v3(0.118, 0.082, 0.128), 18);
    b.ink(mat::RUBBER, 0x26282a);
    b.ball(v3(0.0, 0.825, -4.975), v3(0.056, 0.062, 0.062), 12);
    b.tube(&[(v3(0.0, 0.80, -5.02), 0.021), (v3(0.03, 0.70, -5.00), 0.019), (v3(0.10, 0.56, -4.86), 0.018), (v3(0.17, 0.42, -4.74), 0.018)], 10);
    b.finish(s, PILOT);

    // Forearms, each from its elbow at the origin along minus z to the wrist.
    for (id, long) in [(ARM_R, 0.42f32), (ARM_L, 0.40)] {
        b.begin();
        sleeve(b, ZERO, v3(0.0, 0.0, -long + 0.045));
        b.finish(s, id);
    }
}
/// Where the forearm lies that leads from its elbow to a hand at `to`.
pub fn arm(right: bool, to: V3) -> M34 {
    let e = if right { ELBOW_R } else { ELBOW_L };
    let d = to - e;
    let mut m = M34::facing(d, UP);
    m.z = m.z * (d.len() / if right { 0.42 } else { 0.40 });
    m.t = e;
    m
}

//! The aircraft: bodies drawn through sections, wings from an airfoil, and every moving surface as a part of
//! its own that turns about its hinge. Metres; x to the right, y up, z to the tail.

use crate::hangar::*;
use crate::math::*;
use crate::mesh::*;

/// The meshes of one kind of aircraft follow each other in this order.
pub mod part {
    pub const BODY: usize = 0;
    pub const CANOPY: usize = 1;
    /// Leading edge flap, flap, aileron, tailplane and rudder; the right one, then the left one.
    pub const SLAT: usize = 2;
    pub const FLAP: usize = 4;
    pub const AILERON: usize = 6;
    pub const TAIL: usize = 8;
    pub const RUDDER: usize = 10;
    pub const BRAKE: usize = 12;
    pub const PETAL: usize = 13;
    pub const NOSE_GEAR: usize = 14;
    pub const MAIN_GEAR: usize = 15;
    pub const NOSE_DOOR: usize = 16;
    pub const MAIN_DOOR: usize = 17;
    /// The whole wing without its edges, where it swings.
    pub const PANEL: usize = 18;
    pub const COUNT: usize = 20;
}
/// As many types can be in the air at once: the player's, the enemy's, the enemy's leaders', and those of seven friends.
pub const MOST: usize = 10;
/// Where the meshes of each begin, and that of a simple one of a single piece, for those far away.
pub const SLOTS: [usize; MOST] = [0, part::COUNT, 150, 176, 196, 216, 236, 256, 276, 296];
pub const SIMPLE: usize = 316;

/// A smooth line through points `(at, value)`.
pub fn curve(p: &[(f32, f32)], x: f32) -> f32 {
    let n = p.len();
    if x <= p[0].0 {
        return p[0].1;
    }
    if x >= p[n - 1].0 {
        return p[n - 1].1;
    }
    let mut k = 0;
    while x > p[k + 1].0 {
        k += 1;
    }
    let slope = |i: usize| {
        if i == 0 || i == n - 1 {
            let j = if i == 0 { 0 } else { n - 2 };
            return (p[j + 1].1 - p[j].1) / (p[j + 1].0 - p[j].0);
        }
        let a = (p[i].1 - p[i - 1].1) / (p[i].0 - p[i - 1].0);
        let b = (p[i + 1].1 - p[i].1) / (p[i + 1].0 - p[i].0);
        if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
    };
    let (a, b) = (p[k], p[k + 1]);
    let h = b.0 - a.0;
    let t = (x - a.0) / h;
    let (t2, t3) = (t * t, t * t * t);
    a.1 * (2.0 * t3 - 3.0 * t2 + 1.0) + b.1 * (3.0 * t2 - 2.0 * t3) + h * (slope(k) * (t3 - 2.0 * t2 + t) + slope(k + 1) * (t3 - t2))
}
fn power(x: f32, e: f32) -> f32 {
    crate::gpu::gpu_pow(max(x, 1e-6), e)
}

/// Half the thickness of an airfoil that is `t` thick, at `c` of its chord.
fn foil(c: f32, t: f32) -> f32 {
    let c = clamp(c, 0.0, 1.0);
    5.0 * t * (0.2969 * c.sqrt() + c * (-0.1260 + c * (-0.3516 + c * (0.2843 - c * 0.1021)))) + 0.0012
}
/// A wing between a root and a tip, both `(out, leading edge, trailing edge)`.
#[derive(Clone, Copy)]
pub struct Wing {
    pub a: (f32, f32, f32),
    pub b: (f32, f32, f32),
    pub thick: (f32, f32),
    pub y: f32,
    pub droop: f32,
}
impl Wing {
    /// The point at `x` out and `q` of the chord, on top for a positive `q` and below for a negative one.
    pub fn at(&self, x: f32, q: f32) -> V3 {
        let s = (x - self.a.0) / (self.b.0 - self.a.0);
        let (l, t) = (mix(self.a.1, self.b.1, s), mix(self.a.2, self.b.2, s));
        let c = abs(q);
        let h = foil(c, mix(self.thick.0, self.thick.1, clamp(s, 0.0, 1.0))) * (t - l);
        v3(x, self.y + self.droop * (x - self.a.0) + if q < 0.0 { -h } else { h }, l + (t - l) * c)
    }
    /// The middle line at `c` of the chord, where hinges lie.
    pub fn line(&self, x: f32, c: f32) -> V3 {
        (self.at(x, c) + self.at(x, -c)) * 0.5
    }
}
fn none(_: V3) -> (f32, f32) {
    (0.0, 0.0)
}
/// The stretch of a wing from `x0` to `x1` and from `c0` to `c1` of its chord, closed at its edges.
pub fn slab(b: &mut Bench, w: &Wing, x0: f32, x1: f32, c0: f32, c1: f32, nx: i32, nc: i32) {
    let x = |i: i32| x0 + (x1 - x0) * i as f32 / nx as f32;
    if c0 <= 0.0 {
        // Around the leading edge in one go, with more points where it bends most.
        let q = |j: i32| {
            let t = (j - nc) as f32 / nc as f32;
            t * abs(t) * c1
        };
        b.sheet(nx, nc * 2, true, |i, j| w.at(x(i), q(j)), none);
    } else {
        for s in [-1.0f32, 1.0] {
            b.sheet(nx, nc, s > 0.0, |i, j| w.at(x(i), s * (c0 + (c1 - c0) * j as f32 / nc as f32)), none);
        }
        for i in 0..nx {
            b.flat(w.at(x(i), c0), w.at(x(i + 1), c0), w.at(x(i + 1), -c0), w.at(x(i), -c0));
        }
    }
    for i in 0..nx {
        b.flat(w.at(x(i), -c1), w.at(x(i + 1), -c1), w.at(x(i + 1), c1), w.at(x(i), c1));
    }
    let n = nc * 2;
    for (e, s) in [(x0, -1.0f32), (x1, 1.0)] {
        for j in 0..n {
            let t = |j: i32| {
                let t = j as f32 / n as f32;
                c0 + (c1 - c0) * if c0 <= 0.0 { t * t } else { t }
            };
            let (p, q) = (t(j), t(j + 1));
            let nrm = v3(s, 0.0, 0.0);
            let k = |p: V3| corner(p, nrm, 0.0, 0.0);
            b.quad(k(w.at(e, p)), k(w.at(e, q)), k(w.at(e, -q)), k(w.at(e, -p)));
        }
    }
}

const SLAT_C: f32 = 0.15;
const FLAP_C: f32 = 0.74;
const GAP: f32 = 0.012;
pub fn main_wing(p: &Plan) -> Wing {
    Wing { a: p.root, b: p.tip, thick: p.thick, y: p.wy, droop: p.droop }
}
pub fn tail_wing(p: &Plan) -> Wing {
    Wing { a: p.troot, b: p.ttip, thick: (0.045, 0.030), y: p.ty, droop: p.tdroop }
}
/// The fin lies flat, and `fin_place` stands it up.
pub fn fin_wing(p: &Plan) -> Wing {
    Wing { a: (0.0, p.froot.0, p.froot.1), b: (p.fhigh, p.ftip.0, p.ftip.1), thick: (0.045, 0.030), y: 0.0, droop: 0.0 }
}
pub fn fin_place(p: &Plan) -> M34 {
    // What was out is up, leaning outwards.
    let mut m = M34::about(v3(0.0, 0.0, 1.0), 0.5 * PI - p.lean);
    m.t = v3(p.fx, p.fy, 0.0);
    m
}

/// A section of the body: `t` runs once around, from the right side over the top.
fn section(p: &Plan, z: f32, t: f32) -> V3 {
    let (c, s) = (cos(t), sin(t));
    let w = curve(p.wide, z);
    let h = if s >= 0.0 { curve(p.top, z) } else { curve(p.low, z) };
    let e = curve(p.form, z);
    let x = w * power(abs(c), e) * if c < 0.0 { -1.0 } else { 1.0 };
    let y = h * power(abs(s), e) * if s < 0.0 { -1.0 } else { 1.0 };
    v3(x, y + curve(p.mid, z), z)
}
/// The angle at which the body is as wide as the cockpit's edge.
fn edge(p: &Plan, z: f32) -> f32 {
    let k = clamp(curve(p.sill, z) / curve(p.wide, z), 0.03, 0.96);
    let c = power(k, 1.0 / curve(p.form, z));
    atan2(max(1.0 - c * c, 0.0).sqrt(), c)
}
/// The edge of the cockpit at `z`, on the right.
pub fn sill(p: &Plan, z: f32) -> V3 {
    section(p, z, edge(p, z))
}
fn hull(b: &mut Bench, p: &'static Plan, rows: (i32, i32, i32), round: (i32, i32)) {
    // The edge of the cockpit is where the pit expects it, however the rest is formed.
    let (z0, z1) = (p.wide[0].0, p.wide[p.wide.len() - 1].0);
    // Rows that fall on the ends of the cockpit.
    let (g0, g1) = p.glass;
    let (n0, n1, n2) = rows;
    let z = |i: i32| {
        if i <= n0 {
            let t = i as f32 / n0 as f32;
            z0 + (g0 - z0) * t * (0.35 + 0.65 * t)
        } else if i <= n0 + n1 {
            g0 + (g1 - g0) * (i - n0) as f32 / n1 as f32
        } else {
            g1 + (z1 - g1) * (i - n0 - n1) as f32 / n2 as f32
        }
    };
    let (over, round) = round;
    let point = |i: i32, j: i32| {
        let z = z(i.clamp(0, n0 + n1 + n2)) + (i - i.clamp(0, n0 + n1 + n2)) as f32 * 0.02;
        let e = edge(p, z);
        // The first steps go over the top from edge to edge, the others around below.
        let j = j.rem_euclid(over + round);
        let t = if j <= over { e + (PI - 2.0 * e) * j as f32 / over as f32 } else { PI - e + (PI + 2.0 * e) * (j - over) as f32 / round as f32 };
        section(p, z, t)
    };
    let all = n0 + n1 + n2;
    b.sheet(n0, over, false, point, none);
    b.sheet(n2, over, false, |i, j| point(i + n0 + n1, j), none);
    b.sheet(all, round, false, |i, j| point(i, j + over), none);
    if n1 < 30 {
        return;
    }
    // A rim around the cockpit.
    b.ink(mat::METAL, 0x3c4045);
    for s in [-1.0f32, 1.0] {
        let mut row = [(ZERO, 0.0f32); 31];
        for (i, q) in row.iter_mut().enumerate() {
            let e = sill(p, z(n0 + i as i32));
            *q = (v3(e.x * s, e.y + 0.004, e.z), 0.017);
        }
        b.tube(&row, 8);
    }
}

fn duct_point(p: &Plan, z: f32, t: f32, k: f32) -> V3 {
    let (c, s) = (cos(t), sin(t));
    let (z0, _) = p.duct;
    // Square with round corners in front, and round behind.
    let e = mix(p.mouth.0, 1.0, smooth(z0 + 1.9, z0 + 7.9, z));
    let (w, h) = (curve(p.duct_w, z) * k, curve(p.duct_h, z) * k);
    let x = w * power(abs(c), e) * if c < 0.0 { -1.0 } else { 1.0 };
    let y = h * power(abs(s), e) * if s < 0.0 { -1.0 } else { 1.0 };
    // The mouth is cut slanting, mostly with its upper lip ahead.
    let slant = (1.0 - smooth(z0, z0 + 2.4, z)) * (p.mouth.1 * y + p.mouth.2 * x);
    v3(curve(p.duct_x, z) + x, curve(p.duct_y, z) + y, z + slant)
}
fn ducts(b: &mut Bench, p: &'static Plan, skin: u32) {
    let (z0, z1) = p.duct;
    let sides = 32;
    b.twin = p.ducts == 2;
    b.ink(skin, 0x808890);
    let n = 26;
    b.sheet(n, sides, false, |i, j| duct_point(p, z0 + (z1 - z0) * i as f32 / n as f32, TAU * j as f32 / sides as f32, 1.0), none);
    // The lip, and the duct down to the first fan.
    b.ink(mat::METAL, 0x55595e);
    let lip = |i: i32, j: i32| {
        let a = PI * clamp(i as f32, -0.5, 4.5) / 4.0;
        duct_point(p, z0 - 0.045 * sin(a), TAU * j as f32 / sides as f32, 0.965 - 0.035 * -cos(a) - 0.0)
    };
    b.sheet(4, sides, true, lip, none);
    b.ink(mat::STONE, 0xb9bdc0);
    let deep = min(z0 + 3.0, z1 - 0.4);
    let duct = |i: i32, j: i32| {
        let t = i as f32 / 12.0;
        let mut q = duct_point(p, z0 + (deep - z0) * t, TAU * j as f32 / sides as f32, mix(0.93, 0.84, t));
        q.y += 0.12 * smooth(0.0, 1.0, t);
        q
    };
    b.sheet(12, sides, true, duct, none);
    b.ink(mat::METAL, 0x2a2c30);
    let c = v3(curve(p.duct_x, deep), curve(p.duct_y, deep) + 0.12, deep - 0.05);
    let k = min(min(curve(p.duct_w, deep), curve(p.duct_h, deep)) / 0.64, 1.0);
    b.at(M34::at(c).scaled(v3(k, k, 1.0)));
    for n in 0..24 {
        let m = M34::about(v3(0.0, 0.0, 1.0), TAU * n as f32 / 24.0);
        let q = |x: f32, y: f32, z: f32| m.dir(v3(x, y, z));
        b.flat(q(0.12, -0.035, 0.03), q(0.56, -0.07, 0.05), q(0.56, 0.05, -0.03), q(0.12, 0.03, -0.03));
    }
    b.lathe(&[(0.0, -0.22), (0.07, -0.17), (0.12, -0.05), (0.13, 0.05)], 20, false);
    b.ink(mat::RUBBER, 0x0a0a0b);
    b.lathe(&[(0.0, 0.08), (0.62, 0.08)], 24, true);
    b.at(IDENT);
    b.twin = false;
}
/// Half the width and the height of a flat nozzle's mouth.
pub const FLAT: (f32, f32) = (0.56, 0.38);
fn pipes(b: &mut Bench, p: &'static Plan, skin: u32) {
    b.twin = p.pipes == 2;
    let k = p.bore;
    b.at(M34::at(v3(p.pipe.0, p.pipe.1, p.pipe.2)).scaled(v3(k, k, 1.0)));
    if p.flat {
        let (w, h) = FLAT;
        // Four walls, the plate that glows at their end, and the shell around them.
        b.ink(mat::PIPE, 0x4a423c);
        for s in [-1.0f32, 1.0] {
            b.flat(v3(-w, h * s, -1.7), v3(w, h * s, -1.7), v3(w, h * s, 0.0), v3(-w, h * s, 0.0));
            b.flat(v3(w * s, -h, -1.7), v3(w * s, h, -1.7), v3(w * s, h, 0.0), v3(w * s, -h, 0.0));
        }
        b.flat(v3(-w, -h, -1.7), v3(w, -h, -1.7), v3(w, h, -1.7), v3(-w, h, -1.7));
        b.ink(skin, 0x808890);
        let (a, c) = (0.10, 0.08);
        let round = [(-w - a, -h - c), (w + a, -h - c), (w + a, h + c), (-w - a, h + c)];
        for i in 0..4 {
            let (q, r) = (round[i], round[(i + 1) % 4]);
            b.flat(v3(q.0, q.1, -2.4), v3(r.0, r.1, -2.4), v3(r.0, r.1, 0.03), v3(q.0, q.1, 0.03));
            let f = |v: (f32, f32)| (clamp(v.0, -w, w), clamp(v.1, -h, h));
            let (e, g) = (f(q), f(r));
            b.flat(v3(q.0, q.1, 0.03), v3(r.0, r.1, 0.03), v3(g.0, g.1, 0.0), v3(e.0, e.1, 0.0));
        }
    } else {
        // The jet pipe, seen from behind.
        b.ink(mat::PIPE, 0x4a423c);
        b.lathe(&[(0.0, -2.2), (0.16, -2.15), (0.20, -1.9), (0.50, -1.9), (0.51, -0.9), (0.50, 0.02)], 32, false);
        for r in [0.24f32, 0.38] {
            b.lathe(&[(r, -1.75), (r + 0.03, -1.70), (r + 0.03, -1.62), (r, -1.60)], 28, true);
        }
        b.ink(mat::METAL, 0x6a655f);
        b.lathe(&[(0.60, -0.02), (0.615, 0.03), (0.60, 0.10), (0.50, 0.02)], 32, false);
        if p.duct.1 < p.pipe.2 - 0.5 {
            // Nothing leads up to it from the front, so it has a shell of its own.
            b.ink(skin, 0x808890);
            b.lathe(&[(0.52, -1.5), (0.63, -0.9), (0.635, -0.3), (0.605, 0.0)], 32, false);
        }
    }
    b.at(IDENT);
    b.twin = false;
}
/// What a second pilot sits in.
fn rear_seat(b: &mut Bench) {
    b.ink(mat::PLASTIC, 0x33373a);
    b.block(v3(0.0, -0.18, -3.1), v3(0.44, 0.02, 1.15), 0.004);
    b.block(v3(0.0, 0.20, -1.92), v3(0.40, 0.40, 0.02), 0.004);
    b.block(v3(0.0, 0.40, -4.05), v3(0.36, 0.22, 0.10), 0.03);
    b.ink(mat::CLOTH, 0x2c3032);
    b.block(v3(0.0, 0.10, -2.95), v3(0.24, 0.07, 0.26), 0.03);
    b.block(v3(0.0, 0.48, -2.52), v3(0.23, 0.42, 0.07), 0.03);
    b.ink(mat::PLASTIC, 0x1d1f21);
    b.block(v3(0.0, 0.97, -2.50), v3(0.15, 0.10, 0.07), 0.03);
}

/// The glass over the cockpit: `a` leads from the right edge over the top to the left one.
fn dome(p: &Plan, z: f32, a: f32, k: f32) -> V3 {
    let e = sill(p, z);
    let h = curve(p.dome, z) + 0.02;
    v3(e.x * cos(a) * k * (1.0 + 0.10 * sin(2.0 * a)), e.y + h * sin(a) * k, z)
}
/// The middle of the bow between windscreen and canopy, and how thick it is.
pub const BOW: f32 = 0.021;
pub fn bow(p: &Plan, a: f32) -> V3 {
    dome(p, p.bow + 0.10 * sin(a), a, 0.985)
}
fn canopy(b: &mut Bench, p: &'static Plan) {
    let (g0, g1) = p.glass;
    let (n, m) = (36, 20);
    let row = |i: i32| g0 + 0.01 + (g1 - g0 - 0.02) * i as f32 / n as f32;
    b.ink(mat::GLASS, 0xd8e2e6);
    b.sheet(n, m, false, |i, j| dome(p, row(i), PI * j as f32 / m as f32, 1.0), none);
    // The bow between windscreen and canopy, and the frame at the back.
    b.ink(mat::PLASTIC, 0x24272a);
    for (z, r, lean) in [(p.bow, BOW, 0.10f32), (g1 - 0.42, 0.024, -0.02)] {
        let mut row = [(ZERO, r); 49];
        for (i, q) in row.iter_mut().enumerate() {
            let a = PI * i as f32 / 48.0;
            let c = dome(p, z + lean * sin(a), a, 0.985);
            *q = (c, r);
        }
        b.tube(&row, 10);
    }
}

fn gear(b: &mut Bench, nose: bool) {
    let long = if nose { 1.55 } else { 1.45 };
    b.ink(mat::PAINT, 0xe4e6e6);
    b.ink(mat::PLASTIC, 0xd9dcdc);
    b.rod(ZERO, v3(0.0, -long * 0.6, 0.05), 0.065, 0.065, 14);
    b.rod(v3(0.0, -0.25, -0.02), v3(0.0, -0.05, if nose { 0.9 } else { -0.8 }), 0.032, 0.032, 10);
    b.ink(mat::METAL, 0xd0d2d4);
    b.rod(v3(0.0, -long * 0.6, 0.05), v3(0.0, -long, 0.07), 0.042, 0.042, 14);
    b.rod(v3(-0.16, -long, 0.07), v3(0.16, -long, 0.07), 0.035, 0.035, 10);
    let (r, w) = if nose { (0.29, 0.085) } else { (0.40, 0.13) };
    for s in if nose { [-0.14f32, 0.14] } else { [0.14, 0.14] } {
        let mut m = M34::about(UP, 0.5 * PI);
        m.t = v3(s, -long, 0.07);
        b.at(m);
        b.ink(mat::RUBBER, 0x151516);
        b.lathe(&[(r * 0.6, -w), (r * 0.9, -w), (r, -w * 0.6), (r, w * 0.6), (r * 0.9, w), (r * 0.6, w)], 28, false);
        b.ink(mat::METAL, 0xc4c7c9);
        b.lathe(&[(0.0, -w * 0.5), (r * 0.35, -w * 0.6), (r * 0.6, -w), (r * 0.6, w), (r * 0.35, w * 0.6), (0.0, w * 0.5)], 24, true);
        b.at(IDENT);
        if !nose {
            break;
        }
    }
    if nose {
        b.ink(mat::LAMP, 0xfff4e0);
        b.ball(v3(0.0, -0.62, -0.10), v3(0.07, 0.07, 0.04), 8);
    }
}

/// The wing between its moving edges, and what of those edges stays with it.
fn wing_box(b: &mut Bench, p: &Plan, w: &Wing) {
    slab(b, w, p.root.0 - 0.25, p.tip.0, SLAT_C + 0.003, FLAP_C, 22, 12);
    slab(b, w, p.root.0 - 0.25, p.root.0 + 0.10, 0.0, SLAT_C + 0.003, 2, 8);
    slab(b, w, p.root.0 - 0.25, p.root.0 + 0.10, FLAP_C, 1.0, 2, 6);
    slab(b, w, p.flap.1 + GAP, p.tip.0, FLAP_C, 1.0, 3, 6);
}
/// Red to the left and green to the right.
fn lamps(b: &mut Bench, p: &Plan, w: &Wing) {
    let e = w.line(p.tip.0, 0.12);
    for (x, c) in [(1.0f32, 0x30ff70), (-1.0, 0xff3020)] {
        b.ink(mat::LAMP, c);
        b.ball(v3((e.x + 0.05) * x, e.y, e.z + 0.1), v3(0.045, 0.035, 0.11), 6);
    }
}
/// The whole aircraft in one piece with a tenth of the triangles, for those that are small in the picture.
pub fn simple(b: &mut Bench, s: &mut Shapes, p: &'static Plan, skin: u32, id: usize) {
    let (w, t, f) = (main_wing(p), tail_wing(p), fin_wing(p));
    b.begin();
    b.ink(skin, 0x808890);
    hull(b, p, (7, 8, 12), (4, 16));
    let (z0, z1) = p.duct;
    b.twin = p.ducts == 2;
    let (n, sides) = (8, 12);
    b.sheet(n, sides, false, |i, j| duct_point(p, z0 + (z1 - z0) * i as f32 / n as f32, TAU * j as f32 / sides as f32, 1.0), none);
    // The dark of the duct, a little inside its mouth.
    b.ink(mat::STONE, 0x2a2c2e);
    for j in 0..sides {
        let q = |j: i32| duct_point(p, z0 + 0.25, TAU * j as f32 / sides as f32, 0.97);
        let c = duct_point(p, z0 + 0.25, 0.0, 0.0);
        b.flat(c, c, q(j + 1), q(j));
        b.tri(corner(c, v3(0.0, 0.0, -1.0), 0.0, 0.0), corner(q(j), v3(0.0, 0.0, -1.0), 0.0, 0.0), corner(q(j + 1), v3(0.0, 0.0, -1.0), 0.0, 0.0));
    }
    b.twin = p.pipes == 2;
    let k = p.bore;
    b.at(M34::at(v3(p.pipe.0, p.pipe.1, p.pipe.2)).scaled(v3(k, k, 1.0)));
    b.ink(skin, 0x808890);
    if p.flat {
        let (x, y) = (FLAT.0 + 0.10, FLAT.1 + 0.08);
        for q in [-1.0f32, 1.0] {
            b.flat(v3(-x, y * q, -2.4), v3(x, y * q, -2.4), v3(x, y * q, 0.6), v3(-x, y * q, 0.6));
            b.flat(v3(x * q, -y, -2.4), v3(x * q, y, -2.4), v3(x * q, y, 0.6), v3(x * q, -y, 0.6));
        }
        b.ink(mat::PIPE, 0x4a423c);
        b.flat(v3(-x, -y, 0.1), v3(x, -y, 0.1), v3(x, y, 0.1), v3(-x, y, 0.1));
    } else {
        b.lathe(&[(0.52, -1.5), (0.63, -0.9), (0.605, 0.0)], 12, false);
        b.ink(mat::METAL, 0x4d4a47);
        b.lathe(&[(0.60, 0.0), (0.50, 0.85)], 12, false);
        b.ink(mat::PIPE, 0x4a423c);
        b.lathe(&[(0.0, 0.1), (0.57, 0.1)], 12, true);
    }
    b.at(IDENT);
    b.twin = true;
    b.ink(skin, 0x808890);
    slab(b, &w, p.root.0 - 0.25, p.tip.0, 0.0, 1.0, 5, 5);
    slab(b, &t, p.troot.0, p.ttip.0, 0.0, 1.0, 3, 4);
    let (x0, x1) = (p.glove[0].0, p.glove[p.glove.len() - 1].0);
    let end = mix(p.root.1, p.root.2, 0.62);
    b.sheet(5, 8, true, |i, j| {
        let x = x0 + (x1 - x0) * i as f32 / 5.0;
        let q = (j - 4) as f32 / 4.0;
        let c = q * q;
        let l = curve(p.glove, x);
        let h = mix(p.glove_h.0, p.glove_h.1, (x - x0) / (x1 - x0)) * min((c * 3.4).sqrt(), 1.0) * (1.0 - 0.55 * smooth(0.45, 1.0, c));
        v3(x, p.wy + 0.01 + if q < 0.0 { -h } else { h }, l + (end - l) * c)
    }, none);
    b.twin = p.fins == 2;
    b.at(fin_place(p));
    slab(b, &f, -0.12, p.fhigh, 0.0, 1.0, 3, 4);
    b.at(IDENT);
    b.twin = false;
    b.ink(mat::GLASS, 0xd8e2e6);
    let (g0, g1) = p.glass;
    b.sheet(9, 7, false, |i, j| dome(p, g0 + 0.01 + (g1 - g0 - 0.02) * i as f32 / 9.0, PI * j as f32 / 7.0, 1.0), none);
    // What sits under the glass.
    b.ink(mat::PLASTIC, 0x1d1f21);
    b.sheet(4, 4, false, |i, j| {
        let z = g0 + (g1 - g0) * i as f32 / 4.0;
        let e = sill(p, z);
        v3(e.x * (1.0 - 0.5 * j as f32), e.y - 0.02, z)
    }, none);
    b.finish(s, id);
}
pub fn build(b: &mut Bench, s: &mut Shapes, p: &'static Plan, skin: u32, first: usize) {
    let (w, t, f) = (main_wing(p), tail_wing(p), fin_wing(p));
    let up = fin_place(p);
    // The body with everything that does not move.
    b.begin();
    b.ink(skin, 0x808890);
    hull(b, p, (22, 30, 44), (12, 40));
    ducts(b, p, skin);
    pipes(b, p, skin);
    if p.seats == 2 {
        rear_seat(b);
    }
    let two = p.fins == 2;
    b.ink(skin, 0x808890);
    if p.swing == 0.0 {
        b.twin = true;
        wing_box(b, p, &w);
    }
    b.twin = true;
    // The strake from the cockpit to the wing.
    let (x0, x1) = (p.glove[0].0, p.glove[p.glove.len() - 1].0);
    let end = mix(p.root.1, p.root.2, 0.62);
    let strake = |x: f32, q: f32| {
        let l = curve(p.glove, x);
        let c = abs(q);
        let thick = mix(p.glove_h.0, p.glove_h.1, (x - x0) / (x1 - x0));
        let h = thick * min((c * 3.4).sqrt(), 1.0) * (1.0 - 0.55 * smooth(0.45, 1.0, c));
        v3(x, p.wy + 0.01 + if q < 0.0 { -h } else { h }, l + (end - l) * c)
    };
    let q = |j: i32| {
        let t = (j - 16) as f32 / 16.0;
        t * abs(t)
    };
    b.sheet(14, 32, true, |i, j| strake(x0 + (x1 - x0) * i as f32 / 14.0, q(j)), none);
    if p.boom.4 > 0.0 {
        let (x, y, z0, z1, r) = p.boom;
        b.at(M34::at(v3(x, y, 0.0)).scaled(v3(1.0, 0.82, 1.0)));
        b.lathe(&[(0.0, z0), (r * 0.75, z0 + 0.8), (r, z0 + 1.8), (r, z1 - 1.0), (r * 0.62, z1 - 0.1), (0.0, z1)], 18, false);
        b.at(IDENT);
    }
    if p.keel.4 > 0.0 {
        let (x, y, z0, z1, h, lean) = p.keel;
        let l = z1 - z0;
        b.at(M34 { t: v3(x, y, 0.0), ..M34::about(v3(0.0, 0.0, 1.0), lean) });
        b.plate(v3(0.0, 0.0, z0), v3(0.0, 0.0, 1.0), UP, &[(0.0, 0.10), (l * 0.42, -h), (l * 0.92, -h), (l, 0.10)], 0.035, 0.02);
        b.at(IDENT);
    }
    if p.tip_rail {
        // Rails at the wing tips.
        let e = w.line(p.tip.0, 0.5);
        b.at(M34::at(v3(p.tip.0 + 0.03, e.y, 0.0)));
        b.lathe(&[(0.0, p.tip.1 - 0.75), (0.045, p.tip.1 - 0.5), (0.06, p.tip.1 - 0.2), (0.06, p.tip.2 - 0.1), (0.03, p.tip.2 + 0.12)], 12, false);
    }
    // Fins, without their rudders.
    b.twin = two;
    b.at(up);
    slab(b, &f, -0.12, p.fhigh, 0.0, 0.68, 14, 16);
    slab(b, &f, -0.12, 0.22, 0.68, 1.0, 2, 5);
    slab(b, &f, p.fhigh * 0.86 + GAP, p.fhigh, 0.68, 1.0, 2, 5);
    if p.fin_pod {
        let e = f.line(p.fhigh, 0.55);
        b.ink(mat::METAL, 0x4e5358);
        b.at(up.moved(v3(p.fhigh + 0.02, 0.0, e.z)));
        b.lathe(&[(0.0, -0.95), (0.05, -0.75), (0.065, -0.2), (0.06, 0.6), (0.02, 0.85)], 12, false);
    }
    b.at(IDENT);
    if !two {
        // The foot of a single fin, which also holds the brake chute.
        b.ink(skin, 0x808890);
        b.at(M34::at(v3(0.0, p.fy - 0.04, 0.0)).scaled(v3(1.0, 1.0, 1.0)));
        let (z0, z1) = (p.froot.0 - 1.9, p.froot.1 + 0.55);
        b.lathe(&[(0.0, z0), (0.10, z0 + 1.0), (0.17, z0 + 2.4), (0.20, z1 - 0.6), (0.17, z1), (0.0, z1 + 0.02)], 16, false);
        b.at(IDENT);
    }
    // Pylons.
    b.twin = true;
    b.ink(skin, 0x808890);
    for x in p.pylons {
        let c = w.line(*x, 0.38);
        b.plate(v3(*x, c.y - 0.20, c.z), v3(0.0, 0.0, 1.0), UP, &[(-1.05, 0.22), (-0.75, -0.16), (0.85, -0.16), (1.15, 0.22)], 0.05, 0.02);
    }
    // Aerials, probes and a gun port.
    b.twin = false;
    let nose = section(p, p.wide[0].0, 0.0);
    if p.probe {
        b.ink(mat::METAL, 0x9a9ea2);
        b.rod(v3(0.0, nose.y, nose.z + 0.05), v3(0.0, nose.y - 0.01, nose.z - 0.55), 0.018, 0.006, 8);
        b.ink(skin, 0x808890);
        b.plate(v3(0.0, curve(p.top, p.brake + 2.3) + curve(p.mid, p.brake + 2.3) + 0.12, p.brake + 2.5), v3(0.0, 0.0, 1.0), UP, &[(-0.30, -0.14), (-0.02, 0.17), (0.18, 0.17), (0.28, -0.14)], 0.018, 0.006);
        b.plate(v3(0.0, -curve(p.low, -4.6) - 0.10, -4.4), v3(0.0, 0.0, 1.0), UP, &[(-0.25, 0.14), (0.02, -0.13), (0.18, -0.13), (0.24, 0.14)], 0.016, 0.006);
        let g = section(p, -3.4, 0.62);
        b.ink(mat::METAL, 0x25272a);
        b.rod(g + v3(0.0, 0.0, 0.25), g + v3(0.03, 0.02, -0.50), 0.075, 0.05, 14);
    }
    if p.ball {
        let e = section(p, -7.15, 0.5 * PI);
        b.ink(mat::MIRROR, 0x9fb4c0);
        b.ball(v3(0.24, e.y - 0.045, -7.10), v3(0.075, 0.085, 0.085), 10);
    }
    if p.swing == 0.0 {
        lamps(b, p, &w);
    }
    b.ink(mat::LAMP, 0xffffff);
    let last = p.wide[p.wide.len() - 1].0;
    if p.pipes == 2 {
        b.ball(v3(0.0, curve(p.mid, last), last), v3(0.05, 0.05, 0.05), 6);
    } else {
        b.ball(v3(0.0, p.fy, p.froot.1 + 0.60), v3(0.05, 0.05, 0.05), 6);
    }
    b.finish(s, first + part::BODY);
    // Of wings that swing nothing stays with the body.
    for side in 0..2 {
        b.root[first + part::PANEL + side] = 0;
        if p.swing > 0.0 {
            b.begin();
            b.ink(skin, 0x808890);
            b.at(if side == 0 { IDENT } else { M34 { x: v3(-1.0, 0.0, 0.0), ..IDENT } });
            wing_box(b, p, &w);
            let e = w.line(p.tip.0, 0.12);
            b.ink(mat::LAMP, if side == 0 { 0x30ff70 } else { 0xff3020 });
            b.ball(v3(e.x + 0.03, e.y, e.z + 0.1), v3(0.045, 0.035, 0.11), 6);
            b.finish(s, first + part::PANEL + side);
        }
    }

    b.begin();
    canopy(b, p);
    b.finish(s, first + part::CANOPY);

    // Everything on hinges.
    for side in 0..2 {
        let flip = if side == 0 { IDENT } else { M34 { x: v3(-1.0, 0.0, 0.0), ..IDENT } };
        let mut one = |b: &mut Bench, k: usize, w: &Wing, m: M34, at: [f32; 4], n: (i32, i32)| {
            b.begin();
            b.ink(skin, 0x808890);
            b.at(flip.then(&m));
            slab(b, w, at[0], at[1], at[2], at[3], n.0, n.1);
            b.finish(s, first + k + side);
        };
        one(b, part::SLAT, &w, IDENT, [p.root.0 + 0.10 + GAP, p.tip.0 - 0.05, 0.0, SLAT_C - 0.002], (18, 8));
        one(b, part::FLAP, &w, IDENT, [p.root.0 + 0.10 + GAP, p.flap.0, FLAP_C + 0.006, 1.0], (10, 8));
        one(b, part::AILERON, &w, IDENT, [p.flap.0 + GAP, p.flap.1, FLAP_C + 0.006, 1.0], (10, 8));
        one(b, part::TAIL, &t, IDENT, [p.troot.0, p.ttip.0, 0.0, 1.0], (12, 16));
        if two || side == 0 {
            one(b, part::RUDDER, &f, up, [0.22 + GAP, p.fhigh * 0.86, 0.686, 1.0], (10, 7));
        } else {
            b.root[first + part::RUDDER + 1] = 0;
        }
    }

    b.begin();
    b.ink(skin, 0x808890);
    let z0 = p.brake;
    b.sheet(10, 10, false, |i, j| {
        let z = z0 + 2.3 * i as f32 / 10.0;
        let q = section(p, z, 0.5 * PI + (j - 5) as f32 * 0.115);
        q + v3(0.0, 0.012, 0.0)
    }, none);
    b.ink(mat::METAL, 0xa8a49a);
    b.sheet(10, 10, true, |i, j| {
        let z = z0 + 2.3 * i as f32 / 10.0;
        let q = section(p, z, 0.5 * PI + (j - 5) as f32 * 0.115);
        q - v3(0.0, 0.03, 0.0)
    }, none);
    b.finish(s, first + part::BRAKE);

    // One petal of a nozzle, hinged at its front edge, which lies at the origin; out is y.
    b.begin();
    if p.flat {
        let w = FLAT.0;
        b.ink(mat::METAL, 0x6d6a66);
        b.plate(v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), &[(-w - 0.08, 0.0), (w + 0.08, 0.0), (w + 0.02, 0.62), (0.0, 1.05), (-w - 0.02, 0.62)], 0.035, 0.015);
        b.ink(mat::PIPE, 0x3a3029);
        b.flat(v3(-w, -0.04, 0.0), v3(w, -0.04, 0.0), v3(w * 0.96, -0.04, 0.60), v3(-w * 0.96, -0.04, 0.60));
    } else {
        let half = PI / 12.0 * 1.04;
        for (r, c, flip, m) in [(0.0f32, 0x4d4a47, false, mat::METAL), (-0.028, 0x3a3029, true, mat::PIPE)] {
            b.ink(m, c);
            b.sheet(8, 4, flip, |i, j| {
                let z = 0.98 * i as f32 / 8.0;
                let a = half * (j - 2) as f32 / 2.0 * (1.0 - 0.16 * z);
                let k = 0.60 + r + 0.012 * sin(PI * z);
                v3(sin(a) * k, cos(a) * k - 0.60, z)
            }, none);
        }
        b.ink(mat::METAL, 0x35322f);
        b.block(v3(0.0, 0.012, 0.42), v3(0.020, 0.012, 0.40), 0.005);
    }
    b.finish(s, first + part::PETAL);

    for k in 0..2 {
        b.begin();
        gear(b, k == 0);
        b.finish(s, first + part::NOSE_GEAR + k);
    }
    for k in 0..2 {
        b.begin();
        b.ink(skin, 0xc8ccd0);
        let (w, l) = if k == 0 { (0.24, 0.80) } else { (0.34, 0.85) };
        b.block(v3(w, 0.0, 0.0), v3(w, 0.012, l), 0.006);
        b.finish(s, first + part::NOSE_DOOR + k);
    }
}

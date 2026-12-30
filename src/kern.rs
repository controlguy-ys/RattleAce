//! The picture, by following rays. Each function here runs on the graphics card, once for every point.

use crate::World;
use crate::air;
use crate::cloud;
use crate::frame::*;
use crate::gpu::*;
use crate::land;
use crate::leaves::*;
use crate::math::*;
use crate::mesh::*;
use crate::rays::*;
use crate::sea;
use crate::shade::*;

/// The most points that rays are followed for, and that a finished picture has.
pub const IN: usize = 1_480_000;
pub const OUT: usize = 2_400_000;
pub const SW: u32 = 192;
pub const SH: u32 = 128;
pub const EW: u32 = 512;
pub const EH: u32 = 128;
pub const AW: u32 = 48;
pub const AH: u32 = 27;
pub const AD: u32 = 24;
const AIR_FAR: f32 = 64000.0;

pub const VOID: u32 = 0;
pub const LAND: u32 = 1;
pub const SEA: u32 = 2;
pub const THING: u32 = 3;

#[repr(C, align(16))]
pub struct Pix {
    /// Exposure and what the eye has got used to, which stays from picture to picture.
    pub state: [f32; 16],
    /// Distance; normal; color with roughness; kind, metal, openness and own light.
    pub seen: [[u32; 4]; IN],
    /// Glass in front: distance, normal.
    pub glass: [[u32; 2]; IN],
    /// Where each point was in the last picture, in points.
    pub move_: [u32; IN],
    pub sun: [u32; IN],
    /// Light from all around in the first two numbers and mirrored light in the others.
    pub raw: [[u32; 4]; IN],
    pub past: [[[u32; 4]; IN]; 2],
    pub calm: [[[u32; 4]; IN]; 2],
    /// Distance and normal of the last pictures.
    pub was: [[[u32; 2]; IN]; 2],
    pub color: [[u32; 2]; IN],
    pub cloud: [[u32; 4]; IN / 4 + 4096],
    pub drift: [[[u32; 4]; IN / 4 + 4096]; 2],
    pub sky: [[u32; 2]; (SW * SH) as usize],
    pub env: [[u32; 2]; (EW * EH) as usize],
    pub air: [[u32; 4]; (AW * AH * AD) as usize],
    pub whole: [[[u32; 2]; OUT]; 2],
    pub halo: [[u32; 2]; OUT / 2],
    pub show: [u32; OUT],
    /// The sea: its waves on the way to being summed, and its slopes at the four corners of each cell.
    pub swell: [[[f32; 2]; crate::sea::M * crate::sea::M * 3]; 2],
    pub slope: [[u32; 2]; crate::sea::M * crate::sea::M * 3],
    pub flock: crate::flock::Flock,
}

// ---------------------------------------------------------------- small things
#[inline(always)]
pub fn put(c: V3, a: f32) -> [u32; 2] {
    [gpu_half(min(c.x, 30000.0), min(c.y, 30000.0)), gpu_half(min(c.z, 30000.0), a)]
}
#[inline(always)]
pub fn get(q: [u32; 2]) -> (V3, f32) {
    (v3(gpu_half_a(q[0]), gpu_half_b(q[0]), gpu_half_a(q[1])), gpu_half_b(q[1]))
}
#[inline(always)]
pub fn fl(x: u32) -> f32 {
    x as i32 as f32
}
#[inline(always)]
pub fn luma(c: V3) -> f32 {
    c.x * 0.2126 + c.y * 0.7152 + c.z * 0.0722
}
/// Two numbers for a point, spread well over neighbors and over time.
#[inline(always)]
pub fn dice(x: u32, y: u32, count: u32, salt: u32) -> (f32, f32) {
    let a = 52.9829189 * fract(0.06711056 * fl(x) + 0.00583715 * fl(y) + fl(salt) * 0.173);
    let b = 52.9829189 * fract(0.00583715 * fl(x + 47) + 0.06711056 * fl(y + 17) + fl(salt) * 0.317);
    let c = fl(count & 63);
    (fract(fract(a) + c * 0.7548777), fract(fract(b) + c * 0.5698403))
}
#[inline(always)]
pub fn across(n: V3) -> (V3, V3) {
    let s = if n.z >= 0.0 { 1.0 } else { -1.0 };
    let a = -1.0 / (s + n.z);
    let b = n.x * n.y * a;
    (v3(1.0 + s * n.x * n.x * a, s * b, -s * n.x), v3(b, s + n.y * n.y * a, -n.y))
}
#[inline(always)]
pub fn scatter(n: V3, q: (f32, f32)) -> V3 {
    let (u, v) = across(n);
    let (r, a) = (q.0.sqrt(), TAU * q.1);
    (u * (r * gpu_cos(a)) + v * (r * gpu_sin(a)) + n * max(1.0 - q.0, 0.0).sqrt()).norm()
}
#[inline(always)]
pub fn mirror(d: V3, n: V3) -> V3 {
    d - n * (2.0 * d.dot(n))
}
/// A normal of the small facets of a rough surface.
#[inline(always)]
pub fn facet(n: V3, rough: f32, q: (f32, f32)) -> V3 {
    let (u, v) = across(n);
    let a = rough * rough;
    let q0 = q.0 * 0.92;
    let c2 = (1.0 - q0) / (1.0 + (a * a - 1.0) * q0);
    let (c, s) = (c2.sqrt(), max(1.0 - c2, 0.0).sqrt());
    let t = TAU * q.1;
    (u * (s * gpu_cos(t)) + v * (s * gpu_sin(t)) + n * c).norm()
}
#[inline(always)]
pub fn fresnel(f0: V3, c: f32, rough: f32) -> V3 {
    let k = 1.0 - sat(c);
    let k = k * k * k * k * k;
    let g = 1.0 - rough;
    f0 + v3(max(g, f0.x) - f0.x, max(g, f0.y) - f0.y, max(g, f0.z) - f0.z) * k
}
/// The glint of the sun on a surface with a roughness of `a` (squared already).
#[inline(always)]
pub fn glint(n: V3, v: V3, l: V3, a: f32) -> f32 {
    let hv = (v + l).norm();
    let (nh, nl, nv) = (sat(n.dot(hv)), sat(n.dot(l)), max(abs(n.dot(v)), 0.02));
    let a2 = a * a;
    let k = nh * nh * (a2 - 1.0) + 1.0;
    let d = a2 / (PI * k * k + 1e-7);
    let g = 0.5 / (nl * (nv * nv * (1.0 - a2) + a2).sqrt() + nv * (nl * nl * (1.0 - a2) + a2).sqrt() + 1e-5);
    d * g * nl
}

/// The way from the eye through a point of the picture.
#[inline(always)]
pub fn ray(l: &Live, x: f32, y: f32) -> V3 {
    let (u, v) = (x / fl(l.w) * 2.0 - 1.0, 1.0 - y / fl(l.h) * 2.0);
    (l.cam.x * (u * l.wide) + l.cam.y * (v * l.tall) - l.cam.z).norm()
}
/// Where in the last picture something is that lay at `p` as its camera saw it. In points; far outside if behind.
#[inline(always)]
pub fn before(l: &Live, p: V3) -> (f32, f32) {
    let z = -l.was.z.dot(p);
    if z < 1e-3 {
        return (-9999.0, -9999.0);
    }
    let (u, v) = (l.was.x.dot(p) / (z * l.was_wide), l.was.y.dot(p) / (z * l.was_tall));
    ((u * 0.5 + 0.5) * fl(l.w), (0.5 - v * 0.5) * fl(l.h))
}

// ---------------------------------------------------------------- the sky
/// The table of the sky is finest around the sun and at the horizon.
#[inline(always)]
fn sky_way(l: &Live, x: f32, y: f32) -> V3 {
    let a = PI * (x / fl(SW - 1)) * (x / fl(SW - 1));
    let e = y / fl(SH - 1) * 2.0 - 1.0;
    let e = e * abs(e) * 0.5 * PI;
    let s = v3(l.sun.x, 0.0, l.sun.z).norm();
    let t = v3(-s.z, 0.0, s.x);
    (s * (gpu_cos(a) * gpu_cos(e)) + t * (gpu_sin(a) * gpu_cos(e)) + UP * gpu_sin(e)).norm()
}
pub fn sky(w: &World, p: &mut Pix, x: u32, y: u32) {
    if x >= SW || y >= SH || (w.live.mode & 1 == 0 && (x + w.live.count) & 7 != 0) {
        return;
    }
    let l = &w.live;
    let r = air::GROUND + max(l.cam.t.y, 2.0) * 0.001;
    let d = sky_way(l, fl(x), fl(y));
    let far = air::extent(r, d.y);
    let (c, _) = air::along(&w.tables, r, d, l.sun, far, 24 + l.n4 * 2, l.haze, 0.35, |_| 1.0);
    p.sky[(y * SW + x) as usize] = put(c, 1.0);
}
#[inline(always)]
pub fn heaven(l: &Live, p: &Pix, d: V3) -> V3 {
    let e = gpu_atan2(d.y, max(d.x * d.x + d.z * d.z, 1e-9).sqrt());
    let s = v3(l.sun.x, 0.0, l.sun.z).norm();
    let a = abs(gpu_atan2(d.z * s.x - d.x * s.z, d.x * s.x + d.z * s.z));
    let x = (a / PI).sqrt() * fl(SW - 1);
    let k = (abs(e) / (0.5 * PI)).sqrt();
    let y = (if e < 0.0 { 0.5 - 0.5 * k } else { 0.5 + 0.5 * k }) * fl(SH - 1);
    let (i, j) = (clamp(x.floor(), 0.0, fl(SW - 2)), clamp(y.floor(), 0.0, fl(SH - 2)));
    let q = j as i32 as u32 * SW + i as i32 as u32;
    let (u, v) = (x - i, y - j);
    let at = |k: u32| get(p.sky[k as usize]).0;
    mix3(mix3(at(q), at(q + 1), u), mix3(at(q + SW), at(q + SW + 1), u), v)
}
/// Everything far away in one picture, for mirrors and for the light from all around: sky, clouds, sea and land.
pub fn env(w: &World, p: &mut Pix, x: u32, y: u32) {
    if x >= EW || y >= EH || (w.live.mode & 1 == 0 && (x * 5 + y * 3 + w.live.count) & 15 != 0) {
        return;
    }
    let l = &w.live;
    let a = TAU * (fl(x) + 0.5) / fl(EW);
    let e = (fl(y) + 0.5) / fl(EH) * 2.0 - 1.0;
    let e = e * abs(e) * 0.5 * PI;
    let d = v3(gpu_cos(a) * gpu_cos(e), gpu_sin(e), gpu_sin(a) * gpu_cos(e));
    let mut c = heaven(l, p, d);
    let far = land::sea_at(l.cam.t.y, d, 60000.0);
    if far < 60000.0 {
        // Below lies something as bright as woods and water are on average.
        let at = l.cam.t + d * far;
        let c0 = l.cam.t.x * l.cam.t.x + l.cam.t.z * l.cam.t.z;
        let earth = if c0 < 3.4e8 { v3(0.075, 0.085, 0.045) } else { v3(0.012, 0.030, 0.042) };
        let g = earth * (l.sunny * (l.sun.y * cloud::overcast(w, at) / PI) + l.sky_up * 0.8);
        c = mix3(c, g + c * 0.2, gpu_exp(-far * (1.0 / 16000.0)));
    } else {
        c = mix3(c, l.sunny * 0.19 + l.sky_up * 0.35, cloud::veil(w, d));
    }
    let (g, left, _) = cloud::follow(w, d, far, 0.5, l.n16 * 3);
    p.env[(y * EW + x) as usize] = put(c * left + g, 1.0);
}
#[inline(always)]
pub fn around(p: &Pix, d: V3) -> V3 {
    let e = gpu_atan2(d.y, max(d.x * d.x + d.z * d.z, 1e-9).sqrt());
    let a = gpu_atan2(d.z, d.x);
    let x = fract(a / TAU + 1.0) * fl(EW) - 0.5;
    let k = (abs(e) / (0.5 * PI)).sqrt();
    let y = clamp((if e < 0.0 { 0.5 - 0.5 * k } else { 0.5 + 0.5 * k }) * fl(EH) - 0.5, 0.0, fl(EH) - 1.01);
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (i, j) = (i as i32 as u32 & (EW - 1), j as i32 as u32 * EW);
    let i1 = (i + 1) & (EW - 1);
    let at = |k: u32| get(p.env[k as usize]).0;
    mix3(mix3(at(j + i), at(j + i1), u), mix3(at(j + EW + i), at(j + EW + i1), u), v)
}
/// The air between the eye and what it sees, in boxes that grow with distance. Clouds cast their shafts into it.
pub fn haze(w: &World, p: &mut Pix, x: u32, y: u32) {
    if x >= AW || y >= AH {
        return;
    }
    let l = &w.live;
    let (u, v) = (fl(x) / fl(AW - 1) * 2.0 - 1.0, 1.0 - fl(y) / fl(AH - 1) * 2.0);
    let d = (l.cam.x * (u * l.wide) + l.cam.y * (v * l.tall) - l.cam.z).norm();
    let r = air::GROUND + max(l.cam.t.y, 1.0) * 0.001;
    let c = d.dot(l.sun);
    let (pr, pm) = (air::phase_air(c), air::phase_haze(c));
    let (mut light, mut left) = (ZERO, ONE);
    let mut k = 0;
    while k < l.n8 * 3 {
        let (a, b) = (fl(k) / fl(AD), fl(k + 1) / fl(AD));
        let (s0, s1) = (a * a * AIR_FAR, b * b * AIR_FAR);
        let s = (s0 + s1) * 0.5;
        let dt = (s1 - s0) * 0.001;
        let q = v3(d.x * s * 0.001, r + d.y * s * 0.001, d.z * s * 0.001);
        let ll = q.len();
        let hh = max(ll - air::GROUND, 0.0);
        let (ra, m, lost) = air::matter(hh, l.haze);
        let mu = q.dot(l.sun) / ll;
        let shade = cloud::overcast(w, l.cam.t + d * s);
        let glow = air::sunlight(&w.tables, ll, mu) * (ra * pr + v3(m, m, m) * pm) * (0.12 + 0.88 * shade) + air::again(&w.tables, hh, mu) * (ra + v3(m, m, m));
        let gone = v3(gpu_exp(-lost.x * dt), gpu_exp(-lost.y * dt), gpu_exp(-lost.z * dt));
        let part = v3((1.0 - gone.x) / max(lost.x, 1e-9), (1.0 - gone.y) / max(lost.y, 1e-9), (1.0 - gone.z) / max(lost.z, 1e-9));
        light = light + left * glow * part * air::SUN;
        left = left * gone;
        let a = put(light, left.x);
        p.air[((k * AH + y) * AW + x) as usize] = [a[0], a[1], gpu_half(left.y, left.z), 0];
        k += 1;
    }
}
/// The light of the air in front of a point of the picture that is `t` away, and what comes through.
#[inline(always)]
pub fn between(l: &Live, p: &Pix, x: f32, y: f32, t: f32) -> (V3, V3) {
    let k = (t / AIR_FAR).sqrt() * fl(AD) - 1.0;
    let near = sat(k + 1.0);
    let k = clamp(k, 0.0, fl(AD) - 1.01);
    let (u, v) = (clamp(x / fl(l.w), 0.0, 1.0) * fl(AW - 1), clamp(y / fl(l.h), 0.0, 1.0) * fl(AH - 1));
    let (i, j, m) = (min(u.floor(), fl(AW - 2)), min(v.floor(), fl(AH - 2)), k.floor());
    let (fu, fv, fk) = (u - i, v - j, k - m);
    let base = (m as i32 as u32 * AH + j as i32 as u32) * AW + i as i32 as u32;
    let (mut c, mut q) = (ZERO, ZERO);
    let mut n = 0u32;
    while n < 8 {
        let (a, b, e) = (n & 1, n >> 1 & 1, n >> 2);
        let s = (if a == 1 { fu } else { 1.0 - fu }) * (if b == 1 { fv } else { 1.0 - fv }) * if e == 1 { fk } else { 1.0 - fk };
        let g = p.air[(base + a + b * AW + e * AW * AH) as usize];
        let (z, r) = get([g[0], g[1]]);
        c = c + z * s;
        q = q + v3(r, gpu_half_a(g[2]), gpu_half_b(g[2])) * s;
        n += 1;
    }
    (c * near, mix3(ONE, q, near))
}

// ---------------------------------------------------------------- what the eye sees
pub fn see(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let d = ray(l, fl(x) + 0.5 + l.jx, fl(y) + 0.5 + l.jy);
    let fine = 2.0 * l.tall / fl(l.h);
    let hit = walk(&w.shapes, l, ZERO, d, 90000.0, false, flag::UNSEEN);
    let mut water = land::sea_at(l.cam.t.y, d, 90000.0);
    let mut high = 0.0;
    if water < 7000.0 && l.cam.t.y < 1500.0 {
        // Close by, the waves have a height. They get lower where the water is shallow.
        let (ax, az) = (l.cam.t.x + d.x * water, l.cam.t.z + d.z * water);
        let shoal = if max(abs(ax), abs(az)) < 24500.0 { smooth(-1.0, -26.0, land::height(&w.land, ax, az)) } else { 1.0 };
        high = l.sea_w.y * shoal * smooth(7000.0, 4500.0, water);
        if high > 0.12 && shoal > 0.9 {
            water = sea::meet(l, d, water, fine, dice(x, y, l.count, 7).0, l.sea_w.y);
        }
    }
    let near = min(hit.t, water);
    let mut earth = land::march(&w.land, l.cam.t, ZERO, d, 1.0, near, fine, false);
    let mut crown = Crown { t: earth, n: UP, lift: -1.0, part: 0.0, pick: 0 };
    if earth < near {
        crown = canopy(w, l.cam.t, d, earth, fine, dice(x, y, l.count, 3).0, l.mode & 2 != 0);
        earth = crown.t;
    }
    let mut t = near;
    let mut kind = if near >= 90000.0 { VOID } else if hit.t <= water { THING } else { SEA };
    if earth < near {
        t = earth;
        kind = LAND;
    }
    let q = d * t;
    // How it moved, for all that stands still.
    let mut then = q + l.step;
    if kind == THING {
        let o = &l.things[hit.id as usize];
        let a = &w.shapes.tris[hit.tri as usize];
        let z = a.p + a.e * hit.u + a.f * hit.v;
        let r = |r: [f32; 4]| r[0] * z.x + r[1] * z.y + r[2] * z.z + r[3];
        then = v3(r(o.was[0]), r(o.was[1]), r(o.was[2]));
    }
    let (px, py) = before(l, if kind == VOID { d } else { then });
    p.move_[i] = gpu_half(clamp(px - fl(x) - 0.5 - l.jx, -4000.0, 4000.0), clamp(py - fl(y) - 0.5 - l.jy, -4000.0, 4000.0));
    // What was met is noted where the light will be gathered later. Its colors are worked out by a kernel for each kind,
    // since a card takes very long to translate one that knows everything.
    p.raw[i] = [t.to_bits(), kind, hit.id, hit.tri];
    p.calm[0][i] = if kind == THING { [hit.u.to_bits(), hit.v.to_bits(), 0, 0] } else { [crown.pick, fold(crown.n), crown.lift.to_bits(), crown.part.to_bits()] };
    if kind == VOID || kind == SEA {
        let s = if kind == SEA { tide(w, p, d, t, fine, high) } else { BARE };
        leave(p, i, t, kind, &s);
    }
    let mut g = [0u32, 0u32];
    if hit.gid != NONE && hit.gt < t {
        // Only what glass is and how it faces matters.
        let o = &l.things[hit.gid as usize];
        let f = &w.shapes.faces[hit.gtri as usize];
        let c = 1.0 - hit.gu - hit.gv;
        let n = unfold(f.n[0]) * c + unfold(f.n[1]) * hit.gu + unfold(f.n[2]) * hit.gv;
        let n = v3(o.rx[0] * n.x + o.ry[0] * n.y + o.rz[0] * n.z, o.rx[1] * n.x + o.ry[1] * n.y + o.rz[1] * n.z, o.rx[2] * n.x + o.ry[2] * n.y + o.rz[2] * n.z).norm();
        g = [hit.gt.to_bits(), fold(if n.dot(d) > 0.0 { -n } else { n })];
    }
    p.glass[i] = g;
}
const BARE: Spot = Spot { n: UP, color: ZERO, rough: 1.0, metal: 0.0, glow: 0.0, open: 1.0 };
/// Notes what a point of the picture is like.
#[inline(always)]
pub fn leave(p: &mut Pix, i: usize, t: f32, kind: u32, s: &Spot) {
    let c = pack(v3(max(s.color.x, 0.0).sqrt(), max(s.color.y, 0.0).sqrt(), max(s.color.z, 0.0).sqrt()));
    p.seen[i] = [t.to_bits(), fold(s.n), c | ((sat(s.rough) * 255.0 + 0.5) as i32 as u32) << 24, kind | ((s.metal * 15.0 + 0.5) as i32 as u32) << 4 | ((sat(s.open) * 255.0) as i32 as u32) << 8 | gpu_half(s.glow, 0.0) << 16];
}
/// What things look like that the eye sees.
pub fn coat(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let q = p.raw[i];
    if q[1] != THING || q[2] & crate::flock::BIRD != 0 {
        return;
    }
    let (t, at) = (f32::from_bits(q[0]), p.calm[0][i]);
    let d = ray(l, fl(x) + 0.5 + l.jx, fl(y) + 0.5 + l.jy);
    let s = thing::<true>(w, q[2], q[3], f32::from_bits(at[0]), f32::from_bits(at[1]), d, t * 2.0 * l.tall / fl(l.h));
    leave(p, i, t, THING, &s);
}
/// What the land looks like.
pub fn earth(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let q = p.raw[i];
    if q[1] != LAND {
        return;
    }
    let (t, c) = (f32::from_bits(q[0]), p.calm[0][i]);
    let crown = Crown { t, n: unfold(c[1]), lift: f32::from_bits(c[2]), part: f32::from_bits(c[3]), pick: c[0] };
    let q = ray(l, fl(x) + 0.5 + l.jx, fl(y) + 0.5 + l.jy) * t;
    let s = ground(w, l.cam.t + v3(q.x, q.y + t * t * land::ROUND, q.z), t, t * 2.0 * l.tall / fl(l.h), &crown);
    leave(p, i, t, LAND, &s);
}
/// What the sea looks like `t` away along `d`, where its waves are `high`.
#[inline(always)]
fn tide(w: &World, p: &Pix, d: V3, t: f32, fine: f32, high: f32) -> Spot {
    let l = &w.live;
    let mut s = BARE;
    let at = l.cam.t + d * t;
    let size = t * fine / max(-d.y, 0.02);
    // Pushed about gently, so that the waves never line up again after a tile.
    let (wx, wz) = (at.x + 46.0 * gpu_sin(at.z * 0.0023 + 1.7 * gpu_sin(at.x * 0.0011)), at.z + 46.0 * gpu_sin(at.x * 0.0019 + 1.7 * gpu_sin(at.z * 0.0014 + 1.0)));
    let (sx, sz, rough) = sea::slope(&w.sea, p, wx, wz, min(size, 4000.0));
    // A long view over the water shows the sides of waves that face the eye.
    let gust = 0.42 + 0.55 * cloud::noise(w, at.x * (1.0 / 5200.0) + l.time * 0.0015, 0.4, at.z * (1.0 / 3700.0)).0;
    let (sx, sz, rough) = (sx * gust, sz * gust, rough * gust * gust);
    let (up, ex, ez) = if high > 0.0 { sea::swell(l, at.x, at.z, size) } else { (0.0, 0.0, 0.0) };
    let k = high / max(l.sea_w.y, 0.01);
    let (stir, wx, wz) = sea::wake(l, at.x, at.z, size);
    let (sx, sz) = (sx + ex * k + wx, sz + ez * k + wz);
    s.n = v3(-sx, 1.0, -sz).norm();
    s.rough = clamp((rough * 2.0).sqrt().sqrt() + 0.10 * l.wet, 0.05, 0.6);
    // Shallows shine through, and waves break on the shore.
    let bed = land::height(&w.land, at.x, at.z);
    let deep = max(-bed, 0.0);
    let inside = if max(abs(at.x), abs(at.z)) < 24500.0 { 1.0 } else { 0.0 };
    let (g1, g2) = cloud::noise(w, (at.x * 0.80 + at.z * 0.60) * (1.0 / 6700.0), 0.15, (at.z * 0.80 - at.x * 0.60) * (1.0 / 6700.0));
    let (a, b) = cloud::noise(w, (at.x * 0.95 - at.z * 0.31) * (1.0 / 1130.0) + g1, l.time * 0.004, (at.z * 0.95 + at.x * 0.31) * (1.0 / 1130.0));
    let (e, f) = cloud::noise(w, (at.x * 0.82 + at.z * 0.57) * (1.0 / 38.0) + g2 * 5.0, l.time * 0.03, (at.z * 0.82 - at.x * 0.57) * (1.0 / 64.0) + a * 1.7);
    let clear = gpu_exp(-deep * 0.16) * inside;
    s.color = mix3(v3(0.0045, 0.0175, 0.0245), v3(0.030, 0.115, 0.105), clear) * (0.70 + 0.35 * a + 0.35 * g1);
    let lap = smooth(5.0, 0.0, deep + (a - 0.5) * 7.0 + (e - 0.5) * 4.0) * inside * smooth(0.25, 0.55, f);
    let steep = (sx * sx + sz * sz).sqrt();
    let crest = smooth(0.97, 1.16, b * 0.36 + f * 0.46 + g1 * 0.16 + steep * 1.0) * l.sea_w.x * smooth(20.0, 1.5, size);
    // The tops of high waves break, and the wind draws their foam out.
    let top = smooth(0.35, 1.0, up * k / max(l.sea_w.y, 0.5)) * smooth(1.0, 3.5, l.sea_w.y);
    let torn = smooth(1.02 - 0.42 * top, 1.24 - 0.42 * top, e * 0.55 + f * 0.62) * top;
    let churn = smooth(1.05 - 0.85 * stir, 1.42 - 0.85 * stir, e * 0.60 + f * 0.62 + 0.10 * b) * smooth(0.0, 0.15, stir);
    // Light comes through where a wave is thin.
    s.color = s.color * (1.0 + 1.1 * smooth(0.2, 1.0, up * k / max(l.sea_w.y, 0.5)) * smooth(0.8, 3.0, l.sea_w.y));
    s.open = 1.0 - max(sat(max(max(lap, crest), torn)) * smooth(60.0, 6.0, size), sat(churn) * smooth(110.0, 15.0, size));
    s
}

/// A point of the picture as the first pass left it.
pub struct Seen {
    pub d: V3,
    pub t: f32,
    pub p: V3,
    pub n: V3,
    pub color: V3,
    pub rough: f32,
    pub metal: f32,
    pub open: f32,
    pub glow: f32,
    pub kind: u32,
}
#[inline(always)]
pub fn seen(w: &World, p: &Pix, x: u32, y: u32) -> Seen {
    let l = &w.live;
    let q = p.seen[(y * l.w + x) as usize];
    let d = ray(l, fl(x) + 0.5 + l.jx, fl(y) + 0.5 + l.jy);
    let t = f32::from_bits(q[0]);
    let c = unpack(q[2]);
    Seen { d, t, p: d * t, n: unfold(q[1]), color: c * c, rough: fl(q[2] >> 24) * (1.0 / 255.0), metal: fl(q[3] >> 4 & 15) * (1.0 / 15.0), open: fl(q[3] >> 8 & 255) * (1.0 / 255.0), glow: gpu_half_a(q[3] >> 16), kind: q[3] & 15 }
}

/// Whether the sun reaches each point.
pub fn sun(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let s = seen(w, p, x, y);
    let mut out = 0.0;
    if s.kind != VOID && (s.n.dot(l.sun) > 0.0 || s.kind == SEA) && l.sun.y > -0.02 {
        let q = dice(x, y, l.count, 1);
        let (u, v) = across(l.sun);
        let (r, a) = (q.0.sqrt() * 0.0052, TAU * q.1);
        let to = (l.sun + u * (r * gpu_cos(a)) + v * (r * gpu_sin(a))).norm();
        let o = s.p + s.n * (0.0015 + s.t * 0.00025);
        // Far away only the shadows of mountains and clouds are seen, and of towers near by.
        let far = if s.kind == THING { if s.t < 5000.0 { 9000.0 } else { 900.0 } } else { 700.0 };
        let mut free = true;
        if s.kind == THING || s.t < 12000.0 {
            free = walk(&w.shapes, l, o, to, far, true, flag::GHOST).id == NONE;
        }
        if free {
            let from = if s.kind == THING { 2.0 } else { 6.0 + s.t * 0.004 };
            let free = land::march(&w.land, l.cam.t, o + if s.kind == LAND { UP * (0.6 + s.t * 0.0012) } else { ZERO }, to, from, if s.t < 20000.0 { 30000.0 } else { 9000.0 }, if s.t < 9000.0 { 0.004 } else { 0.020 }, true);
            if free >= 9000.0 {
                out = cloud::overcast(w, l.cam.t + s.p);
            }
        }
    }
    p.sun[i] = gpu_half(out, 0.0);
}

/// Follows a ray to what it meets and gives the light from there. A second ray looks from there to the sun.
/// Both go through one walk, since a card translates every place where rays are walked anew.
#[inline(always)]
fn trace(w: &World, p: &Pix, o: V3, d: V3, far: f32, skip: u32, ground: bool, blur: f32) -> (V3, f32) {
    let l = &w.live;
    let (mut from, mut to, mut long) = (o, d, far);
    let mut s = Spot { n: UP, color: ZERO, rough: 1.0, metal: 0.0, glow: 0.0, open: 1.0 };
    let mut out = ZERO;
    let mut dist = far;
    let mut k = 0;
    while k < 2 {
        let hit = walk(&w.shapes, l, from, to, long, k == 1, skip);
        if k == 1 {
            if hit.id == NONE {
                out = out + s.color * l.sunny * (max(s.n.dot(l.sun), 0.0) * (1.0 / PI) * cloud::overcast(w, l.cam.t + from));
            }
            break;
        }
        if hit.id == NONE {
            out = around(p, d) * if ground { 1.0 } else { 1.0 - 0.97 * l.indoors };
            if ground && d.y < 0.35 {
                let water = land::sea_at(l.cam.t.y + o.y, d, 40000.0);
                let t = land::march(&w.land, l.cam.t, o, d, 4.0, water, 0.02, false);
                if t < water {
                    let at = l.cam.t + o + d * t;
                    let g = far_ground(w, at);
                    let c = g.color * (l.sunny * (max(g.n.dot(l.sun), 0.0) * (1.0 / PI)) + l.sky_up * 0.75);
                    out = mix3(out, c, gpu_exp(-t * (1.0 / 15000.0)));
                    dist = t;
                }
            }
            break;
        }
        s = thing::<false>(w, hit.id, hit.tri, hit.u, hit.v, d, hit.t * 0.004 + blur);
        dist = hit.t;
        // What a mirror shows of metal is mostly what lies around it.
        let sky = mix3(l.sky_low, l.sky_up, s.n.y * 0.5 + 0.5) * if l.mode & 4 != 0 && hit.t < 3.0 { 0.35 } else { 0.8 };
        // Signs shine on the walls around them more than they dazzle the eye.
        let lamp = s.glow * if ground { 1.0 } else { 1.0 + 5.0 * l.night };
        out = s.color * (sky + v3(lamp, lamp, lamp));
        if s.n.dot(l.sun) <= 0.0 {
            break;
        }
        from = o + d * hit.t + s.n * 0.003;
        to = l.sun;
        long = 60.0;
        k += 1;
    }
    (out, dist)
}

/// Points take turns at sending rays. Outside, two neighbors share one for soft light and each has its own for
/// mirrors; in the cockpit, where rays have most to do, four share a soft one and two a mirrored one.
#[inline(always)]
fn turn(l: &Live, x: u32, y: u32, wide: u32, high: u32) -> (u32, u32) {
    let k = l.count + if high == 1 { y } else { (x ^ y) & 1 };
    let (dx, dy) = if high == 1 { (k % wide, 0) } else { (k & 1, (k >> 1 ^ k) & 1) };
    (min(fl(x * wide + dx), fl(l.w - 1)) as i32 as u32, min(fl(y * high + dy), fl(l.h - 1)) as i32 as u32)
}
/// Whether two points show the same surface, so that one may take over what the other found.
#[inline(always)]
fn alike(p: &Pix, a: usize, b: usize) -> bool {
    let (q, e) = (p.seen[a], p.seen[b]);
    let t = f32::from_bits(q[0]);
    q[3] & 15 == e[3] & 15 && unfold(q[1]).dot(unfold(e[1])) > 0.8 && abs(f32::from_bits(e[0]) - t) < 0.05 * t + 0.02
}

/// Light that comes to a surface from all around.
pub fn soft(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    // One ray for four points: this light changes slowly from place to place, and older pictures fill it in.
    let high = 2;
    if x * 2 >= l.w || y * high >= l.h {
        return;
    }
    let (px, py) = turn(l, x, y, 2, high);
    let i = (py * l.w + px) as usize;
    let s = seen(w, p, px, py);
    let mut c = mix3(l.sky_low, l.sky_up, s.n.y * 0.5 + 0.5) * s.open;
    // What lies more than some kilometres away is small, and lit by the sky as well as anybody can tell.
    if s.kind == THING && s.metal < 0.99 && s.t < 2300.0 {
        let q = dice(px, py, l.count, 2);
        let d = scatter(s.n, q);
        let (g, _) = trace(w, p, s.p + s.n * (0.0015 + s.t * 0.0002), d, if s.t < 400.0 { 60.0 } else { 150.0 }, if l.mode & 4 != 0 && s.t < 2.4 { flag::GHOST | flag::SHELL } else { flag::GHOST }, false, if s.t < 60.0 { 0.0 } else { 2.5 });
        // A bright spark that one ray finds would flicker for long.
        c = g * min(1.0, 14.0 / (luma(g) + 1e-3));
    }
    let q = put(c, 1.0);
    let mut k = 0;
    while k < 2 * high {
        let (ex, ey) = (x * 2 + (k & 1), y * high + (k >> 1));
        k += 1;
        if ex >= l.w || ey >= l.h {
            continue;
        }
        let j = (ey * l.w + ex) as usize;
        let g = if j == i || alike(p, i, j) { q } else { put(mix3(l.sky_low, l.sky_up, unfold(p.seen[j][1]).y * 0.5 + 0.5) * if l.mode & 4 != 0 { 0.12 } else { 0.7 }, 0.0) };
        (p.raw[j][0], p.raw[j][1]) = (g[0], g[1]);
    }
}

/// Light that mirrors, glass and water throw back.
pub fn shine(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let pit = l.mode & 4 != 0;
    // One ray for two points, and in the cockpit for four.
    let (wide, high) = (2, if pit { 2 } else { 1 });
    if x * wide >= l.w || y * high >= l.h {
        return;
    }
    let (px, py) = turn(l, x, y, wide, high);
    let i = (py * l.w + px) as usize;
    let s = seen(w, p, px, py);
    let g = p.glass[i];
    let glass = g[0] != 0;
    let mut out = ZERO;
    let mut dist = 0.0;
    if glass || s.kind == THING || s.kind == SEA {
        let q = dice(px, py, l.count, 3);
        let (mut o, mut n) = (s.p, s.n);
        if glass {
            o = s.d * f32::from_bits(g[0]);
            n = unfold(g[1]);
        } else if s.kind == THING && s.rough > 0.03 {
            n = facet(s.n, s.rough, q);
        } else if s.kind == SEA {
            // Waves too small to see each mirror another part of the sky.
            n = facet(s.n, s.rough * 0.55, q);
        }
        let mut d = mirror(s.d, n);
        let base = if glass { n } else { s.n };
        if s.kind == SEA && !glass {
            // Waves never send light down.
            d.y = abs(d.y) + 0.015 + s.rough * 0.12;
            d = d.norm();
        } else if d.dot(base) < 0.0 {
            d = (d - base * (2.0 * d.dot(base))).norm();
        }
        if !glass && (s.kind == SEA && s.t > 16000.0 || s.kind == THING && s.t > if s.metal < 0.5 { 1100.0 } else if l.wet > 0.0 { 1700.0 } else { 3400.0 }) {
            out = around(p, d);
            dist = 60000.0;
        } else if !glass && s.kind == THING && s.rough > 0.44 && s.metal < 0.5 {
            // Dull things show no picture, only how bright it is around them.
            out = get([p.raw[i][0], p.raw[i][1]]).0;
        } else {
            (out, dist) = trace(w, p, o + base * (0.002 + s.t * 0.0002), d, if pit && glass { 4.0 } else if s.kind == THING && s.metal < 0.5 && s.rough > 0.05 { if s.t > 40.0 { 420.0 } else { 1500.0 } } else { 6000.0 }, if pit && glass { flag::GHOST | flag::SHELL } else { flag::GHOST }, !(pit && glass), s.t * 0.0012 + 0.4 * s.rough * sat(s.t * 0.02));
        }
        out = out * min(1.0, 60.0 / (luma(out) + 1e-3));
    }
    let q = put(out, dist);
    let mut k = 0;
    while k < wide * high {
        let (ex, ey) = (x * wide + k % wide, y * high + k / wide);
        k += 1;
        if ex >= l.w || ey >= l.h {
            continue;
        }
        let j = (ey * l.w + ex) as usize;
        let both = p.glass[j][0] != 0 && glass || (p.glass[j][0] != 0) == glass && alike(p, i, j);
        // Each point of the sea has a wave of its own, and where that shows the sky it is looked up.
        let g = if j != i && s.kind == SEA && !glass && both && dist > 5000.0 {
            let e = seen(w, p, ex, ey);
            let n = facet(e.n, e.rough * 0.55, dice(ex, ey, l.count, 3));
            let d = mirror(e.d, n);
            let d = v3(d.x, abs(d.y) + 0.015 + e.rough * 0.12, d.z).norm();
            put(around(p, d), dist)
        } else if j == i || both {
            q
        } else {
            [p.raw[j][0], p.raw[j][1]]
        };
        (p.raw[j][2], p.raw[j][3]) = (g[0], g[1]);
    }
}

/// Mixes the light of this picture with what the last ones found.
pub fn blend(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let (now, old) = ((l.count & 1) as usize, (l.count + 1 & 1) as usize);
    let q = p.seen[i];
    let kind = q[3] & 15;
    let t = f32::from_bits(q[0]);
    if (kind == VOID || kind == LAND) && p.glass[i][0] == 0 {
        // Neither has light that has to be gathered over time, except for what glass before it mirrors.
        p.was[now][i] = [(1e9f32).to_bits(), 0];
        return;
    }
    p.was[now][i] = [q[0], q[1]];
    let (soft, _) = get([p.raw[i][0], p.raw[i][1]]);
    let (shine, dist) = get([p.raw[i][2], p.raw[i][3]]);
    let mut out = p.raw[i];
    let mut age = 1.0;
    if kind == THING && l.mode & 17 == 0 {
        let m = p.move_[i];
        let (fx, fy) = (fl(x) + gpu_half_a(m) + l.jx, fl(y) + gpu_half_b(m) + l.jy);
        let (ix, iy) = (fx.floor(), fy.floor());
        let n = unfold(q[1]);
        let (mut a, mut b, mut sum, mut old_age) = (ZERO, ZERO, 0.0, 0.0);
        let mut k = 0u32;
        while k < 4 {
            let (dx, dy) = (fl(k & 1), fl(k >> 1));
            let (ex, ey) = (ix + dx, iy + dy);
            k += 1;
            if ex < 0.0 || ey < 0.0 || ex >= fl(l.w) || ey >= fl(l.h) {
                continue;
            }
            let j = (ey as i32 as u32 * l.w + ex as i32 as u32) as usize;
            let e = p.was[old][j];
            let near = f32::from_bits(e[0]);
            if abs(near - t) > 0.04 * t + 0.02 || unfold(e[1]).dot(n) < 0.85 {
                continue;
            }
            let s = (1.0 - abs(fx - ex)) * (1.0 - abs(fy - ey)) + 1e-4;
            let h = p.past[old][j];
            let (c, g) = get([h[0], h[1]]);
            a = a + c * s;
            old_age += g * s;
            b = b + get([h[2], h[3]]).0 * s;
            sum += s;
        }
        if sum > 0.05 {
            let k = 1.0 / sum;
            age = min(old_age * k + 1.0, 28.0);
            let s = 1.0 / age;
            let rough = fl(q[2] >> 24) * (1.0 / 255.0);
            // Mirrors move with the eye, so what they showed grows stale sooner.
            let r = max(s, mix(0.55, 0.07, sat(rough * 2.6)));
            let (e, g) = (put(mix3(a * k, soft, s), age), put(mix3(b * k, shine, r), dist));
            out = [e[0], e[1], g[0], g[1]];
        }
    }
    if age <= 1.0 {
        let e = put(soft, 1.0);
        out = [e[0], e[1], out[2], out[3]];
    }
    p.past[now][i] = out;
    p.calm[0][i] = out;
}

/// Evens out what is left of the noise among neighbors on the same surface, in ever wider steps.
pub fn calm(w: &World, p: &mut Pix, x: u32, y: u32, turn: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let (from, to) = ((turn & 1) as usize, (turn + 1 & 1) as usize);
    let q = p.seen[i];
    let kind = q[3] & 15;
    if (kind == VOID || kind == LAND) && p.glass[i][0] == 0 {
        return;
    }
    let here = p.calm[from][i];
    if kind != THING {
        p.calm[to][i] = here;
        return;
    }
    let step = 1i32 << turn;
    let (t, n) = (f32::from_bits(q[0]), unfold(q[1]));
    let rough = fl(q[2] >> 24) * (1.0 / 255.0);
    let (c0, age) = get([here[0], here[1]]);
    let (s0, dist) = get([here[2], here[3]]);
    let loose = 1.0 / (0.25 + 4.0 / age);
    let (mut a, mut wa, mut b, mut wb) = (c0, 1.0, s0, 1.0);
    let l0 = luma(c0);
    let ls = luma(s0);
    let mut k = 0;
    while k < 8 {
        let v = if k < 4 { k } else { k + 1 };
        let (dx, dy) = ((v % 3 - 1) * step, (v / 3 - 1) * step);
        let (ex, ey) = (x as i32 + dx, y as i32 + dy);
        k += 1;
        if ex < 0 || ey < 0 || ex >= l.w as i32 || ey >= l.h as i32 {
            continue;
        }
        let j = (ey as u32 * l.w + ex as u32) as usize;
        let e = p.seen[j];
        if e[3] & 15 != THING {
            continue;
        }
        let g = p.calm[from][j];
        let far = abs(f32::from_bits(e[0]) - t) / (t * 0.012 * fl(step as u32) + 0.003);
        let turn = max(unfold(e[1]).dot(n), 0.0);
        let turn = turn * turn * turn * turn;
        let turn = turn * turn * turn * turn;
        let s = gpu_exp(-far) * turn * if dx == 0 || dy == 0 { 0.55 } else { 0.32 };
        let (c, _) = get([g[0], g[1]]);
        let u = s * gpu_exp(-abs(luma(c) - l0) * loose / (l0 + 0.08));
        a = a + c * u;
        wa += u;
        let (c, _) = get([g[2], g[3]]);
        let u = s * smooth(0.06, 0.38, rough) * gpu_exp(-abs(luma(c) - ls) * 1.4 / (ls + 0.15));
        b = b + c * u;
        wb += u;
    }
    let (a, b) = (put(a * (1.0 / wa), age), put(b * (1.0 / wb), dist));
    p.calm[to][i] = [a[0], a[1], b[0], b[1]];
}

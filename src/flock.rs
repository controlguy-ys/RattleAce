//! A hundred thousand aircraft that the graphics card flies by itself, for the show: it steers each one, sorts them by
//! where they are, puts a tree of boxes over all of them anew for every picture, and follows rays through it.
//!
//! The tree is a full one over the order in `lead`: box 1 holds all, boxes 2n and 2n+1 lie in box n, and the last row
//! are the aircraft. It is right in whatever order they are, and only better in a good one. So sorting, which takes
//! many turns, is spread over some pictures, and needs nothing that cards do at once for all.

use crate::frame::*;
use crate::gpu::*;
use crate::kern::*;
use crate::land;
use crate::math::*;
use crate::mesh::*;
use crate::rays::*;
use crate::shade;
use crate::World;

/// How many there are, as a power of two.
pub const LOG: u32 = 17;
pub const BIRDS: usize = 1 << LOG;
/// Marks the number of one of them where otherwise that of a thing stands.
pub const BIRD: u32 = 1 << 30;

#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Bird {
    pub p: V3,
    pub heat: f32,
    pub v: V3,
    pub roll: f32,
}
/// What rays need of them. The card works it out in the memory of the picture and then copies it into the world, where
/// four numbers are read at once.
#[repr(C, align(16))]
pub struct Swarm {
    /// Now and in the last picture, by turns.
    pub birds: [[Bird; BIRDS]; 2],
    pub boxes: [[[f32; 4]; 2]; BIRDS * 2],
    pub lead: [u32; BIRDS],
    /// Where each belongs, counted from the middle of all, and the color of its light.
    pub goal: [[u32; 4]; BIRDS],
}
#[repr(C, align(16))]
pub struct Flock {
    pub all: Swarm,
    pub keys: [[u32; 2]; BIRDS],
}

/// Numbers in `Live::show`, which the page writes.
pub mod show {
    pub const ON: usize = 0;
    /// How freely they fly: none in their places, one as they like.
    pub const LOOSE: usize = 1;
    pub const GLOW: usize = 2;
    /// Puts them into their places at once.
    pub const FRESH: usize = 3;
    pub const AT: usize = 4;
    pub const GO: usize = 7;
    pub const AXES: usize = 10;
    pub const WIDE: usize = 19;
    pub const FLOW: usize = 20;
    /// The eye of the show: whether it is used, its place, where it looks, how it leans, and how wide it sees.
    pub const EYE: usize = 24;
    pub const EYE_AT: usize = 25;
    pub const EYE_TO: usize = 28;
    pub const LEAN: usize = 31;
    pub const FOV: usize = 32;
    /// Which part of the picture is shown alone, and how far across the line is that it reaches to.
    pub const PART: usize = 33;
    pub const EDGE: usize = 34;
    /// How many pictures time has stood still for.
    pub const STILL: usize = 35;
    /// The sun: whether the show moves it, how high, from where, in degrees; the night; and how many clouds more.
    pub const SUN: usize = 36;
    /// How many clouds more, or fewer, where the show wants others than there are.
    pub const COVER: usize = 40;
    /// Among how many points one follows light in each picture of the still.
    pub const STRIDE: usize = 41;
    /// How far from its middle a hollow shape reaches, whose far side is to stay dark; none for all others.
    pub const HOLLOW: usize = 42;
}
#[inline(always)]
fn three(l: &Live, k: usize) -> V3 {
    v3(l.show[k], l.show[k + 1], l.show[k + 2])
}

/// Its axes: to the right, up, and back.
#[inline(always)]
pub fn axes(v: V3, roll: f32) -> (V3, V3, V3) {
    let z = v * (-1.0 / max(v.dot(v).sqrt(), 1e-3));
    let a = v3(z.z, 0.0, -z.x);
    let x = a * (1.0 / max(a.dot(a).sqrt(), 1e-4));
    let y = z.cross(x);
    let (c, s) = (gpu_cos(roll), gpu_sin(roll));
    (x * c - y * s, y * c + x * s, z)
}

// ---------------------------------------------------------------- flying
/// Winds that never pile anything up.
#[inline(always)]
fn swirl(q: V3, t: f32) -> V3 {
    v3(
        gpu_sin(q.z + t) + gpu_cos(q.y * 1.13 - t * 0.7),
        gpu_sin(q.x * 1.07 + t * 0.8) + gpu_cos(q.z * 0.93 + t * 0.3),
        gpu_sin(q.y + t * 0.6) + gpu_cos(q.x * 0.97 - t),
    )
}
pub fn fly(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * 512 + x) as usize;
    let (new, old) = ((l.count & 1) as usize, (l.count + 1 & 1) as usize);
    let g = p.flock.all.goal[i];
    let g = v3(f32::from_bits(g[0]), f32::from_bits(g[1]), f32::from_bits(g[2]));
    let (mid, go) = (three(l, show::AT), three(l, show::GO));
    let goal = mid + three(l, show::AXES) * g.x + three(l, show::AXES + 3) * g.y + three(l, show::AXES + 6) * g.z;
    if l.show[show::FRESH] > 0.5 {
        let b = Bird { p: goal, heat: 0.0, v: go, roll: 0.0 };
        p.flock.all.birds[0][i] = b;
        p.flock.all.birds[1][i] = b;
        return;
    }
    let b = p.flock.all.birds[old][i];
    let dt = min(l.dt, 0.05);
    if dt < 1e-4 {
        p.flock.all.birds[new][i] = b;
        return;
    }
    let own = unit(hash2(i as i32, 77));
    // In its place it keeps up with the others; on the way there it is only as fast as it can still slow down.
    let to = goal - b.p;
    let far = to.dot(to).sqrt();
    let keep = to * min(0.9 + 0.4 * own, ((90.0 + 40.0 * own) * far).sqrt() / max(far, 1.0));
    let k = 1.0 / l.show[show::WIDE];
    let q = (b.p - mid) * k;
    let wind = swirl(q, l.time * 0.16) + swirl(q * 2.7 + v3(3.1, 1.7, 5.3), l.time * 0.27) * 0.45;
    let home = (mid - b.p) * (0.045 + smooth(1.6, 3.4, q.dot(q).sqrt()) * 0.10);
    let free = wind * l.show[show::FLOW] + home;
    let mut want = go + mix3(keep, free, l.show[show::LOOSE]);
    let low = land::height(&w.land, b.p.x, b.p.z);
    want.y += max(max(low, 0.0) + 90.0 - b.p.y, 0.0) * 1.2;
    let mut a = (want - b.v) * 1.9;
    let most = mix(170.0, 85.0, l.show[show::LOOSE]);
    let long = a.dot(a).sqrt();
    a = a * min(1.0, most / max(long, 1e-3));
    // Whoever has to go back turns round, and does not stop in the air.
    let v = b.v + a * dt;
    let v = v * max(95.0 / max(v.dot(v).sqrt(), 1.0), 1.0);
    let (ax, ay, _) = axes(b.v, 0.0);
    let lean = gpu_atan2(-a.dot(ax), max(a.dot(ay) + 9.81, 3.0));
    let roll = b.roll + (lean - b.roll) * min(3.2 * dt, 1.0);
    let heat = b.heat + (sat((a.dot(v) * (1.0 / 220.0) - 4.0) * 0.05) - b.heat) * min(2.0 * dt, 1.0);
    p.flock.all.birds[new][i] = Bird { p: b.p + v * dt, heat, v, roll };
}

// ---------------------------------------------------------------- sorting
#[inline(always)]
fn apart(x: u32) -> u32 {
    let x = (x | x << 16) & 0x030000ff;
    let x = (x | x << 8) & 0x0300f00f;
    let x = (x | x << 4) & 0x030c30c3;
    (x | x << 2) & 0x09249249
}
/// Notes for each where it is, as one number that is near for places that are near.
pub fn key(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * 512 + x) as usize;
    let q = (p.flock.all.birds[(l.count & 1) as usize][i].p - three(l, show::AT)) * (1.0 / 16.0) + v3(512.0, 512.0, 512.0);
    let c = |x: f32| apart(clamp(x, 0.0, 1023.0) as i32 as u32);
    p.flock.keys[i] = [c(q.x) << 2 | c(q.y) << 1 | c(q.z), i as u32];
}
/// One turn of sorting: `n` tells how far apart those are that change places, and whether from the ends inwards.
pub fn swap(w: &World, p: &mut Pix, x: u32, y: u32, n: u32) {
    let i = y * 256 + x + (w.live.n4 & 0);
    let j = n & 31;
    let h = 1u32 << j;
    let (base, off) = (i >> j << (j + 1), i & (h - 1));
    let a = (base + off) as usize;
    let b = if n & 32 != 0 { base + 2 * h - 1 - off } else { base + h + off } as usize;
    let (q, r) = (p.flock.keys[a], p.flock.keys[b]);
    if q[0] > r[0] {
        p.flock.keys[a] = r;
        p.flock.keys[b] = q;
    }
}
/// Takes over the new order.
pub fn lead(w: &World, p: &mut Pix, x: u32, y: u32) {
    let i = (y * 512 + x + (w.live.n4 & 0)) as usize;
    p.flock.all.lead[i] = p.flock.keys[i][1];
}
/// The boxes of row `n`, from the aircraft in the last row up to the one that holds all.
pub fn wrap(w: &World, p: &mut Pix, x: u32, y: u32, n: u32) {
    let l = &w.live;
    let k = y * 512 + x;
    let row = 1u32 << n;
    if k >= row {
        return;
    }
    let at = (row + k) as usize;
    if n == LOG {
        let b = p.flock.all.birds[(l.count & 1) as usize][p.flock.all.lead[k as usize] as usize];
        let (ax, ay, az) = axes(b.v, b.roll);
        let (lo, hi) = (l.bird_lo, l.bird_hi);
        let (m, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        let c = (b.p - l.cam.t) + ax * m.x + ay * m.y + az * m.z;
        let r = v3(abs(ax.x) * h.x + abs(ay.x) * h.y + abs(az.x) * h.z, abs(ax.y) * h.x + abs(ay.y) * h.y + abs(az.y) * h.z, abs(ax.z) * h.x + abs(ay.z) * h.y + abs(az.z) * h.z);
        let (lo, hi) = (c - r, c + r);
        p.flock.all.boxes[at] = [[lo.x, lo.y, lo.z, 0.0], [hi.x, hi.y, hi.z, 0.0]];
    } else {
        let (a, b) = (p.flock.all.boxes[at * 2], p.flock.all.boxes[at * 2 + 1]);
        p.flock.all.boxes[at] = [[min(a[0][0], b[0][0]), min(a[0][1], b[0][1]), min(a[0][2], b[0][2]), 0.0], [max(a[1][0], b[1][0]), max(a[1][1], b[1][1]), max(a[1][2], b[1][2]), 0.0]];
    }
}

// ---------------------------------------------------------------- rays
/// Follows a ray through all of them, to the nearest or with `any` to whichever is in the way.
#[inline(always)]
pub fn meet(w: &World, o: V3, d: V3, far: f32, any: bool) -> Hit {
    let l = &w.live;
    let mut hit = Hit { t: far, u: 0.0, v: 0.0, tri: 0, id: NONE, gt: 1e30, gtri: 0, gid: NONE, gu: 0.0, gv: 0.0 };
    let now = (l.count & 1) as usize;
    let (mut ro, mut rd, mut inv) = (o, d, over(d));
    let world = inv;
    let (mut top, mut floor, mut inside, mut bird, mut at) = (0u32, 0u32, false, 0u32, 1u32);
    let mut steps = 0u32;
    loop {
        steps += 1;
        if steps > 900 {
            break;
        }
        let mut down = false;
        if !inside && at >= BIRDS as u32 {
            bird = w.swarm.lead[(at - BIRDS as u32) as usize];
            let b = w.swarm.birds[now][bird as usize];
            let (ax, ay, az) = axes(b.v, b.roll);
            let q = o - (b.p - l.cam.t);
            ro = v3(ax.dot(q), ay.dot(q), az.dot(q));
            rd = v3(ax.dot(d), ay.dot(d), az.dot(d));
            inv = over(rd);
            floor = top;
            at = l.bird_root;
            inside = true;
            continue;
        }
        if !inside || at & LEAF == 0 {
            // Both trees go down in one place.
            let (mut lo0, mut hi0, mut lo1, mut hi1, mut in0, mut in1) = (ZERO, ZERO, ZERO, ZERO, at * 2, at * 2 + 1);
            if inside {
                let n = &w.shapes.nodes[at as usize];
                (lo0, hi0, lo1, hi1, in0, in1) = (n.lo0, n.hi0, n.lo1, n.hi1, n.in0, n.in1);
            } else {
                let (a, b) = (w.swarm.boxes[in0 as usize], w.swarm.boxes[in1 as usize]);
                (lo0, hi0) = (v3(a[0][0], a[0][1], a[0][2]), v3(a[1][0], a[1][1], a[1][2]));
                (lo1, hi1) = (v3(b[0][0], b[0][1], b[0][2]), v3(b[1][0], b[1][1], b[1][2]));
            }
            let (a, b) = (enter(lo0, hi0, ro, inv, hit.t), enter(lo1, hi1, ro, inv, hit.t));
            if a < 1e30 && b < 1e30 {
                let first = a <= b;
                gpu_push(top, if first { in1 } else { in0 });
                top += 1;
                at = if first { in0 } else { in1 };
                down = true;
            } else if a < 1e30 || b < 1e30 {
                at = if a < 1e30 { in0 } else { in1 };
                down = true;
            }
        } else {
            let (first, n) = (at & 0x3ffffff, at >> 26 & 31);
            for k in first..first + n {
                let t = &w.shapes.tris[k as usize];
                let q = rd.cross(t.f);
                let det = t.e.dot(q);
                if abs(det) < 1e-14 {
                    continue;
                }
                let k1 = 1.0 / det;
                let s = ro - t.p;
                let u = s.dot(q) * k1;
                let r = s.cross(t.e);
                let v = rd.dot(r) * k1;
                let z = t.f.dot(r) * k1;
                if u < 0.0 || v < 0.0 || u + v > 1.0 || z <= 0.0 || z >= hit.t {
                    continue;
                }
                (hit.t, hit.u, hit.v, hit.tri, hit.id) = (z, u, v, k, bird);
            }
            if any && hit.id != NONE {
                break;
            }
        }
        if down {
            continue;
        }
        if inside && top == floor {
            inside = false;
            (ro, rd, inv) = (o, d, world);
        }
        if top == 0 {
            break;
        }
        top -= 1;
        at = gpu_pop(top);
    }
    // How much work it was, for the picture that shows this.
    hit.gtri = steps;
    hit
}
/// Which of them the eye sees before anything else.
pub fn spot(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let d = ray(l, fl(x) + 0.5 + l.jx, fl(y) + 0.5 + l.jy);
    let hit = meet(w, ZERO, d, f32::from_bits(p.raw[i][0]), false);
    if hit.id == NONE {
        return;
    }
    let old = (l.count + 1 & 1) as usize;
    let b = w.swarm.birds[old][hit.id as usize];
    let (ax, ay, az) = axes(b.v, b.roll);
    let a = &w.shapes.tris[hit.tri as usize];
    let z = a.p + a.e * hit.u + a.f * hit.v;
    let then = (b.p - l.cam.t) + ax * z.x + ay * z.y + az * z.z + l.step;
    let (px, py) = before(l, then);
    p.move_[i] = gpu_half(clamp(px - fl(x) - 0.5 - l.jx, -4000.0, 4000.0), clamp(py - fl(y) - 0.5 - l.jy, -4000.0, 4000.0));
    p.raw[i] = [hit.t.to_bits(), THING, BIRD | hit.id, hit.tri];
    p.calm[0][i] = [hit.u.to_bits(), hit.v.to_bits(), 0, 0];
    if p.glass[i][0] != 0 && f32::from_bits(p.glass[i][0]) > hit.t {
        p.glass[i] = [0, 0];
    }
}
/// What they look like.
pub fn plume(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let q = p.raw[i];
    if q[1] != THING || q[2] & BIRD == 0 {
        return;
    }
    let (t, at, id) = (f32::from_bits(q[0]), p.calm[0][i], (q[2] & BIRD - 1) as usize);
    let d = ray(l, fl(x) + 0.5 + l.jx, fl(y) + 0.5 + l.jy);
    let b = w.swarm.birds[(l.count & 1) as usize][id];
    let (ax, ay, az) = axes(b.v, b.roll);
    let mut s = shade::skin::<false>(w, ax, ay, az, b.heat, 0, q[3], f32::from_bits(at[0]), f32::from_bits(at[1]), d, t * 2.0 * l.tall / fl(l.h));
    let c = unpack(w.swarm.goal[id][3]);
    // The light that each one carries, in the color of its place.
    let k = l.show[show::GLOW];
    if k > 0.0 {
        // It is brightest at the tail, so that one still sees which way each of them flies.
        let a = &w.shapes.tris[q[3] as usize];
        let z = a.p.z + a.e.z * f32::from_bits(at[0]) + a.f.z * f32::from_bits(at[1]);
        s.color = mix3(s.color, c * c, sat(k));
        // They are so far apart that one looks right through a globe, and sees two at once, one of them turned round.
        let r = l.show[show::HOLLOW];
        let to = three(l, show::AT) - l.cam.t;
        let near = if r > 0.0 { mix(0.03, 1.7, smooth(0.10 * r, -0.12 * r, t * d.dot(to.norm()) - to.len())) } else { 1.0 };
        s.color = s.color * near;
        s.glow = max(s.glow, k * near * (0.45 + 2.6 * smooth(-3.0, 8.5, z)));
    }
    leave(p, i, t, THING, &s);
}
/// Their shadows, on one another and on everything else.
pub fn shadow(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    if gpu_half_a(p.sun[i]) <= 0.0 {
        return;
    }
    let s = seen(w, p, x, y);
    let q = dice(x, y, l.count, 1);
    let (u, v) = across(l.sun);
    let (r, a) = (q.0.sqrt() * 0.0052, TAU * q.1);
    let to = (l.sun + u * (r * gpu_cos(a)) + v * (r * gpu_sin(a))).norm();
    if meet(w, s.p + s.n * (0.004 + s.t * 0.00025), to, 30000.0, true).id != NONE {
        p.sun[i] = 0;
    }
}
/// The flock in the sea and in walls of glass. Every point there sends a ray of its own.
pub fn glance(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let s = seen(w, p, x, y);
    let sea = s.kind == SEA;
    if !(sea && s.t < 14000.0 || s.kind == THING && s.rough < 0.25 && s.t < 6000.0 && p.raw[i][2] & 0 == 0) {
        return;
    }
    let q = dice(x, y, l.count, 3);
    let n = facet(s.n, if sea { s.rough * 0.55 } else { s.rough }, q);
    let mut d = mirror(s.d, n);
    if sea {
        d.y = abs(d.y) + 0.015 + s.rough * 0.12;
        d = d.norm();
    }
    let was = get([p.raw[i][2], p.raw[i][3]]).1;
    let hit = meet(w, s.p + s.n * (0.004 + s.t * 0.0003), d, if was > 0.0 && was < 5000.0 { was } else { 20000.0 }, false);
    if hit.id == NONE {
        return;
    }
    let b = w.swarm.birds[(l.count & 1) as usize][hit.id as usize];
    let (ax, ay, az) = axes(b.v, b.roll);
    let t = &w.shapes.tris[hit.tri as usize];
    let m = t.e.cross(t.f);
    let m = (ax * m.x + ay * m.y + az * m.z).norm();
    let m = if m.dot(d) > 0.0 { -m } else { m };
    let c = unpack(w.swarm.goal[hit.id as usize][3]);
    let k = l.show[show::GLOW];
    let c = mix3(v3(0.22, 0.24, 0.26), c * c, sat(k));
    let c = c * (l.sunny * (max(m.dot(l.sun), 0.0) * (1.0 / PI)) + mix3(l.sky_low, l.sky_up, m.y * 0.5 + 0.5) * 0.8 + v3(1.6, 1.6, 1.6) * k);
    let g = put(c, hit.t);
    (p.raw[i][2], p.raw[i][3]) = (g[0], g[1]);
}

//! What there is time for when nothing moves: light followed from surface to surface as often as it goes, and added
//! up over as many pictures as the page waits. And the picture taken apart into what it is made of.

use crate::cloud;
use crate::flock::{self, show, BIRD};
use crate::frame::*;
use crate::gpu::*;
use crate::kern::*;
use crate::land;
use crate::math::*;
use crate::mesh::*;
use crate::rays::*;
use crate::shade::{self, Spot};
use crate::World;

/// How often light may turn on its way from the eye.
const TURNS: u32 = 5;

#[inline(always)]
fn roll(s: &mut u32) -> f32 {
    *s = hash2(*s as i32, 9176);
    unit(*s)
}
/// Light from all around and mirrored light of each point, by one path for each that turns up to five times.
pub fn deep(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let s = seen(w, p, x, y);
    // Points take turns, so that a hand on the mouse is still answered. What rests keeps what it found before.
    if s.kind == VOID || l.show[show::STILL] > 1.5 && (x + y * 3 + l.count) % max(l.show[show::STRIDE], 1.0) as u32 != 0 {
        return;
    }
    let mut dice = hash2((y * 8192 + x) as i32, l.count as i32);
    let g = p.glass[i];
    let glass = g[0] != 0;
    let mut sum = [ZERO, ZERO];
    // Water has no light of its own from below, and what is dull mirrors only how bright it is around it.
    let mirrors = glass || s.kind == SEA || s.kind == THING && (s.rough <= 0.44 || s.metal >= 0.5);
    let most = if s.kind == LAND && s.t > 3000.0 { 1 } else { TURNS };
    let mut lobe = if s.kind == SEA { 1u32 } else { 0 };
    // Every ray of every path goes through one walk: `sun` tells whether it asks for the sun or for what comes next.
    let (mut o, mut d, mut left, mut out) = (ZERO, UP, ZERO, ZERO);
    let (mut turns, mut sun, mut begun) = (0u32, false, false);
    let (mut next_o, mut next_d, mut next_left, mut lit) = (ZERO, UP, ZERO, ZERO);
    let mut rounds = 0;
    while rounds < 30 {
        rounds += 1;
        if !begun {
            if lobe > 1 || lobe == 1 && !mirrors {
                break;
            }
            let q = (roll(&mut dice), roll(&mut dice));
            let eps = 0.002 + s.t * 0.00025;
            if lobe == 0 {
                d = scatter(s.n, q);
                o = s.p + s.n * eps;
            } else {
                let mut at = s.p;
                let mut n = if s.kind == THING && s.rough > 0.03 { facet(s.n, s.rough, q) } else if s.kind == SEA { facet(s.n, s.rough * 0.55, q) } else { s.n };
                let mut base = s.n;
                if glass {
                    at = s.d * f32::from_bits(g[0]);
                    n = unfold(g[1]);
                    base = n;
                }
                d = mirror(s.d, n);
                if s.kind == SEA && !glass {
                    d.y = abs(d.y) + 0.015 + s.rough * 0.12;
                    d = d.norm();
                } else if d.dot(base) < 0.0 {
                    d = (d - base * (2.0 * d.dot(base))).norm();
                }
                o = at + base * eps;
            }
            (left, out, turns, sun, begun) = (v3(1.0, 1.0, 1.0), ZERO, 0, false, true);
        }
        // Things, the flock, the land and the sea, whichever comes first.
        let far = if sun { 9000.0 } else { 40000.0 };
        let hit = walk(&w.shapes, l, o, d, far, sun, flag::GHOST);
        let mut t = hit.t;
        let mut what = if hit.id == NONE { VOID } else { THING };
        let (mut id, mut tri, mut u, mut v) = (hit.id, hit.tri, hit.u, hit.v);
        if l.show[show::ON] > 0.5 && !(sun && what == THING) {
            let b = flock::meet(w, o, d, t, sun);
            if b.id != NONE {
                (t, what, id, tri, u, v) = (b.t, THING, b.id | BIRD, b.tri, b.u, b.v);
            }
        }
        if what == VOID || !sun {
            let water = if sun { t } else { land::sea_at(l.cam.t.y + o.y, d, t) };
            if water < t {
                (t, what) = (water, SEA);
            }
            let q = land::march(&w.land, l.cam.t, o, d, if turns == 0 { 2.0 + s.t * 0.004 } else { 2.0 }, t, 0.006, sun);
            if q < t {
                (t, what) = (q, LAND);
            }
        }
        if sun {
            if what == VOID {
                out = out + lit * cloud::overcast(w, l.cam.t + o);
            }
            (o, d, left, sun) = (next_o, next_d, next_left, false);
            turns += 1;
            if turns >= most || luma(left) < 0.01 {
                sum[lobe as usize] = out;
                lobe += 1;
                begun = false;
            }
            continue;
        }
        if what == VOID {
            sum[lobe as usize] = out + left * around(p, d) * (1.0 - 0.97 * l.indoors);
            lobe += 1;
            begun = false;
            continue;
        }
        let at = o + d * t;
        let mut e = Spot { n: UP, color: v3(0.008, 0.028, 0.038), rough: 0.1, metal: 0.0, glow: 0.0, open: 1.0 };
        if what == LAND {
            e = shade::far_ground(w, l.cam.t + at);
        } else if what == THING {
            let (mut rx, mut ry, mut rz, mut heat, mut flags) = (UP, UP, UP, 0.0, 0u32);
            if id & BIRD != 0 {
                let b = w.swarm.birds[(l.count & 1) as usize][(id & BIRD - 1) as usize];
                (rx, ry, rz) = flock::axes(b.v, b.roll);
                heat = b.heat;
            } else {
                let q = &l.things[id as usize];
                (rx, ry, rz) = (v3(q.rx[0], q.rx[1], q.rx[2]), v3(q.ry[0], q.ry[1], q.ry[2]), v3(q.rz[0], q.rz[1], q.rz[2]));
                heat = q.glow;
                flags = q.flags;
            }
            e = shade::skin::<false>(w, rx, ry, rz, heat, flags, tri, u, v, d, t * 0.004 + s.t * 0.0012);
            if id & BIRD != 0 {
                let k = l.show[show::GLOW];
                let c = unpack(w.swarm.goal[(id & BIRD - 1) as usize][3]);
                e.color = mix3(e.color, c * c, sat(k));
                e.glow = max(e.glow, k * 1.6);
            }
        }
        out = out + left * e.color * (e.glow * if lobe == 0 { 1.0 + 5.0 * l.night } else { 1.0 });
        // The sun, asked for from there, and where the path goes on.
        let c = max(-d.dot(e.n), 0.0);
        let f = 0.04 + 0.96 * gpu_pow(1.0 - sat(c), 5.0);
        let smooth_ = e.metal > 0.5 || e.rough < 0.45 && roll(&mut dice) < f;
        lit = left * e.color * (1.0 - e.metal) * l.sunny * (max(e.n.dot(l.sun), 0.0) * (1.0 / PI));
        next_o = at + e.n * (0.003 + t * 0.0001);
        let q = (roll(&mut dice), roll(&mut dice));
        if smooth_ {
            next_d = mirror(d, facet(e.n, max(e.rough, 0.03), q));
            if next_d.dot(e.n) < 0.0 {
                next_d = (next_d - e.n * (2.0 * next_d.dot(e.n))).norm();
            }
            next_left = if e.metal > 0.5 { left * e.color } else { left };
        } else {
            next_d = scatter(e.n, q);
            next_left = left * e.color;
        }
        (o, d, sun) = (next_o, l.sun, true);
    }
    if !mirrors {
        sum[1] = sum[0];
    }
    let tame = |c: V3, most: f32| c * min(1.0, most / (luma(c) + 1e-3));
    let (a, b) = (put(tame(sum[0], 20.0), 1.0), put(tame(sum[1], 60.0), 1.0));
    p.calm[1][i] = [a[0], a[1], b[0], b[1]];
}

/// The sum of all pictures since time stood still. It lies where otherwise the last pictures are.
#[inline(always)]
fn spare(i: usize) -> (usize, usize) {
    if i < IN { (0, i) } else { (1, i - IN) }
}
pub fn pile(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.ow + x) as usize;
    let (kx, ky) = (fl(l.w) / fl(l.ow), fl(l.h) / fl(l.oh));
    let (ux, uy) = ((fl(x) + 0.5) * kx, (fl(y) + 0.5) * ky);
    let (cx, cy) = ((ux - l.jx).floor(), (uy - l.jy).floor());
    let (mut sum, mut total) = (ZERO, 0.0);
    let mut k = 0u32;
    while k < 9 {
        let gx = clamp(cx + fl(k % 3) - 1.0, 0.0, fl(l.w - 1));
        let gy = clamp(cy + fl(k / 3) - 1.0, 0.0, fl(l.h - 1));
        k += 1;
        let c = get(p.color[(gy as i32 as u32 * l.w + gx as i32 as u32) as usize]).0 * p.state[1];
        let (dx, dy) = (gx + 0.5 + l.jx - ux, gy + 0.5 + l.jy - uy);
        let s = gpu_exp(-2.6 / (kx * kx) * (dx * dx + dy * dy)) + 1e-6;
        sum = sum + c * (s / (1.0 + luma(c)));
        total += s;
    }
    let (a, b) = spare(i);
    if l.show[show::STILL] > 1.5 {
        let q = p.past[a][b];
        sum = sum + v3(f32::from_bits(q[0]), f32::from_bits(q[1]), f32::from_bits(q[2]));
        total += f32::from_bits(q[3]);
    }
    p.past[a][b] = [sum.x.to_bits(), sum.y.to_bits(), sum.z.to_bits(), total.to_bits()];
    p.whole[(l.count & 1) as usize][i] = put(sum * (1.0 / total), 1.0);
}

/// Colors from dark blue over red to white, for how much work something was.
fn heat(t: f32) -> V3 {
    let t = sat(t);
    v3(sat(t * 2.6 - 0.35), sat(t * 2.6 - 1.25), sat(0.25 + t * 1.6) * (1.0 - smooth(0.25, 0.6, t)) + smooth(0.75, 1.0, t))
}
/// Shows one of the parts of the picture instead of the whole, left of a line that the page moves.
pub fn peel(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let what = l.show[show::PART] as i32;
    let edge = l.show[show::EDGE] * fl(l.ow);
    if what == 0 || fl(x) > edge {
        return;
    }
    let (sx, sy) = (min(fl(x) * fl(l.w) / fl(l.ow), fl(l.w - 1)) as i32 as u32, min(fl(y) * fl(l.h) / fl(l.oh), fl(l.h - 1)) as i32 as u32);
    let j = (sy * l.w + sx) as usize;
    let s = seen(w, p, sx, sy);
    let mut c = ZERO;
    let ex = p.state[1];
    let see = |c: V3| {
        let c = c * (ex * 1.4);
        c * (1.0 / (1.0 + luma(c)))
    };
    if what == 1 {
        let k = if s.kind == VOID { 0.0 } else { 1.0 - sat(gpu_log2(max(s.t, 1.0)) * (1.0 / 15.0)) };
        c = v3(k, k, k) * k;
    } else if what == 2 {
        c = if s.kind == VOID { ZERO } else { s.n * 0.5 + v3(0.5, 0.5, 0.5) };
        c = c * c;
    } else if what == 3 {
        c = if s.kind == VOID { ZERO } else { s.color + s.color * min(s.glow, 2.0) };
    } else if what == 4 {
        let k = if s.kind == VOID { 0.0 } else { gpu_half_a(p.sun[j]) * max(s.n.dot(l.sun), 0.0) };
        c = v3(k, k * 0.93, k * 0.80);
    } else if what == 5 {
        c = if s.kind == THING { see(get([p.raw[j][0], p.raw[j][1]]).0) } else { ZERO };
    } else if what == 6 {
        c = if s.kind == THING { see(get([p.calm[1][j][0], p.calm[1][j][1]]).0) } else { ZERO };
    } else if what == 7 {
        c = if s.kind == THING || s.kind == SEA { see(get([p.calm[1][j][2], p.calm[1][j][3]]).0) } else { ZERO };
    } else {
        let hit = flock::meet(w, ZERO, s.d, 90000.0, false);
        c = heat(fl(hit.gtri) * (1.0 / 420.0));
    }
    if edge - fl(x) < 2.0 && l.show[show::EDGE] < 1.0 {
        c = v3(1.0, 1.0, 1.0);
    }
    let q = |v: f32| gpu_pow(sat(v), 1.0 / 2.2);
    p.show[(y * l.ow + x) as usize] = pack(v3(q(c.x), q(c.y), q(c.z)));
}

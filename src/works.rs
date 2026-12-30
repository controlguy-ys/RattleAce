//! The great bridges and towers of real places: what hangs from cables, stays and arches, and towers of lattice and
//! concrete. web/v21/works.js finds out where they stand and how large they are; here they get their shape.

use crate::math::*;
use crate::mesh::*;

pub const WORKS: usize = 48;
/// One of them. First what it is. A bridge then has the places of its two towers (1..5), the height of its deck there
/// (5, 6), the feet (7, 8) and the top (9), from where to where its decks reach to the sides (10, 11), the height of the
/// deck where the cables end (12, 13), whether it has one tower only and whether that is of stone (14, 15), the color (16)
/// and where the cables end (17..21). A tower has its place (1, 2), which way it stands (3, 4), its foot (7) and its top
/// (9), where the house on it is and how wide, as parts of its height (10, 11), whether that is a ball (12), and the color.
pub type Work = [f32; 24];

/// A beam without ends.
fn bar(b: &mut Bench, p: V3, q: V3, r: f32, sides: i32) {
    let d = (q - p).norm();
    let u = (if abs(d.y) > 0.9 { v3(1.0, 0.0, 0.0) } else { UP }).cross(d).norm() * r;
    let v = d.cross(u);
    let at = |i: i32| {
        let t = TAU * (i as f32 + 0.5) / sides as f32;
        u * cos(t) + v * sin(t)
    };
    for i in 0..sides {
        let (e, f) = (at(i), at(i + 1));
        b.flat(p + e, p + f, q + f, q + e);
    }
}
/// A post from `p` to `q` with half sizes `u` and `w`, which are `k` times as large at the top.
fn post(b: &mut Bench, p: V3, q: V3, u: V3, w: V3, k: f32) {
    let at = |i: usize| u * [1.0f32, 1.0, -1.0, -1.0][i & 3] + w * [1.0f32, -1.0, -1.0, 1.0][i & 3];
    for i in 0..4 {
        let (e, f) = (at(i), at(i + 1));
        b.flat(p + e, p + f, q + f * k, q + e * k);
    }
    b.flat(q + at(0) * k, q + at(1) * k, q + at(2) * k, q + at(3) * k);
    b.flat(p + at(3), p + at(2), p + at(1), p + at(0));
}
/// Something round that stands upright: radius and height, from the foot to the top.
fn turned(b: &mut Bench, c: V3, r: &[(f32, f32)], sides: i32) {
    for k in 0..r.len() - 1 {
        let (p, q) = (r[k], r[k + 1]);
        let l = ((q.0 - p.0) * (q.0 - p.0) + (q.1 - p.1) * (q.1 - p.1)).sqrt() + 1e-6;
        let (out, up) = ((q.1 - p.1) / l, (p.0 - q.0) / l);
        for i in 0..sides {
            let g = |i: i32, e: (f32, f32), v: f32| {
                let t = TAU * i as f32 / sides as f32;
                corner(c + v3(cos(t) * e.0, e.1, sin(t) * e.0), v3(cos(t) * out, up, sin(t) * out), (i & 1) as f32, v)
            };
            b.quad(g(i, p, 1.0), g(i + 1, p, 1.0), g(i + 1, q, 0.0), g(i, q, 0.0));
        }
    }
}
/// A mast that is red and white in turns.
fn mast(b: &mut Bench, foot: V3, y0: f32, y1: f32, r0: f32, r1: f32) {
    let n = 7;
    for k in 0..n {
        let (s, t) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        // Now and then it gets thinner all at once.
        let r = |k: i32| mix(r0, r1, (k / 2) as f32 / 3.0);
        b.ink(mat::WORK, if k & 1 == 0 { RED } else { WHITE });
        turned(b, foot, &[(r(k), mix(y0, y1, s)), (r(k), mix(y0, y1, t)), (r(k) * 0.3, mix(y0, y1, t) + 0.1)], 6);
    }
}
const RED: u32 = 0xb04630;
const WHITE: u32 = 0xdad8d0;

/// What a bridge of this record measures, and where a place of it is: `t` of the way from tower to tower, `o` to the side.
struct Line {
    a: V3,
    span: f32,
    u: V3,
    n: V3,
    ya: f32,
    yb: f32,
}
impl Line {
    fn of(q: &Work) -> Line {
        let (a, e) = (v3(q[1], 0.0, q[2]), v3(q[3], 0.0, q[4]));
        let span = max((e - a).len(), 1.0);
        let u = (e - a) * (1.0 / span);
        Line { a, span, u, n: v3(-u.z, 0.0, u.x), ya: q[5], yb: q[6] }
    }
    fn deck(&self, t: f32) -> f32 {
        mix(self.ya, self.yb, t)
    }
    fn at(&self, t: f32, o: f32, y: f32) -> V3 {
        self.a + self.u * (t * self.span) + self.n * o + UP * y
    }
}
/// The end of the cables on one side: where, how far to the side goes which way, and how high the deck is there.
fn end(q: &Work, second: bool) -> (V3, f32) {
    let k = if second { 19 } else { 17 };
    (v3(q[k], 0.0, q[k + 1]), q[if second { 13 } else { 12 }])
}

/// Two towers, two cables that hang between them, and a deck on ropes.
fn hanging(b: &mut Bench, q: &Work, color: u32) {
    let l = Line::of(q);
    let (top, span) = (q[9], l.span);
    let stone = q[15] > 0.5;
    let (la, lw) = (0.0040 * span + 1.3, 0.0026 * span + 0.9);
    let sides = [q[10] - 1.0 - lw, q[11] + 1.0 + lw];
    b.ink(mat::WORK, color);
    for (t, foot, deck) in [(0.0f32, q[7], q[5]), (1.0, q[8], q[6])] {
        let high = top - deck;
        if stone {
            // Three shafts, and over the two gates between them a heavy head.
            let (mid, wide) = ((sides[0] + sides[1]) * 0.5, (sides[1] - sides[0]) * 0.5 + 1.5);
            let thick = l.u * (0.011 * span + 2.6);
            post(b, l.at(t, mid, foot), l.at(t, mid, deck - 2.5), thick * 1.25, l.n * (wide * 1.12), 0.94);
            for o in [-1.0f32, 0.0, 1.0] {
                post(b, l.at(t, mid + o * wide * 0.86, deck - 2.5), l.at(t, mid + o * wide * 0.86, deck + high * 0.80), thick, l.n * (wide * 0.15), 1.0);
            }
            for o in [-0.43f32, 0.43] {
                // The gates end in a point.
                let (c, r) = (mid + o * wide, wide * 0.29);
                for s in [-1.0f32, 1.0] {
                    let (x, y0, y1) = (l.at(t, c + s * r, 0.0), deck + high * 0.52, deck + high * 0.80);
                    let y = l.at(t, c, 0.0);
                    b.flat(x + thick + UP * y0, y + thick + UP * y1, x + thick + UP * y1, x + thick + UP * y0);
                    b.flat(x - thick + UP * y0, y - thick + UP * y1, x - thick + UP * y1, x - thick + UP * y0);
                    b.flat(x + thick + UP * y0, x - thick + UP * y0, y - thick + UP * y1, y + thick + UP * y1);
                }
            }
            post(b, l.at(t, mid, deck + high * 0.80), l.at(t, mid, top - 1.5), thick, l.n * (wide * 1.01), 1.0);
            post(b, l.at(t, mid, top - 1.5), l.at(t, mid, top + 0.5), thick * 1.18, l.n * (wide * 1.07), 1.0);
            continue;
        }
        for o in sides {
            // Concrete in the water, and steel that gets slimmer in steps.
            b.ink(mat::WORK, 0xa09c92);
            post(b, l.at(t, o, foot), l.at(t, o, max(foot + 4.0, min(9.0, deck - 6.0))), l.u * (la * 1.9), l.n * (lw * 2.0), 0.92);
            b.ink(mat::WORK, color);
            let mut y = min(max(foot + 4.0, min(9.0, deck - 6.0)), deck - 2.0);
            for (k, e) in [(1.12f32, 0.0f32), (1.0, 0.36), (0.88, 0.68), (0.76, 1.0)] {
                let to = deck + high * e;
                post(b, l.at(t, o, y), l.at(t, o, to), l.u * (la * k), l.n * (lw * k), 1.0);
                y = to;
            }
            post(b, l.at(t, o, top), l.at(t, o, top + 1.6), l.u * (la * 1.1), l.n * (lw * 0.9), 0.7);
        }
        // Beams from leg to leg, deeper the higher they are, and a cross under the deck.
        let mid = (sides[0] + sides[1]) * 0.5;
        for (e, h) in [(0.33f32, 0.012f32), (0.65, 0.010), (0.955, 0.009)] {
            let y = deck + high * e;
            let h = clamp(h * span, 1.6, 9.0);
            post(b, l.at(t, mid, y - h), l.at(t, mid, y), l.u * (la * 0.62), l.n * ((sides[1] - sides[0]) * 0.5), 1.0);
        }
        post(b, l.at(t, mid, deck - 5.0), l.at(t, mid, deck - 2.0), l.u * (la * 0.7), l.n * ((sides[1] - sides[0]) * 0.5), 1.0);
        let low = max(foot + 6.0, 9.0);
        if deck - low > 16.0 {
            for s in [0usize, 1] {
                bar(b, l.at(t, sides[s], low), l.at(t, sides[1 - s], deck - 5.0), 0.5 + 0.0008 * span, 4);
            }
        }
    }
    let thick = 0.42 + 0.00028 * span;
    let rope = 0.10 + 0.00006 * span;
    let step = clamp(span / 64.0, 10.0, 22.0);
    for o in sides {
        let hang = |t: f32| mix(l.deck(t) + 3.4, top + 1.2, (2.0 * t - 1.0) * (2.0 * t - 1.0));
        b.ink(mat::WORK, if stone { 0x6e6a64 } else { color });
        let n = 40;
        for k in 0..n {
            let (s, t) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            bar(b, l.at(s, o, hang(s)), l.at(t, o, hang(t)), thick, 5);
        }
        let n = (span / step) as i32;
        for k in 1..n {
            let t = k as f32 / n as f32;
            if hang(t) - l.deck(t) > 4.2 {
                bar(b, l.at(t, o, l.deck(t) + 0.6), l.at(t, o, hang(t)), rope, 3);
            }
        }
        // Down to the ends, as tight as in the middle.
        for second in [false, true] {
            let (e, y) = end(q, second);
            let from = l.at(if second { 1.0 } else { 0.0 }, o, 0.0);
            let to = e + l.n * o;
            let far = (to - from).len();
            if far < 20.0 {
                continue;
            }
            let deck = if second { q[6] } else { q[5] };
            let sag = (top - deck) * (far / span) * (far / span);
            let hang = |t: f32| mix(top + 1.2, y + 1.0, t) - 4.0 * sag * t * (1.0 - t);
            let n = 14;
            for k in 0..n {
                let (s, t) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                bar(b, mix3(from, to, s) + UP * hang(s), mix3(from, to, t) + UP * hang(t), thick, 5);
            }
            let n = (far / step) as i32;
            for k in 1..n {
                let t = k as f32 / n as f32;
                let low = mix(deck, y, t);
                if hang(t) - low > 4.2 {
                    let p = mix3(from, to, t);
                    bar(b, p + UP * (low + 0.6), p + UP * hang(t), rope, 3);
                }
            }
        }
    }
    if span > 330.0 {
        // The truss that keeps the deck stiff.
        let deep = clamp(0.0042 * span + 2.2, 3.6, 8.0);
        let n = (span / clamp(span / 60.0, 11.0, 18.0)) as i32;
        b.ink(mat::WORK, color);
        for o in [q[10] - 0.4, q[11] + 0.4] {
            for k in 0..n {
                let (s, t) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                let (y0, y1) = (l.deck(s) - 1.0, l.deck(t) - 1.0);
                bar(b, l.at(s, o, y0), l.at(s, o, y0 - deep), 0.38, 3);
                let (y2, y3) = if k & 1 == 0 { (y0, y1 - deep) } else { (y0 - deep, y1) };
                bar(b, l.at(s, o, y2), l.at(t, o, y3), 0.38, 3);
                bar(b, l.at(s, o, y0 - deep), l.at(t, o, y1 - deep), 0.62, 4);
            }
        }
    }
}

/// Towers with straight stays that spread from them like a fan.
fn stayed(b: &mut Bench, q: &Work, color: u32) {
    let l = Line::of(q);
    let (top, span) = (q[9], l.span);
    let one = q[14] > 0.5;
    let wide = q[11] - q[10];
    let mid = (q[10] + q[11]) * 0.5;
    // Wide ones stand on two posts, the others lean together over the road.
    let lean = wide < 34.0 || one;
    let la = 0.0052 * span + 1.5;
    let lw = 0.0036 * span + 1.2;
    let ends: [(f32, f32, f32, bool); 2] = [(0.0, q[7], q[5], false), (1.0, q[8], q[6], true)];
    for (t, foot, deck, second) in ends {
        if one && second {
            continue;
        }
        let high = top - deck;
        b.ink(mat::WORK, color);
        // Where the legs meet, and how far out a leg is at a height.
        let knot = if lean { deck + high * 0.56 } else { top };
        let out = |y: f32| {
            let r = wide * 0.5 + lw + 1.6;
            if !lean {
                return r + 1.0;
            }
            if y < deck { mix(r * 0.62, r, sat((y - foot) / max(deck - foot, 1.0))) } else { r * (1.0 - sat((y - deck) / (knot - deck))) }
        };
        for s in [-1.0f32, 1.0] {
            for (y0, y1, k) in [(foot, deck, 1.15f32), (deck, knot, 1.0)] {
                post(b, l.at(t, mid + s * out(y0), y0), l.at(t, mid + s * out(y1), y1), l.u * (la * k), l.n * (lw * k), if y0 < deck { 0.9 } else { 0.86 });
            }
        }
        if lean {
            post(b, l.at(t, mid, knot - 2.0 * lw), l.at(t, mid, top), l.u * (la * 0.86), l.n * (lw * 1.15), 0.8);
        } else {
            for e in [0.55f32, 0.93] {
                let y = deck + high * e;
                post(b, l.at(t, mid, y - 3.4), l.at(t, mid, y), l.u * (la * 0.6), l.n * out(y), 1.0);
            }
        }
        post(b, l.at(t, mid, deck - 6.0), l.at(t, mid, deck - 2.0), l.u * (la * 0.7), l.n * out(deck), 1.0);
        // Two planes of stays to each side.
        b.ink(mat::WORK, 0xc9cac6);
        let n = (span * if one { 0.6 } else { 0.5 } / 15.0).clamp(6.0, 20.0) as i32;
        let (e, ye) = end(q, second);
        let from = l.at(t, 0.0, 0.0);
        let back = (e - from).len();
        let way = if second { -1.0 } else { 1.0 };
        for side in [-1.0f32, 1.0] {
            let o = if side < 0.0 { q[10] - 0.6 } else { q[11] + 0.6 };
            for k in 1..=n {
                let s = k as f32 / n as f32;
                let y = mix(deck + high * 0.60, top - 0.02 * high - 1.0, s);
                let head = l.at(t, mid + if lean { side * lw * 0.8 } else { side * out(y) }, y);
                let far = t + way * s * if one { 0.94 } else { 0.485 };
                bar(b, head, l.at(far, o, l.deck(far) + 0.6), 0.10 + 0.00009 * span, 3);
                if back > 20.0 {
                    let p = mix3(from, e, s * 0.97) + l.n * o;
                    bar(b, head, p + UP * (mix(deck, ye, s * 0.97) + 0.6), 0.10 + 0.00009 * span, 3);
                }
            }
        }
    }
}

/// Two ribs from bank to bank. The deck hangs from them, or stands on them when they stay below it.
fn arched(b: &mut Bench, q: &Work, color: u32) {
    let l = Line::of(q);
    let (span, under) = (l.span, q[0] > 3.5);
    let crown = if under { l.deck(0.5) - 2.6 } else { q[9] };
    let (sa, sb) = if under { (max(q[7] + 3.0, 2.0), max(q[8] + 3.0, 2.0)) } else if span > 300.0 { (max(q[7] + 4.0, l.ya * 0.28), max(q[8] + 4.0, l.yb * 0.28)) } else { (l.ya - 1.0, l.yb - 1.0) };
    let rib = |t: f32| mix(sa, sb, t) + (crown - (sa + sb) * 0.5) * 4.0 * t * (1.0 - t);
    // Large ones are of lattice, and deeper at the feet.
    let large = span > 240.0;
    let deep = |t: f32| (0.016 + 0.062 * (2.0 * t - 1.0) * (2.0 * t - 1.0)) * span * if under { 0.7 } else { 1.0 };
    let r = 0.0021 * span + 0.35;
    let n = if large { 28 } else { 18 };
    let sides = [q[10] - 0.8 - r, q[11] + 0.8 + r];
    b.ink(mat::WORK, color);
    for o in sides {
        for k in 0..n {
            let (s, t) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (p, e) = (l.at(s, o, rib(s)), l.at(t, o, rib(t)));
            bar(b, p, e, r, 4);
            if large {
                let (p1, e1) = (p - UP * deep(s), e - UP * deep(t));
                bar(b, p1, e1, r, 4);
                bar(b, p, p1, r * 0.55, 4);
                let (f, g) = if s < 0.5 { (p1, e) } else { (p, e1) };
                bar(b, f, g, r * 0.5, 4);
            }
            // What carries the deck.
            let (y, d) = (rib(s) - if large && !under { deep(s) } else { 0.0 }, l.deck(s));
            if k > 0 && y - d > 3.0 {
                bar(b, l.at(s, o, d), l.at(s, o, y), 0.16 + 0.0004 * span, 4);
            } else if k > 0 && d - rib(s) > 5.0 {
                bar(b, l.at(s, o, d - 1.5), l.at(s, o, rib(s)), 0.5 + 0.0016 * span, 4);
            }
        }
    }
    // From rib to rib, where no road goes through.
    for k in 0..n {
        let (s, t) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let free = |t: f32| rib(t) - l.deck(t) > 9.0 || rib(t) - l.deck(t) < -4.0;
        if !free(s) || !free(t) {
            continue;
        }
        bar(b, l.at(s, sides[0], rib(s)), l.at(s, sides[1], rib(s)), r * 0.55, 4);
        bar(b, l.at(s, sides[0], rib(s)), l.at(t, sides[1], rib(t)), r * 0.42, 3);
        bar(b, l.at(s, sides[1], rib(s)), l.at(t, sides[0], rib(t)), r * 0.42, 3);
    }
    if span > 420.0 && !under {
        // Gates of stone at both ends.
        b.ink(mat::WORK, 0xb09a78);
        for (t, foot, deck) in [(-0.012f32, q[7], q[5]), (1.012, q[8], q[6])] {
            for s in [-1.0f32, 1.0] {
                let o = if s < 0.0 { sides[0] - 6.0 } else { sides[1] + 6.0 };
                post(b, l.at(t, o, foot), l.at(t, o, deck), l.u * 11.0, l.n * 6.5, 0.92);
                post(b, l.at(t, o, deck), l.at(t, o, deck + 36.0), l.u * 8.0, l.n * 5.0, 0.9);
                post(b, l.at(t, o, deck + 36.0), l.at(t, o, deck + 38.0), l.u * 8.4, l.n * 5.6, 0.8);
            }
        }
    }
}

/// A truss that is high over its two piers and low between them.
fn trussed(b: &mut Bench, q: &Work, color: u32) {
    let l = Line::of(q);
    let span = l.span;
    b.ink(mat::WORK, 0xa09c92);
    for (t, foot, deck) in [(0.0f32, q[7], q[5]), (1.0, q[8], q[6])] {
        for o in [q[10] - 1.0, q[11] + 1.0] {
            post(b, l.at(t, o, foot), l.at(t, o, deck - 1.5), l.u * (0.009 * span + 1.2), l.n * 3.4, 0.8);
        }
    }
    b.ink(mat::WORK, color);
    let (ea, eb) = (end(q, false), end(q, true));
    let (ba, bb) = ((ea.0 - l.a).len() / span, (eb.0 - l.at(1.0, 0.0, 0.0)).len() / span);
    let high = max(q[9] - (l.ya + l.yb) * 0.5, 8.0);
    let low = max(high * 0.24, 6.5);
    // How high it is over the deck, `t` of the way.
    let up = |t: f32| {
        let d = min(abs(t), abs(t - 1.0)) / if t < 0.0 { max(ba, 0.05) } else if t > 1.0 { max(bb, 0.05) } else { 0.5 };
        let e = 1.0 - min(d, 1.0);
        low + (high - low) * e * mix(e, 1.0, 0.45)
    };
    let deck = |t: f32| if t < 0.0 { mix(l.ya, ea.1, min(-t / max(ba, 0.01), 1.0)) } else if t > 1.0 { mix(l.yb, eb.1, min((t - 1.0) / max(bb, 0.01), 1.0)) } else { l.deck(t) };
    let r = 0.0016 * span + 0.35;
    let panel = clamp(span / 26.0, 9.0, 20.0) / span;
    for (from, to) in [(-ba, 0.0f32), (0.0, 1.0), (1.0, 1.0 + bb)] {
        let n = ((to - from) / panel + 0.5) as i32 & !1;
        for k in 0..n {
            let (s, t) = (mix(from, to, k as f32 / n as f32), mix(from, to, (k + 1) as f32 / n as f32));
            for o in [q[10] - 0.8, q[11] + 0.8] {
                let (p0, p1) = (l.at(s, o, deck(s) - 1.0), l.at(t, o, deck(t) - 1.0));
                let (h0, h1) = (l.at(s, o, deck(s) + up(s)), l.at(t, o, deck(t) + up(t)));
                bar(b, h0, h1, r, 4);
                bar(b, p0, h0, if k == 0 && from >= 0.0 { r * 1.5 } else { r * 0.7 }, 4);
                let (e, f) = if k & 1 == 0 { (p0, h1) } else { (h0, p1) };
                bar(b, e, f, r * 0.75, 4);
            }
            let (x0, x1) = (l.at(s, q[10] - 0.8, deck(s) + up(s)), l.at(s, q[11] + 0.8, deck(s) + up(s)));
            bar(b, x0, x1, r * 0.6, 3);
            bar(b, x0, l.at(t, q[11] + 0.8, deck(t) + up(t)), r * 0.45, 3);
        }
    }
}

/// A tower: lattice, a shaft with a house on it, or one of the odd ones.
fn tower(b: &mut Bench, q: &Work, color: u32) {
    let foot = v3(q[1], q[7], q[2]);
    let h = q[9] - q[7];
    let (c, s) = (q[3], q[4]);
    let at = |a: f32, e: f32, y: f32| foot + v3(a * c - e * s, y, a * s + e * c);
    let round = |r: f32, t: f32, y: f32| at(r * cos(t), r * sin(t), y);
    let (up, wide) = (q[10] * h, q[11] * h);
    let striped = color == 1;
    let paint = |b: &mut Bench, y: f32| b.ink(mat::WORK, if !striped { color } else if ((y / h * 7.0) as i32) & 1 == 0 { RED } else { WHITE });
    // The house: a dark band of windows between two light rims.
    let house = |b: &mut Bench, y: f32, r: f32, tall: f32, ball: bool, pale: u32| {
        if ball {
            let n = 9;
            for k in 0..n {
                let g = |k: i32| {
                    let t = PI * clamp(k as f32 / n as f32, 0.01, 0.99);
                    (r * sin(t), y - r * cos(t))
                };
                if k == 4 {
                    b.ink(mat::TOWER, 0x2f3a44);
                } else {
                    b.ink(mat::WORK, pale);
                }
                turned(b, foot, &[g(k), g(k + 1)], 20);
            }
            return;
        }
        b.ink(mat::WORK, pale);
        turned(b, foot, &[(r * 0.42, y - tall * 0.95), (r * 0.94, y - tall * 0.38), (r, y - tall * 0.30)], 20);
        b.ink(mat::TOWER, 0x2f3a44);
        turned(b, foot, &[(r, y - tall * 0.30), (r * 1.02, y)], 20);
        b.ink(mat::WORK, pale);
        turned(b, foot, &[(r * 1.05, y), (r * 1.05, y + tall * 0.10), (r * 0.86, y + tall * 0.14), (r * 0.84, y + tall * 0.36), (r * 0.58, y + tall * 0.42), (r * 0.55, y + tall * 0.62), (r * 0.18, y + tall * 0.72)], 20);
    };
    match q[0] as i32 {
        11 => {
            // Four legs that lean together, more and more upright.
            let base = 0.128 * h;
            let half = |y: f32| base * exp_neg(y / h * 4.6) * (1.0 - 0.25 * y / h) + 0.0075 * h * (1.0 - 0.55 * y / h);
            let n = 17;
            let level = |k: i32| {
                let t = k as f32 / n as f32;
                h * 0.90 * (t * 0.72 + t * t * 0.28)
            };
            for k in 0..n {
                let (y0, y1) = (level(k), level(k + 1));
                paint(b, (y0 + y1) * 0.5);
                let r = 0.0032 * h * (1.0 - 0.72 * y0 / h) + 0.12;
                let p = |i: usize, y: f32| at([1.0f32, 1.0, -1.0, -1.0][i & 3] * half(y), [1.0f32, -1.0, -1.0, 1.0][i & 3] * half(y), y);
                for i in 0..4 {
                    bar(b, p(i, y0), p(i, y1), r, 4);
                    bar(b, p(i, y1), p(i + 1, y1), r * 0.55, 3);
                    let (a, e, f, g) = (p(i, y0), p(i + 1, y0), p(i, y1), p(i + 1, y1));
                    if k < 3 {
                        // An arch at the foot instead of a cross, and thinner pieces between.
                        let m = (f + g) * 0.5;
                        bar(b, a, m, r * 0.6, 3);
                        bar(b, e, m, r * 0.6, 3);
                        bar(b, (a + f) * 0.5, (a + m) * 0.5, r * 0.45, 3);
                        bar(b, (e + g) * 0.5, (e + m) * 0.5, r * 0.45, 3);
                    } else {
                        bar(b, a, g, r * 0.5, 3);
                        bar(b, e, f, r * 0.5, 3);
                    }
                }
            }
            if up > 0.0 {
                for (y, r) in [(up, wide), (up * 1.66, wide * 0.55)] {
                    if y < h * 0.86 {
                        let r = max(r, half(y) * 1.25);
                        let (lo, hi) = (at(0.0, 0.0, y - r * 0.32), at(0.0, 0.0, y + r * 0.32));
                        let (u, w) = (at(r, 0.0, 0.0) - foot, at(0.0, r, 0.0) - foot);
                        b.ink(mat::TOWER, 0x38434c);
                        post(b, lo, hi, u * 0.97, w * 0.97, 1.0);
                        b.ink(mat::WORK, WHITE);
                        post(b, lo - UP * (r * 0.16), lo, u * 0.85, w * 0.85, 1.18);
                        post(b, hi, hi + UP * (r * 0.12), u, w, 1.0);
                    }
                }
            }
            mast(b, foot, h * 0.90, h, 0.0052 * h, 0.0014 * h);
        }
        12 => {
            // A shaft of concrete that starts wide, a house, and a mast above.
            let r = |y: f32| h * (0.010 + 0.0075 * (1.0 - y / h) + 0.020 * exp_neg(y / h * 9.0));
            b.ink(mat::WORK, color);
            let end = up + (h - up) * 0.30;
            let mut p = [(0.0f32, 0.0f32); 13];
            for (k, e) in p.iter_mut().enumerate() {
                let t = k as f32 / 12.0;
                let y = end * t * mix(t, 1.0, 0.6);
                *e = (r(y), y - if k == 0 { 6.0 } else { 0.0 });
            }
            turned(b, foot, &p, 18);
            let tall = min(wide * 1.5, h * 0.11);
            house(b, up, wide, tall, q[12] > 0.5, 0xd2cfc6);
            if h > 480.0 {
                // The tallest have a smaller one above, and fins at the foot.
                house(b, up + (h - up) * 0.29, wide * 0.42, tall * 0.4, false, 0xd2cfc6);
                b.ink(mat::WORK, color);
                for i in 0..3 {
                    let t = TAU * i as f32 / 3.0;
                    let (u, w) = (round(1.0, t, 0.0) - foot, round(1.0, t + PI * 0.5, 0.0) - foot);
                    post(b, foot + u * (r(0.0) * 1.25) - UP * 6.0, foot + u * r(up * 0.86) + UP * (up * 0.86), u * (h * 0.024), w * (h * 0.006), 0.35);
                }
            }
            mast(b, foot, end - 1.0, h, r(end) * 0.72, h * 0.0022);
        }
        13 => {
            // A slim mast that ropes keep upright.
            mast(b, foot, 0.0, h * 0.5, 1.5, 1.4);
            mast(b, foot, h * 0.5, h, 1.4, 0.7);
            b.ink(mat::WORK, 0x9a9c9c);
            for k in 1..=4 {
                for i in 0..3 {
                    bar(b, at(0.0, 0.0, h * 0.235 * k as f32), round(h * if k > 2 { 0.62 } else { 0.36 }, TAU * i as f32 / 3.0 + 0.4, -2.0), 0.13, 3);
                }
            }
        }
        14 => {
            // Slim, all lattice, three-sided at the foot and round above.
            let r = |y: f32| if y < h * 0.55 { mix(0.056 * h, 0.027 * h, (y / (h * 0.55)).sqrt()) } else { mix(0.027 * h, 0.017 * h, (y / h - 0.55) / 0.23) };
            let p = |i: i32, y: f32| {
                let t = TAU * i as f32 / 12.0;
                let k = 1.0 - 0.22 * (1.0 - cos(3.0 * t)) * 0.5 * (1.0 - smooth(0.0, 0.42 * h, y));
                round(r(y) * k, t, y)
            };
            let n = 26;
            for k in 0..n {
                let (y0, y1) = (h * 0.78 * k as f32 / n as f32, h * 0.78 * (k + 1) as f32 / n as f32);
                b.ink(mat::WORK, color);
                for i in 0..12 {
                    bar(b, p(i, y0), p(i, y1), 0.95, 4);
                    bar(b, p(i, y1), p(i + 1, y1), 0.45, 3);
                    let (e, f) = if (i + k) & 1 == 0 { (p(i, y0), p(i + 1, y1)) } else { (p(i + 1, y0), p(i, y1)) };
                    bar(b, e, f, 0.5, 3);
                }
            }
            b.ink(mat::WORK, 0x8b949a);
            turned(b, foot, &[(0.013 * h, 0.0), (0.010 * h, h * 0.78)], 12);
            house(b, up, wide * 0.86, 0.055 * h, false, 0xd8dcde);
            house(b, h * 0.70, wide * 0.62, 0.045 * h, false, 0xd8dcde);
            mast(b, foot, h * 0.78, h, 0.0068 * h, 0.0035 * h);
        }
        15 => {
            // Balls on three columns, with legs that lean against them.
            b.ink(mat::WORK, 0xb7b4ae);
            for i in 0..3 {
                let t = TAU * i as f32 / 3.0 + 0.3;
                bar(b, round(0.017 * h, t, -4.0), round(0.017 * h, t, h * 0.60), 0.0095 * h, 12);
                bar(b, round(0.125 * h, t, -4.0), round(0.03 * h, t, h * 0.20), 0.0075 * h, 10);
            }
            house(b, h * 0.20, 0.0535 * h, 0.0, true, color);
            house(b, up, wide, 0.0, true, color);
            for k in 0..5 {
                house(b, h * (0.285 + 0.052 * k as f32), 0.0128 * h, 0.0, true, color);
            }
            b.ink(mat::WORK, 0xb7b4ae);
            turned(b, foot, &[(0.010 * h, h * 0.60), (0.008 * h, h * 0.76)], 12);
            house(b, h * 0.733, 0.0165 * h, 0.0, true, color);
            mast(b, foot, h * 0.75, h, 0.0055 * h, 0.0012 * h);
        }
        16 => {
            // Straight bars that lean around, so that it is narrow above the middle.
            let (lo, hi, tall) = (0.056 * h, 0.040 * h, h * if h > 300.0 { 0.75 } else { 0.92 });
            let n = 24;
            b.ink(mat::WORK, color);
            let p = |i: i32, t: f32| {
                let a = TAU * i as f32 / n as f32;
                mix3(round(lo, a, 0.0), round(hi, a + 1.95, tall), t)
            };
            for i in 0..n {
                bar(b, p(i, 0.0), p(i, 1.0), 0.0016 * h + 0.10, 5);
            }
            let rings = 26;
            for k in 1..=rings {
                let t = k as f32 / rings as f32;
                for i in 0..n {
                    bar(b, p(i, t), p(i + 1, t), 0.0007 * h + 0.08, 3);
                }
            }
            b.ink(mat::TOWER, 0x46525c);
            turned(b, foot, &[(0.0135 * h, 0.0), (0.0135 * h, tall)], 14);
            for (e, f, k) in [(0.0f32, 0.10f32, 0.80f32), (0.30, 0.38, 0.70), (0.86, 0.985, 0.90)] {
                let r = |t: f32| (p(0, t) - at(0.0, 0.0, t * tall)).len() * k;
                turned(b, foot, &[(r(e), e * tall), (r((e + f) * 0.5), (e + f) * 0.5 * tall), (r(f), f * tall), (0.0, f * tall + 0.5)], 24);
            }
            if h > 300.0 {
                mast(b, foot, tall, h, 0.0075 * h, 0.0014 * h);
            }
        }
        17 => {
            // A saucer on three pairs of legs.
            b.ink(mat::WORK, color);
            for i in 0..3 {
                for s in [-1.0f32, 1.0] {
                    let t = TAU * i as f32 / 3.0;
                    let g = |y: f32| {
                        let k = y / up;
                        round(h * (0.028 + 0.075 * (1.0 - k) * (1.0 - k) + 0.040 * smooth(0.66, 1.0, k)), t + s * (0.10 + 0.32 * smooth(0.5, 1.0, k)), y)
                    };
                    for k in 0..8 {
                        bar(b, g(up * k as f32 / 8.0), g(up * (k + 1) as f32 / 8.0), 0.0095 * h, 6);
                    }
                }
            }
            turned(b, foot, &[(0.017 * h, 0.0), (0.017 * h, up)], 10);
            turned(b, foot, &[(0.075 * h, 0.155 * h), (0.092 * h, 0.17 * h), (0.092 * h, 0.185 * h), (0.02 * h, 0.195 * h)], 20);
            turned(b, foot, &[(wide * 0.36, up - 0.028 * h), (wide * 0.96, up - 0.004 * h), (wide, up)], 28);
            b.ink(mat::TOWER, 0x35404a);
            turned(b, foot, &[(wide * 0.80, up), (wide * 0.84, up + 0.022 * h)], 28);
            b.ink(mat::WORK, color);
            turned(b, foot, &[(wide * 0.96, up + 0.022 * h), (wide * 0.94, up + 0.030 * h), (wide * 0.42, up + 0.052 * h), (wide * 0.10, up + 0.078 * h)], 28);
            turned(b, foot, &[(0.012 * h, up + 0.06 * h), (0.004 * h, h)], 6);
        }
        18 => {
            // An arch as wide as it is high, a chain upside down, three-sided and slim at the top.
            let n = 44;
            let g = |t: f32| {
                // From one foot to the other, as a hanging chain has it.
                let x = 2.0 * t - 1.0;
                let e = |x: f32| (exp_neg(3.0 - 3.0 * abs(x)) + exp_neg(3.0 + 3.0 * abs(x))) * 0.5;
                let k = (e(x) - e(0.0)) / (e(1.0) - e(0.0));
                at(0.0, x * h * 0.475, h * 0.987 * (1.0 - k) - 1.0)
            };
            b.ink(mat::ALLOY, color);
            for k in 0..n {
                let (s, t) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                let size = |t: f32| h * mix(0.0165, 0.050, abs(2.0 * t - 1.0) * abs(2.0 * t - 1.0) * abs(2.0 * t - 1.0));
                let side = |t: f32, i: i32| {
                    let d = (g(min(t + 0.01, 1.0)) - g(max(t - 0.01, 0.0))).norm();
                    let w = at(1.0, 0.0, 0.0) - foot;
                    let out = w.cross(d).norm();
                    let out = if out.y < 0.0 { -out } else { out };
                    // A flat side looks outwards, an edge inwards.
                    g(t) + [w * 0.5 + out * 0.29, w * -0.5 + out * 0.29, out * -0.58][(i % 3) as usize] * size(t)
                };
                for i in 0..3 {
                    b.flat(side(s, i), side(s, i + 1), side(t, i + 1), side(t, i));
                }
            }
        }
        19 => {
            // A pyramid, a little worn, with steps in its sides.
            let half = 0.787 * h;
            b.ink(mat::STONE, color);
            let n = 26;
            for k in 0..n {
                let (y0, y1) = (h * k as f32 / n as f32, h * (k + 1) as f32 / n as f32);
                let r0 = half * (1.0 - y0 / h);
                let (u, w) = (at(1.0, 0.0, 0.0) - foot, at(0.0, 1.0, 0.0) - foot);
                post(b, foot + UP * (y0 - if k == 0 { 8.0 } else { 0.0 }), foot + UP * y1, u * r0, w * r0, (r0 - half / n as f32 * 0.7) / r0);
            }
        }
        20 => {
            // An obelisk.
            b.ink(mat::WORK, color);
            let (u, w) = (at(1.0, 0.0, 0.0) - foot, at(0.0, 1.0, 0.0) - foot);
            post(b, foot - UP * 4.0, foot + UP * (h * 0.90), u * (h * 0.050), w * (h * 0.050), 0.64);
            post(b, foot + UP * (h * 0.90), foot + UP * h, u * (h * 0.032), w * (h * 0.032), 0.02);
        }
        21 => liberty(b, foot, h / 93.0, c, s),
        22 => redeemer(b, foot, h / 38.0, c, s),
        23 => {
            // A wheel to ride in, on legs that lean against its axle.
            let r = 0.47 * h;
            let hub = h - r;
            let n = 40;
            let rim = |k: i32, r: f32, e: f32| {
                let t = TAU * k as f32 / n as f32;
                at(r * cos(t), e, hub + r * sin(t))
            };
            b.ink(mat::WORK, color);
            for k in 0..n {
                for e in [-0.014f32, 0.014] {
                    bar(b, rim(k, r, e * h), rim(k + 1, r, e * h), 0.0036 * h, 4);
                }
                bar(b, rim(k, r * 0.955, 0.0), rim(k + 1, r * 0.955, 0.0), 0.0030 * h, 3);
                bar(b, rim(k, r, -0.014 * h), rim(k, r * 0.955, 0.0), 0.0018 * h, 3);
                bar(b, rim(k, r, 0.014 * h), rim(k, r * 0.955, 0.0), 0.0018 * h, 3);
                if k & 1 == 0 {
                    bar(b, at(0.0, if k & 2 == 0 { -0.02 } else { 0.02 } * h, hub), rim(k, r * 0.955, 0.0), 0.0007 * h + 0.05, 3);
                }
            }
            for e in [-1.0f32, 1.0] {
                for a in [-0.17f32, 0.17] {
                    bar(b, at(0.0, e * 0.034 * h, hub), at(a * h, e * 0.20 * h, -3.0), 0.0085 * h, 8);
                }
            }
            bar(b, at(0.0, -0.04 * h, hub), at(0.0, 0.04 * h, hub), 0.014 * h, 10);
            for k in 0..n / 5 * 4 {
                let t = TAU * k as f32 / (n / 5 * 4) as f32;
                let p = at(r * 1.045 * cos(t), 0.0, hub + r * 1.045 * sin(t));
                let g = 0.0135 * h;
                b.ink(mat::TOWER, 0x4a5a66);
                turned(b, p, &[(g * 0.5, -g), (g, -g * 0.4), (g, g * 0.4), (g * 0.5, g), (0.0, g * 1.05)], 6);
            }
        }
        24 => sails(b, foot, h / 65.0, c, s),
        25 => bowl(b, foot, h / 48.0, c, s),
        26 => {
            // Eight cups upon each other over a foot that gets narrower, and a needle.
            let (u, w) = (at(1.0, 0.0, 0.0) - foot, at(0.0, 1.0, 0.0) - foot);
            let k = h / 508.0;
            // With its corners cut off.
            let part = |b: &mut Bench, y0: f32, y1: f32, r0: f32, r1: f32| {
                let g = |i: usize, r: f32| {
                    let (a, e) = [(1.0f32, 0.72f32), (0.72, 1.0), (-0.72, 1.0), (-1.0, 0.72), (-1.0, -0.72), (-0.72, -1.0), (0.72, -1.0), (1.0, -0.72)][i & 7];
                    u * (a * r) + w * (e * r)
                };
                for i in 0..8 {
                    b.flat(foot + g(i + 1, r0 * k) + UP * (y0 * k), foot + g(i, r0 * k) + UP * (y0 * k), foot + g(i, r1 * k) + UP * (y1 * k), foot + g(i + 1, r1 * k) + UP * (y1 * k));
                }
                for i in 1..7 {
                    b.tri(corner(foot + g(0, r1 * k) + UP * (y1 * k), UP, 0.5, 0.5), corner(foot + g(i, r1 * k) + UP * (y1 * k), UP, 0.5, 0.5), corner(foot + g(i + 1, r1 * k) + UP * (y1 * k), UP, 0.5, 0.5));
                }
            };
            b.ink(mat::TOWER, color);
            part(b, -4.0, 110.0, 32.0, 23.0);
            for i in 0..8 {
                let y = 112.0 + 34.0 * i as f32;
                b.ink(mat::TOWER, color);
                part(b, y, y + 31.5, 20.5, 25.6);
                b.ink(mat::WORK, 0xa9b0a2);
                part(b, y + 31.5, y + 34.0, 26.6, 21.0);
            }
            b.ink(mat::TOWER, color);
            part(b, 384.0, 428.0, 16.0, 14.0);
            b.ink(mat::WORK, 0xa9b0a2);
            part(b, 428.0, 440.0, 11.5, 9.5);
            part(b, 440.0, 451.0, 7.0, 6.0);
            turned(b, foot, &[(3.2 * k, 451.0 * k), (2.4 * k, 480.0 * k), (0.4 * k, h)], 8);
        }
        27 => bascule(b, foot, c, s),
        28 => {
            // Three wings of round shafts, each shaft ending higher than the one before, round and round to a needle.
            let k = h / 828.0;
            let glass = |b: &mut Bench, p: V3, r: f32, y: f32| {
                b.ink(mat::TOWER, color);
                turned(b, p, &[(r * 1.04, -5.0), (r, y * 0.4), (r * 0.97, y)], 10);
                b.ink(mat::WORK, 0xb4bac0);
                turned(b, p, &[(r * 0.97, y), (r * 0.90, y + 3.5 * k), (0.0, y + 3.6 * k)], 10);
            };
            for i in 0..3 {
                let t = TAU * i as f32 / 3.0;
                for (j, (d, y)) in [(48.0f32, 95.0f32), (37.0, 205.0), (26.0, 335.0), (15.0, 470.0)].iter().enumerate() {
                    glass(b, round(d * k, t, 0.0), (9.6 - 0.35 * j as f32) * k, (y + 42.0 * i as f32) * k);
                }
                // What joins the shafts of a wing.
                b.ink(mat::TOWER, color);
                let (u, w) = (round(1.0, t, 0.0) - foot, round(1.0, t + PI * 0.5, 0.0) - foot);
                post(b, foot + u * (21.0 * k) - UP * 5.0, foot + u * (21.0 * k) + UP * ((90.0 + 42.0 * i as f32) * k), u * (24.0 * k), w * (7.0 * k), 1.0);
            }
            glass(b, foot, 11.5 * k, 590.0 * k);
            b.ink(mat::WORK, 0xb4bac0);
            turned(b, foot, &[(8.6 * k, 590.0 * k), (8.2 * k, 636.0 * k), (6.0 * k, 640.0 * k), (5.6 * k, 688.0 * k), (3.6 * k, 692.0 * k), (3.2 * k, 742.0 * k), (1.8 * k, 746.0 * k), (0.4 * k, h)], 10);
        }
        29 => {
            // A needle of glass whose sides turn as they rise.
            let n = 44;
            let g = |i: i32, y: f32| {
                let t = y / h;
                let r = wide * (0.80 + 1.05 * t - 1.0 * t * t) * (1.0 - t * t * t * t) * if i & 1 == 0 { 1.0 } else { 0.80 };
                round(max(r, 0.15), TAU * i as f32 / 10.0 + q[10] * TAU * t, y)
            };
            b.ink(mat::TOWER, color);
            for k in 0..n {
                let (y0, y1) = (h * k as f32 / n as f32, h * (k + 1) as f32 / n as f32);
                for i in 0..10 {
                    b.flat(g(i + 1, y0), g(i, y0), g(i, y1), g(i + 1, y1));
                }
            }
        }
        _ => {}
    }
}

/// A figure of copper with a torch, on a foot of stone. `k` is how large it is, one for that of New York.
fn liberty(b: &mut Bench, foot: V3, k: f32, c: f32, s: f32) {
    // Forwards, to its left, and up.
    let at = |a: f32, e: f32, y: f32| foot + v3(a * c - e * s, 0.0, a * s + e * c) * k + UP * (y * k);
    let (u, w) = (at(1.0, 0.0, 0.0) - foot, at(0.0, 1.0, 0.0) - foot);
    b.ink(mat::WORK, 0xa79a86);
    for t in 0..11 {
        // A star of eleven points under everything.
        let g = |i: i32| {
            let a = TAU * i as f32 / 22.0;
            let r = if i & 1 == 0 { 42.0 } else { 31.0 };
            (r * cos(a), r * sin(a))
        };
        let (p, q, r) = (g(2 * t), g(2 * t + 1), g(2 * t + 2));
        for (e, f) in [(p, q), (q, r)] {
            b.flat(at(f.0, f.1, -3.0), at(e.0, e.1, -3.0), at(e.0, e.1, 9.0), at(f.0, f.1, 9.0));
            b.tri(corner(at(0.0, 0.0, 9.0), UP, 0.0, 0.0), corner(at(e.0, e.1, 9.0), UP, 0.0, 0.0), corner(at(f.0, f.1, 9.0), UP, 0.0, 0.0));
        }
    }
    post(b, at(0.0, 0.0, 9.0), at(0.0, 0.0, 19.0), u * 14.0, w * 14.0, 0.80);
    post(b, at(0.0, 0.0, 19.0), at(0.0, 0.0, 43.0), u * 9.6, w * 9.6, 0.84);
    post(b, at(0.0, 0.0, 43.0), at(0.0, 0.0, 47.0), u * 9.2, w * 9.2, 0.94);
    b.ink(mat::WORK, 0x82ad9b);
    // A robe in folds.
    let robe = [(47.0f32, 5.3f32, 5.0f32), (52.0, 4.9, 4.8), (59.0, 4.2, 4.4), (66.0, 3.7, 4.1), (71.0, 3.3, 4.2), (74.6, 2.9, 4.3), (76.4, 1.9, 2.6), (77.4, 1.1, 1.2), (78.4, 1.0, 1.0)];
    let g = |i: i32, r: &(f32, f32, f32)| {
        let t = TAU * i as f32 / 24.0;
        let f = 1.0 + 0.075 * cos(PI * i as f32) * smooth(76.0, 70.0, r.0);
        at(r.1 * f * cos(t), r.2 * f * sin(t), r.0)
    };
    for j in 0..robe.len() - 1 {
        for i in 0..24 {
            b.flat(g(i + 1, &robe[j]), g(i, &robe[j]), g(i, &robe[j + 1]), g(i + 1, &robe[j + 1]));
        }
    }
    b.ball(at(0.1, 0.0, 80.0), v3(1.75, 2.15, 1.75) * k, 7);
    for i in 0..7 {
        // The crown.
        let t = PI * (i as f32 + 0.5) / 7.0;
        bar(b, at(0.2, 1.7 * cos(t), 80.6 + 1.7 * sin(t)), at(0.6, 4.3 * cos(t), 80.6 + 4.0 * sin(t)), 0.24 * k, 3);
    }
    // The right arm holds the torch up, the left one a tablet.
    b.rod(at(0.3, -3.4, 74.0), at(0.7, -4.6, 86.2), 1.35 * k, 0.8 * k, 8);
    turned(b, at(0.7, -4.6, 0.0), &[(0.5 * k, 86.0 * k), (0.6 * k, 87.6 * k), (1.7 * k, 88.4 * k), (1.7 * k, 89.0 * k)], 10);
    b.rod(at(0.4, 3.6, 74.0), at(2.6, 4.2, 67.6), 1.35 * k, 1.0 * k, 8);
    post(b, at(3.3, 3.4, 66.0), at(2.6, 3.4, 73.0), u * 0.45, w * 2.0, 1.0);
    b.ink(mat::LAMP, 0xd9a23c);
    turned(b, at(0.7, -4.6, 0.0), &[(1.0 * k, 89.0 * k), (1.4 * k, 90.2 * k), (0.7 * k, 91.8 * k), (0.05 * k, 93.0 * k)], 8);
}
/// A figure with its arms spread wide, on a small foot.
fn redeemer(b: &mut Bench, foot: V3, k: f32, c: f32, s: f32) {
    let at = |a: f32, e: f32, y: f32| foot + v3(a * c - e * s, 0.0, a * s + e * c) * k + UP * (y * k);
    let (u, w) = (at(1.0, 0.0, 0.0) - foot, at(0.0, 1.0, 0.0) - foot);
    b.ink(mat::WORK, 0x8f8a80);
    post(b, at(0.0, 0.0, -4.0), at(0.0, 0.0, 7.2), u * 4.2, w * 4.2, 0.74);
    post(b, at(0.0, 0.0, 7.2), at(0.0, 0.0, 8.0), u * 3.5, w * 3.5, 1.0);
    b.ink(mat::WORK, 0xd2cdc0);
    let robe = [(8.0f32, 2.3f32, 2.9f32), (13.0, 2.0, 2.5), (20.0, 1.8, 2.3), (26.0, 1.8, 2.5), (30.0, 1.75, 2.9), (32.4, 1.4, 2.5), (33.4, 0.8, 1.1), (34.2, 0.75, 0.8)];
    let g = |i: i32, r: &(f32, f32, f32)| {
        let t = TAU * i as f32 / 20.0;
        let f = 1.0 + 0.07 * cos(PI * i as f32) * smooth(31.0, 24.0, r.0);
        at(r.1 * f * cos(t), r.2 * f * sin(t), r.0)
    };
    for j in 0..robe.len() - 1 {
        for i in 0..20 {
            b.flat(g(i + 1, &robe[j]), g(i, &robe[j]), g(i, &robe[j + 1]), g(i + 1, &robe[j + 1]));
        }
    }
    b.ball(at(0.25, 0.0, 35.9), v3(1.35, 1.9, 1.35) * k, 7);
    for e in [-1.0f32, 1.0] {
        // Arms with wide sleeves.
        post(b, at(0.0, e * 1.6, 31.2), at(0.0, e * 11.4, 31.5), u * 1.15, UP * (1.35 * k), 0.62);
        post(b, at(0.0, e * 11.4, 31.5), at(0.1, e * 14.0, 31.4), u * 0.55, UP * (0.55 * k), 0.8);
        let (p, q, r) = ((e * 2.0, 24.5), (e * 9.8, 30.7), (e * 2.0, 31.0));
        for a in [-0.55f32, 0.55] {
            let n = u.norm() * a.signum();
            b.tri(corner(at(a, p.0, p.1), n, 0.0, 0.0), corner(at(a, q.0, q.1), n, 0.0, 0.0), corner(at(a, r.0, r.1), n, 0.0, 0.0));
        }
        b.flat(at(-0.55, p.0, p.1), at(0.55, p.0, p.1), at(0.55, q.0, q.1), at(-0.55, q.0, q.1));
    }
}
/// Shells like sails in the wind, two rows of them on a wide foot by the water.
fn sails(b: &mut Bench, foot: V3, k: f32, c: f32, s: f32) {
    let at = |a: f32, e: f32, y: f32| foot + v3(a * c - e * s, 0.0, a * s + e * c) * k + UP * (y * k);
    let (u, w) = (at(1.0, 0.0, 0.0) - foot, at(0.0, 1.0, 0.0) - foot);
    b.ink(mat::WORK, 0xa8937c);
    post(b, at(-2.0, 0.0, -9.0), at(-2.0, 0.0, 7.0), u * 92.0, w * 56.0, 0.98);
    post(b, at(6.0, 0.0, 7.0), at(6.0, 0.0, 12.0), u * 74.0, w * 47.0, 0.96);
    for i in 0..5 {
        // Wide stairs on the land side.
        post(b, at(-82.0 + 3.4 * i as f32, 0.0, 7.0 + i as f32), at(-82.0 + 3.4 * i as f32, 0.0, 8.0 + i as f32), u * 14.0, w * 40.0, 1.0);
    }
    // One shell: where its feet are, how far they stand from the middle, where its tip is and how high, and where it ends at the back.
    let shell = |b: &mut Bench, mid: f32, x: f32, half: f32, tip: f32, high: f32, back: f32| {
        let n = 8;
        for e in [-1.0f32, 1.0] {
            let (f, t, r) = (at(x, mid + e * half, 12.0), at(tip, mid, high), at(back, mid, 13.0));
            let size = (t - f).len();
            let out = ((t - f).cross(r - f)).norm();
            let out = if out.dot(w) * e < 0.0 { -out } else { out };
            let g = |i: i32, j: i32| {
                let (p, q) = (i as f32 / n as f32, j as f32 / n as f32);
                let o = 1.0 - p - q;
                f * o + t * p + r * q + (out * 0.8 + UP * 0.35) * (size * 0.52 * (o * p + p * q * 0.9 + q * o * 0.7))
            };
            b.ink(mat::WORK, 0xe6e1d4);
            for i in 0..n {
                for j in 0..n - i {
                    let tri = |b: &mut Bench, p: V3, q: V3, r: V3| {
                        let m = (q - p).cross(r - p).norm();
                        let m = if m.dot(out) < 0.0 { -m } else { m };
                        b.tri(corner(p, m, 0.0, 0.0), corner(q, m, 0.0, 0.0), corner(r, m, 0.0, 0.0));
                    };
                    tri(b, g(i, j), g(i + 1, j), g(i, j + 1));
                    if i + j < n - 1 {
                        tri(b, g(i + 1, j), g(i + 1, j + 1), g(i, j + 1));
                    }
                }
            }
            // Dark glass in its mouth, a little way in.
            b.ink(mat::TOWER, 0x3b4148);
            let way = if tip > x { -1.0 } else { 1.0 };
            for i in 0..n {
                let (p, q) = (g(i, 0) + u * (way * 5.0), g(i + 1, 0) + u * (way * 5.0));
                let m = |p: V3| {
                    let o = (p - at(0.0, mid, 0.0)).dot(w) / w.dot(w);
                    p - w * o
                };
                b.flat(p, m(p), m(q), q);
            }
        }
    };
    for (mid, z, x0) in [(-24.0f32, 1.0f32, 4.0f32), (24.0, 0.84, 0.0)] {
        for (x, half, tip, high, back) in [(44.0f32, 15.0f32, 72.0f32, 33.0f32, 22.0f32), (22.0, 20.0, 50.0, 48.0, -6.0), (-8.0, 23.0, 24.0, 65.0, -40.0), (-38.0, 16.0, -62.0, 38.0, -14.0)] {
            shell(b, mid, x0 + x * z, half * z, x0 + tip * z, 12.0 + (high - 12.0) * z, x0 + back * z);
        }
    }
    shell(b, -40.0, -68.0, 7.0, -60.0, 25.0, -80.0);
    shell(b, -40.0, -74.0, 7.0, -86.0, 23.0, -64.0);
}
/// An arena two thousand years old, whose outer wall stands on one side only.
fn bowl(b: &mut Bench, foot: V3, k: f32, c: f32, s: f32) {
    let at = |a: f32, e: f32, y: f32| foot + v3(a * c - e * s, 0.0, a * s + e * c) * k + UP * (y * k);
    let n = 80;
    let ring = |i: i32, a: f32, e: f32, y: f32| {
        let t = TAU * i as f32 / n as f32;
        at(a * cos(t), e * sin(t), y)
    };
    let whole = |i: i32| (i + n) % n > 6 && (i + n) % n < 43;
    let stone = 0xbba583;
    for i in 0..n {
        let (a, e, top) = if whole(i) { (94.0f32, 78.0f32, 48.5f32) } else { (87.0, 71.0, 33.0 + 1.6 * (i & 1) as f32) };
        b.ink(mat::WORK, stone);
        b.flat(ring(i + 1, a, e, -4.0), ring(i, a, e, -4.0), ring(i, a, e, top), ring(i + 1, a, e, top));
        b.flat(ring(i, a - 6.0, e - 6.0, 18.0), ring(i + 1, a - 6.0, e - 6.0, 18.0), ring(i + 1, a - 6.0, e - 6.0, top), ring(i, a - 6.0, e - 6.0, top));
        b.flat(ring(i + 1, a, e, top), ring(i, a, e, top), ring(i, a - 6.0, e - 6.0, top), ring(i + 1, a - 6.0, e - 6.0, top));
        if whole(i) != whole(i + 1) || whole(i) != whole(i - 1) {
            for j in [i, i + 1] {
                b.flat(ring(j, 94.0, 78.0, -4.0), ring(j, 80.0, 64.0, -4.0), ring(j, 80.0, 64.0, 40.0), ring(j, 94.0, 78.0, 48.5));
            }
        }
        // Rows of seats down to the sand.
        for (r0, y0, r1, y1, shade) in [(1.0f32, 31.0f32, 0.80f32, 21.0f32, 0xa8937a_u32), (0.80, 17.0, 0.60, 8.0, 0x9c8a72)] {
            b.ink(mat::WORK, shade);
            let (p, q) = (|r: f32| mix(43.0, 87.0, (r - 0.5) * 2.0), |r: f32| mix(27.0, 71.0, (r - 0.5) * 2.0));
            b.flat(ring(i + 1, p(r0), q(r0), y0), ring(i, p(r0), q(r0), y0), ring(i, p(r1), q(r1), y1), ring(i + 1, p(r1), q(r1), y1));
            b.flat(ring(i + 1, p(r1), q(r1), y1), ring(i, p(r1), q(r1), y1), ring(i, p(r1), q(r1), y1 - 6.0), ring(i + 1, p(r1), q(r1), y1 - 6.0));
        }
        b.ink(mat::WORK, 0xc2ab84);
        b.tri(corner(at(0.0, 0.0, 2.0), UP, 0.0, 0.0), corner(ring(i, 54.0, 38.0, 2.0), UP, 0.0, 0.0), corner(ring(i + 1, 54.0, 38.0, 2.0), UP, 0.0, 0.0));
        // Arches, one row over the other.
        b.ink(mat::WORK, 0x2b241d);
        for row in 0..if whole(i) { 4 } else { 2 } {
            let y = 1.0 + 11.6 * row as f32;
            let (t0, t1, high) = if row == 3 { (0.38f32, 0.62f32, 3.0f32) } else { (0.22, 0.78, 6.4) };
            let y = if row == 3 { y + 4.0 } else { y };
            let g = |t: f32, y: f32| {
                let p = mix3(ring(i, a, e, y), ring(i + 1, a, e, y), t);
                p + (p - at(0.0, 0.0, y)).norm() * (0.25 * k)
            };
            b.flat(g(t1, y), g(t0, y), g(t0, y + high), g(t1, y + high));
            if row < 3 {
                let m = (t0 + t1) * 0.5;
                b.flat(g(t1, y + high), g(t0, y + high), g(mix(t0, m, 0.55), y + high + 1.9), g(mix(t1, m, 0.55), y + high + 1.9));
            }
        }
    }
}
/// Two towers like those of a castle in the river, with a road between them that can be opened.
fn bascule(b: &mut Bench, foot: V3, c: f32, s: f32) {
    let at = |a: f32, e: f32, y: f32| foot + v3(a * c - e * s, y, a * s + e * c);
    let (u, w) = (at(1.0, 0.0, 0.0) - foot, at(0.0, 1.0, 0.0) - foot);
    let (stone, blue) = (0xb5a88f, 0x86adc4);
    for x in [-1.0f32, 1.0] {
        let m = 41.0 * x;
        b.ink(mat::WORK, 0x8d8779);
        post(b, at(m, 0.0, -14.0), at(m, 0.0, 7.0), u * 11.0, w * 19.0, 0.94);
        b.ink(mat::WORK, stone);
        // The road goes through its middle.
        for e in [-1.0f32, 1.0] {
            post(b, at(m, e * 7.6, 7.0), at(m, e * 7.6, 20.0), u * 6.4, w * 2.6, 1.0);
        }
        post(b, at(m, 0.0, 20.0), at(m, 0.0, 46.0), u * 6.4, w * 10.2, 1.0);
        post(b, at(m, 0.0, 46.0), at(m, 0.0, 47.4), u * 7.0, w * 10.8, 1.0);
        b.ink(mat::WORK, 0x4f5a63);
        post(b, at(m, 0.0, 47.4), at(m, 0.0, 60.0), u * 5.2, w * 8.8, 0.22);
        b.ink(mat::WORK, 0xc9a24a);
        bar(b, at(m, 0.0, 60.0), at(m, 0.0, 65.0), 0.3, 4);
        for (p, q) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            // Small round towers on its corners.
            let e = at(m + p * 6.2, q * 10.0, 0.0);
            b.ink(mat::WORK, stone);
            turned(b, e, &[(1.7, 7.0), (1.7, 51.0), (2.0, 51.5)], 8);
            b.ink(mat::WORK, 0x4f5a63);
            turned(b, e, &[(2.0, 51.5), (0.1, 59.0)], 8);
        }
        // Windows.
        b.ink(mat::WORK, 0x2d2f33);
        for f in [-1.0f32, 1.0] {
            for j in 0..3 {
                for i in -1..=1 {
                    let (y, e) = (23.0 + 7.6 * j as f32, i as f32 * 5.0);
                    let p = |e: f32, y: f32| at(m + f * 6.5, e, y);
                    b.flat(p(e - 1.1, y), p(e + 1.1, y), p(e + 1.1, y + 4.4), p(e - 1.1, y + 4.4));
                }
            }
        }
        // The last tower on the bank, and chains to it.
        let far = 123.0 * x;
        b.ink(mat::WORK, stone);
        for e in [-1.0f32, 1.0] {
            post(b, at(far, e * 9.0, -8.0), at(far, e * 9.0, 21.0), u * 3.6, w * 2.4, 1.0);
            b.ink(mat::WORK, 0x4f5a63);
            post(b, at(far, e * 9.0, 21.0), at(far, e * 9.0, 26.0), u * 3.6, w * 2.4, 0.1);
            b.ink(mat::WORK, blue);
            let hang = |t: f32| (mix(m + x * 6.0, far, t), mix(38.0, 19.0, t) - 4.0 * 9.0 * t * (1.0 - t));
            for i in 0..12 {
                let (p, q) = (hang(i as f32 / 12.0), hang((i + 1) as f32 / 12.0));
                bar(b, at(p.0, e * 8.6, p.1), at(q.0, e * 8.6, q.1), 0.55, 4);
                bar(b, at(p.0, e * 8.6, p.1), at(p.0, e * 8.6, 10.0), 0.14, 3);
            }
            b.ink(mat::WORK, stone);
        }
    }
    b.ink(mat::WORK, blue);
    for e in [-6.4f32, 6.4] {
        // Walks high over the road.
        for y in [40.0f32, 44.4] {
            post(b, at(-35.0, e, y), at(35.0, e, y), w * 1.7, UP * 0.4, 1.0);
        }
        for i in 0..14 {
            let (p, q) = (-35.0 + 5.0 * i as f32, -30.0 + 5.0 * i as f32);
            for f in [-1.6f32, 1.6] {
                bar(b, at(p, e + f, 40.0), at(q, e + f, 44.4), 0.2, 3);
                bar(b, at(q, e + f, 40.0), at(p, e + f, 44.4), 0.2, 3);
            }
        }
    }
    // The two leaves of the road, and what holds them.
    for e in [-8.2f32, 8.2] {
        post(b, at(-31.0, e, 7.4), at(31.0, e, 7.4), w * 0.5, UP * 1.5, 1.0);
    }
}

/// Where a light is for each step along the cables, which burn at night. Gives none past the last.
pub fn light(q: &Work, k: i32) -> Option<V3> {
    let kind = q[0] as i32;
    if kind < 1 || kind > 3 {
        return None;
    }
    let l = Line::of(q);
    let n = clamp(l.span / 22.0, 10.0, 44.0) as i32;
    if k > 2 * n + 1 {
        return None;
    }
    let (t, o) = ((k / 2) as f32 / n as f32, if k & 1 == 0 { q[10] - 2.0 } else { q[11] + 2.0 });
    let e = (2.0 * t - 1.0) * (2.0 * t - 1.0);
    let y = if kind == 1 { mix(l.deck(t) + 3.4, q[9] + 1.2, e) } else if kind == 3 { mix(q[9], l.deck(t), e) } else { l.deck(t) + 1.4 };
    Some(l.at(t, o, y + 0.8))
}
/// The color of one of them: its own, or one that suits its kind.
pub fn paint(q: &Work) -> u32 {
    let own = q[16] as u32;
    let kind = q[0] as i32;
    if own != 0 || kind > 5 {
        return own;
    }
    let all: [[u32; 4]; 5] = [[0x94a3a2, 0xa9acac, 0x748c97, 0xb6b2a4], [0xcac8c0, 0xb9bab6, 0xd6d3ca, 0xc0b9aa], [0x7b8890, 0xb9bcbc, 0x5d7c8a, 0x8a9a92], [0x8c8f8e, 0xa9a59a, 0x7a8a86, 0xb0aca0], [0x6f7679, 0x7c6352, 0x67797c, 0x8a8d8c]];
    all[(kind - 1).clamp(0, 4) as usize][(hash2(q[1] as i32, q[2] as i32) >> 5 & 3) as usize]
}
/// Builds one of them.
pub fn build(b: &mut Bench, q: &Work) {
    let color = paint(q);
    match q[0] as i32 {
        1 => hanging(b, q, color),
        2 => stayed(b, q, color),
        3 | 4 => arched(b, q, color),
        5 => trussed(b, q, color),
        _ => tower(b, q, color),
    }
}

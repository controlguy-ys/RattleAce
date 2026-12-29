//! Flying together over a line that is late and loses things. Each player works out his own aircraft and what he fires.
//! One of them, the chief, thinks for the enemy. All tell the others ten times a second how things stand, and of what
//! has happened until everybody has heard it. How the messages travel is up to the page: see `api_hear` and `api_span`.
//!
//! A message: who and flags, round, clock, reign, number of the first word, how many words, who is here and what he has
//! heard of each; then the aircraft; from the chief how the mission stands and where the enemy is; then the words.

use crate::World;
use crate::land::height;
use crate::math::*;
use crate::props;
use crate::war::*;

pub const BOX: usize = 1400;
/// Others are shown as they were this many milliseconds ago, so that the next message is there before it is needed.
const LATE: f32 = 130.0;
const SNAPS: usize = 4;
const HELD: usize = 48;
const QUEUE: usize = 96;
/// Whoever has not been heard for so long, in milliseconds, is taken for gone.
const SILENT: i32 = 3000;
/// The most enemies and bytes of words in one message.
const MOST: usize = 12;
const WORDS: usize = 420;

/// Where something was at one time.
#[derive(Clone, Copy)]
#[repr(C)]
struct Snap {
    t: i32,
    p: V3,
    v: V3,
    q: [f32; 4],
}
/// The last few of those, the newest first, and how far off the path it is still shown, so that nothing jumps.
#[derive(Clone, Copy)]
#[repr(C)]
struct Track {
    n: usize,
    s: [Snap; SNAPS],
    off: V3,
}
/// What is known of the line to another player.
#[repr(C)]
struct Peer {
    heard: i32,
    /// The clock of the newest message.
    last: i32,
    /// His clock, and the least by which it was behind ours lately.
    any: bool,
    clock: i32,
    lag: f32,
    /// The number of the next word to come from him, whether that is known, and up to which one he has ours.
    next: u32,
    sure: bool,
    has: u32,
    track: Track,
    held: [Word; HELD],
    nheld: usize,
}
#[repr(C)]
pub struct Net {
    /// Which one sits here, who takes part as bits, the type of each, and the number of this flight.
    pub own: usize,
    pub here: u32,
    pub kinds: [u32; CREW],
    pub round: u32,
    pub on: bool,
    pub chief: usize,
    pub reign: u32,
    /// Milliseconds on this clock, and until the next message.
    pub now: f64,
    due: f32,
    turn: u32,
    /// Words that not everybody has heard: the number of the first, and when each was last sent.
    first: u32,
    n: usize,
    queue: [Word; QUEUE],
    sent: [i32; QUEUE],
    peers: [Peer; CREW],
    jets: [Track; JETS],
    /// How often in a row the chief said otherwise about each enemy, and how long ago each was told of.
    doubt: [u32; JETS + SITES],
    stale: [f32; JETS],
    /// The enemies that somebody who was away has to be told of once more, one bit for each.
    again: u32,
    /// For tests of the picture: the others fly beside the player, so many times as far apart as close friends would.
    pub parade: f32,
    /// For the page: bytes out, words told, and how far the shown places had to be moved.
    pub sum: [f32; 8],
    pub nout: usize,
    pub inbox: [u8; BOX],
    pub out: [u8; BOX],
}

// ---------------------------------------------------------------- numbers in few bytes
struct Pen<'a> {
    b: &'a mut [u8; BOX],
    n: usize,
}
impl Pen<'_> {
    fn u8(&mut self, x: u32) {
        if self.n < BOX {
            self.b[self.n] = x as u8;
        }
        self.n += 1;
    }
    fn u16(&mut self, x: u32) {
        self.u8(x & 255);
        self.u8(x >> 8 & 255);
    }
    /// A number between -1 and 1.
    fn part(&mut self, x: f32) {
        self.u8((clamp(x, -1.0, 1.0) * 127.0).round() as i32 as u32 & 255);
    }
    fn small(&mut self, x: f32, unit: f32) {
        self.u16(clamp((x * unit).round(), -32767.0, 32767.0) as i32 as u32 & 0xffff);
    }
    /// Places to a hundredth and a half of a metre, 131 km around the middle.
    fn place(&mut self, p: V3) {
        for x in [p.x, p.y, p.z] {
            let i = clamp((x * 64.0).round(), -8_388_607.0, 8_388_607.0) as i32 as u32;
            self.u16(i & 0xffff);
            self.u8(i >> 16 & 255);
        }
    }
    fn speed(&mut self, v: V3) {
        for x in [v.x, v.y, v.z] {
            self.small(x, 32.0);
        }
    }
    /// A turn: which of its four numbers is the greatest, and the other three.
    fn turn(&mut self, q: [f32; 4]) {
        let mut k = 0;
        for i in 1..4 {
            if abs(q[i]) > abs(q[k]) {
                k = i;
            }
        }
        let s = if q[k] < 0.0 { -1.0 } else { 1.0 };
        let mut n = 0;
        for i in 0..4 {
            if i != k {
                // Two bits of `k` go with the first two.
                let x = (clamp(q[i] * s * 1.41421356, -1.0, 1.0) * 16383.0).round() as i32 + 16384;
                self.u16(x as u32 & 0x7fff | (k as u32 >> n & 1) << 15);
                n += 1;
            }
        }
    }
}
struct Eye<'a> {
    b: &'a [u8; BOX],
    n: usize,
    end: usize,
}
impl Eye<'_> {
    /// Past the end there are only zeros, and `whole` says so.
    fn u8(&mut self) -> u32 {
        let x = if self.n < self.end { self.b[self.n] as u32 } else { 0 };
        self.n += 1;
        x
    }
    fn whole(&self) -> bool {
        self.n <= self.end
    }
    fn u16(&mut self) -> u32 {
        self.u8() | self.u8() << 8
    }
    fn part(&mut self) -> f32 {
        self.u8() as u8 as i8 as f32 / 127.0
    }
    fn small(&mut self, unit: f32) -> f32 {
        self.u16() as u16 as i16 as f32 / unit
    }
    fn place(&mut self) -> V3 {
        let mut one = || {
            let i = self.u16() | self.u8() << 16;
            ((i << 8) as i32 >> 8) as f32 / 64.0
        };
        let (x, y) = (one(), one());
        v3(x, y, one())
    }
    fn speed(&mut self) -> V3 {
        let (x, y) = (self.small(32.0), self.small(32.0));
        v3(x, y, self.small(32.0))
    }
    fn turn(&mut self) -> [f32; 4] {
        let mut k = 0;
        let mut a = [0.0f32; 3];
        let mut sum = 0.0;
        for (n, x) in a.iter_mut().enumerate() {
            let i = self.u16();
            if n < 2 {
                k |= (i >> 15) << n;
            }
            *x = ((i & 0x7fff) as i32 - 16384) as f32 / 16383.0 * 0.70710678;
            sum += *x * *x;
        }
        let k = k as usize;
        let mut q = [0.0f32; 4];
        let mut n = 0;
        for i in 0..4 {
            if i == k {
                q[i] = max(1.0 - sum, 0.0).sqrt();
            } else {
                q[i] = a[n];
                n += 1;
            }
        }
        q
    }
}
/// Axes as four numbers, and back.
fn quat(m: &M34) -> [f32; 4] {
    let (x, y, z) = (m.x, m.y, m.z);
    let t = x.x + y.y + z.z;
    if t > 0.0 {
        let s = (t + 1.0).sqrt() * 2.0;
        [(y.z - z.y) / s, (z.x - x.z) / s, (x.y - y.x) / s, 0.25 * s]
    } else if x.x > y.y && x.x > z.z {
        let s = max(1.0 + x.x - y.y - z.z, 1e-9).sqrt() * 2.0;
        [0.25 * s, (y.x + x.y) / s, (z.x + x.z) / s, (y.z - z.y) / s]
    } else if y.y > z.z {
        let s = max(1.0 + y.y - x.x - z.z, 1e-9).sqrt() * 2.0;
        [(y.x + x.y) / s, 0.25 * s, (z.y + y.z) / s, (z.x - x.z) / s]
    } else {
        let s = max(1.0 + z.z - x.x - y.y, 1e-9).sqrt() * 2.0;
        [(z.x + x.z) / s, (z.y + y.z) / s, 0.25 * s, (x.y - y.x) / s]
    }
}
fn axes(q: [f32; 4]) -> M34 {
    let l = 1.0 / max((q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt(), 1e-9);
    let (x, y, z, w) = (q[0] * l, q[1] * l, q[2] * l, q[3] * l);
    M34 {
        x: v3(1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)),
        y: v3(2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)),
        z: v3(2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)),
        t: ZERO,
    }
}
/// On the way from one turn to another, or past it.
fn between(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let s = if d < 0.0 { -t } else { t };
    let mut q = [0.0f32; 4];
    for i in 0..4 {
        q[i] = a[i] * (1.0 - t) + b[i] * s;
    }
    q
}

// ---------------------------------------------------------------- where the others are
impl Track {
    /// Where it was at a time, how it moved, and how it lay. Past the newest one it goes on as it did.
    fn at(&self, t: f32) -> (V3, V3, [f32; 4]) {
        let s = &self.s;
        let mut k = 0;
        while k + 1 < self.n && s[k].t as f32 > t {
            k += 1;
        }
        let a = &s[k];
        let e = (t - a.t as f32) * 0.001;
        if k > 0 && e >= 0.0 {
            // A curve that leaves the one and reaches the other as they moved.
            let b = &s[k - 1];
            let h = max((b.t - a.t) as f32 * 0.001, 1e-3);
            let u = min(e / h, 1.0);
            let (u2, u3) = (u * u, u * u * u);
            let p = a.p * (2.0 * u3 - 3.0 * u2 + 1.0) + b.p * (3.0 * u2 - 2.0 * u3) + (a.v * (u3 - 2.0 * u2 + u) + b.v * (u3 - u2)) * h;
            return (p, mix3(a.v, b.v, u), between(a.q, b.q, u));
        }
        // Not for longer than half a second.
        let e = clamp(e, 0.0, 0.5);
        if self.n < 2 {
            return (a.p + a.v * e, a.v, a.q);
        }
        let b = &s[k + 1 - (k + 1 == self.n) as usize];
        let h = max((a.t - b.t) as f32 * 0.001, 0.03);
        let pull = (a.v - b.v) * (1.0 / h);
        let pull = pull * min(90.0 / max(pull.len(), 1.0), 1.0);
        (a.p + a.v * e + pull * (0.5 * e * e), a.v + pull * e, between(b.q, a.q, 1.0 + min(e, 0.25) / h))
    }
    /// Takes in where it was at a time. What this changes about where it is shown fades away slowly.
    fn push(&mut self, q: Snap, t: f32) -> f32 {
        if self.n > 0 && q.t <= self.s[0].t {
            return 0.0;
        }
        let was = if self.n > 0 { self.at(t).0 } else { q.p };
        // Somebody new, or somewhere else altogether.
        if self.n > 0 && (q.p - self.at(q.t as f32).0).len() > 400.0 {
            self.n = 0;
            self.off = ZERO;
        }
        let fresh = self.n == 0;
        for k in (1..SNAPS).rev() {
            self.s[k] = self.s[k - 1];
        }
        self.s[0] = q;
        self.n = (self.n + 1).min(SNAPS);
        if fresh {
            return 0.0;
        }
        let d = was - self.at(t).0;
        self.off = self.off + d;
        d.len()
    }
}

impl Net {
    pub fn many(&self) -> u32 {
        if self.on { self.here.count_ones().max(1) } else { 1 }
    }
    /// Which one it is among those who take part, from none.
    pub fn rank(&self) -> u32 {
        (self.here & ((1 << self.own) - 1)).count_ones()
    }
    /// Who takes part, before a flight begins.
    pub fn join(&mut self, own: u32, here: u32, kinds: u32, round: u32) {
        self.own = own as usize & 7;
        self.here = here & 255 | 1 << self.own;
        self.round = round & 255;
        for k in 0..CREW {
            self.kinds[k] = kinds >> (4 * k) & 15;
        }
    }
    /// A new flight. Without others everything is as it always was.
    pub fn begin(&mut self, war: &mut War, on: bool) {
        self.parade = 0.0;
        self.on = on && self.here.count_ones() > 1;
        (self.reign, self.chief) = (0, self.here.trailing_zeros().min(7) as usize);
        (self.first, self.n, self.nout, self.due, self.turn) = (0, 0, 0, 0.0, 0);
        let now = self.now as i32;
        for (k, q) in self.peers.iter_mut().enumerate() {
            // Some need longer than others until they are there.
            q.heard = if self.here >> k & 1 != 0 { now + 17_000 } else { now - 2 * SILENT };
            (q.any, q.next, q.sure, q.has, q.nheld, q.track.n, q.track.off, q.last) = (false, 0, true, 0, 0, 0, ZERO, i32::MIN);
        }
        for t in self.jets.iter_mut() {
            (t.n, t.off) = (0, ZERO);
        }
        self.doubt = [0; JETS + SITES];
        self.stale = [0.0; JETS];
        self.again = 0;
        self.sum = [0.0; 8];
        war.shared = self.on;
        war.own = if self.on { self.own } else { 0 };
        war.chief = !self.on || self.chief == self.own;
        for (k, q) in war.crew.iter_mut().enumerate() {
            q.here = if self.on { self.here >> k & 1 != 0 } else { k == 0 };
            q.kind = self.kinds[k];
            q.trails = [-1, -1];
            q.look.hp = 100.0;
            q.look.target = NOBODY;
        }
    }
    /// Lets time go by, here also while nothing is drawn.
    pub fn pass(&mut self, real: f32) {
        self.nout = 0;
        self.now += real as f64 * 1000.0;
        if real > 1.0 {
            // We were away ourselves, so nobody else was silent.
            let now = self.now as i32;
            for q in self.peers.iter_mut() {
                q.heard = q.heard.max(now - SILENT + 1500);
            }
        }
    }
    /// The time of another player that is shown now.
    fn shown(&self, k: usize) -> f32 {
        // Whole milliseconds are kept apart, since a flight can be long.
        (self.now - self.peers[k].lag as f64) as f32 - LATE
    }
    fn put(&mut self, w: Word) {
        if self.n >= QUEUE {
            // Whoever has not heard the oldest by now has to be told anew how things stand.
            for k in 1..QUEUE {
                (self.queue[k - 1], self.sent[k - 1]) = (self.queue[k], self.sent[k]);
            }
            (self.first, self.n) = (self.first + 1, QUEUE - 1);
        }
        (self.queue[self.n], self.sent[self.n]) = (w, 0);
        self.n += 1;
        self.sum[1] += 1.0;
    }
}

/// Puts the others where they are now, does what was told to happen by now, and sees who is still there.
pub fn follow(w: &mut World) {
    let World { net, game: g, .. } = w;
    let now = net.now as i32;
    if net.parade > 0.0 {
        let me = g.war.crew[net.own];
        for (k, q) in g.war.crew.iter_mut().enumerate() {
            if k != net.own && q.here {
                let row = ((k + 1) / 2) as f32 * net.parade;
                (q.on, q.v, q.b) = (true, me.v, me.b);
                q.look = Look { target: NOBODY, firing: false, ..me.look };
                q.p = me.p + me.b.x * (if k & 1 == 1 { 21.0 } else { -21.0 } * row) + me.b.z * (9.0 * row) + me.b.y * (2.0 * row);
                net.peers[k].heard = now;
            }
        }
    }
    let fade = 0.90;
    for k in 0..CREW {
        let gone = now - net.peers[k].heard > SILENT;
        if k == net.own {
            continue;
        }
        let q = &mut g.war.crew[k];
        if gone && q.here {
            (q.here, q.on) = (false, false);
            net.here &= !(1 << k);
        }
        let t = net.shown(k);
        let e = &mut net.peers[k].track;
        if q.here && e.n > 0 {
            let (p, v, b) = e.at(t);
            e.off = e.off * fade;
            (q.p, q.v, q.b) = (p + e.off, v, axes(b));
        }
    }
    // When the chief is gone, the next one takes over what he knows of the enemy.
    if now - net.peers[net.chief].heard > SILENT && net.chief != net.own && net.here & ((1 << net.own) - 1) == 0 {
        (net.chief, net.reign) = (net.own, net.reign + 1);
        g.war.chief = true;
        for j in g.war.jets.iter_mut() {
            (j.roll, j.load, j.mode, j.clock) = (0.0, 1.0, 0, 1.0);
        }
    }
    let t = net.shown(net.chief);
    if !g.war.chief {
        for (j, e) in g.war.jets.iter_mut().zip(net.jets.iter_mut()) {
            if j.on && e.n > 0 {
                let (p, v, b) = e.at(t);
                e.off = e.off * fade;
                (j.p, j.v, j.b) = (p + e.off, v, axes(b));
            }
        }
    }
    for k in 0..CREW {
        if k == w.net.own {
            continue;
        }
        let t = w.net.shown(k) as i32;
        while w.net.peers[k].nheld > 0 {
            let q = &mut w.net.peers[k];
            let word = q.held[0];
            if word.at > t {
                break;
            }
            q.nheld -= 1;
            for i in 0..q.nheld {
                q.held[i] = q.held[i + 1];
            }
            happen(w, k, &word);
        }
    }
}
/// Something that another player has told of happens here as well.
fn happen(w: &mut World, from: usize, q: &Word) {
    let g = &mut w.game;
    let lead = from == w.net.chief;
    let him = PLAYER + from as i32;
    match q.what {
        word::LAUNCH => {
            // A player fires only his own, and the chief what the enemy has.
            let by = q.a & 4095;
            if by == him || lead && by < PLAYER {
                let b = M34::facing(q.d, UP);
                g.war.shoot(by, (q.a >> 12) as u32, q.p, &b, q.v, q.b, q.much as u32);
            }
        }
        word::LOST => {
            for s in g.war.shots.iter_mut() {
                if s.on && s.id == q.a as u32 {
                    s.lost = true;
                }
            }
        }
        word::HURT => {
            if g.war.chief {
                g.war.wound(q.a, q.much, him);
            }
        }
        word::KILL => {
            if lead {
                let k = q.a;
                let there = if k >= 100 { g.war.sites[(k - 100) as usize].on } else { g.war.jets[k as usize].on };
                if there {
                    if k >= 100 {
                        g.war.sites[(k - 100) as usize].goal = true;
                    }
                    g.war.wound(k, 1e6, NOBODY);
                }
                g.war.credit(k, q.b);
            }
        }
        word::SPAWN => {
            if lead && !g.war.chief {
                let k = q.a as usize;
                let hp = q.much;
                let ace = (q.b >> 8 & 255) as f32 * 0.01;
                if !g.war.jets[k].on {
                    g.war.spawn(k, q.p, atan2(q.v.x, -q.v.z), 1, ace, q.d, q.b & 1 != 0);
                    (g.war.jets[k].hp, g.war.jets[k].full) = (hp, max(hp, 1.0));
                }
                let j = &mut g.war.jets[k];
                (j.low, j.ace, j.home, j.goal, j.fresh) = ((q.b >> 16) as f32, ace, q.d, q.b & 1 != 0, false);
            }
        }
        word::SITE => {
            if lead && !g.war.chief {
                let s = &mut g.war.sites[q.a as usize];
                let yaw = atan2(q.v.x, -q.v.z);
                *s = Site { on: true, p: q.p, yaw, kind: (q.b & 15) as u32, hp: q.much, full: q.much, v: q.v, reload: 9.0, goal: q.b & 16 != 0, down: 0.0, aim: q.d.x, ends: [ZERO; 2], gun: 0.0, fresh: false, gone: 0.0, drawn_p: q.p, drawn_yaw: yaw };
            }
        }
        word::SAY => {
            if lead {
                crate::game::say(w, q.a as u32);
            }
        }
        word::FLARE => {
            if q.a >= PLAYER {
                let e = g.war.crew[from];
                g.war.crew[from].flare = 2.2;
                g.war.flare(e.p, e.v, &e.b);
            } else if lead {
                let e = g.war.jets[q.a as usize];
                g.war.flare(e.p, e.v, &e.b);
            }
        }
        word::DOWN => {
            let e = g.war.crew[from];
            g.war.crew[from].on = false;
            w.net.peers[from].track.n = 0;
            let slot = crate::scene::slot(&w.kinds, e.kind);
            g.war.wreck(slot, e.kind, &e.b, q.p, q.v * 0.6);
        }
        _ => {}
    }
}
/// After a step: takes down what the others have to hear of.
pub fn gather(w: &mut World) {
    let World { net, game: g, .. } = w;
    let now = net.now as i32;
    let war = &mut g.war;
    if war.chief {
        for (k, j) in war.jets.iter_mut().enumerate() {
            if j.on && (j.fresh || net.again >> k & 1 != 0) && j.side == 1 {
                net.put(Word { what: word::SPAWN, a: k as i32, b: j.goal as i32 | ((j.ace * 100.0) as i32) << 8 | (j.low as i32) << 16, much: j.hp, p: j.p, v: j.v, d: j.home, at: now });
            }
            j.fresh = false;
        }
        net.again = 0;
        for (k, s) in war.sites.iter_mut().enumerate() {
            if s.on && s.fresh {
                net.put(Word { what: word::SITE, a: k as i32, b: s.kind as i32 | (s.goal as i32) << 4, much: s.hp, p: s.p, v: s.v, d: v3(s.aim, 0.0, 0.0), at: now });
            }
            s.fresh = false;
        }
    }
    for k in 0..war.nmail {
        net.put(Word { at: now, ..war.mail[k] });
    }
    war.nmail = 0;
}

// ---------------------------------------------------------------- telling
fn write(p: &mut Pen, w: &Word) {
    p.u8(w.what);
    p.u16(w.at as u32 & 0xffff);
    match w.what {
        word::LAUNCH => {
            p.u16(w.a as u32 & 4095);
            p.u16((w.a >> 12) as u32);
            p.u16((w.b + 1) as u32);
            p.u8(w.much as u32);
            p.place(w.p);
            p.speed(w.v);
            for x in [w.d.x, w.d.y, w.d.z] {
                p.small(x, 32000.0);
            }
        }
        word::LOST | word::SAY | word::FLARE => p.u16(w.a as u32),
        word::HURT => {
            p.u8(w.a as u32);
            p.u16(min(w.much * 10.0, 65535.0) as i32 as u32);
        }
        word::KILL => {
            p.u8(w.a as u32);
            p.u8(if w.b >= PLAYER { (w.b - PLAYER) as u32 } else { 255 });
        }
        word::SPAWN | word::SITE => {
            p.u8(w.a as u32);
            p.u8(w.b as u32 & 255);
            p.u8((w.b >> 8) as u32 & 255);
            p.u16((w.b >> 16) as u32);
            p.u16((w.much * 10.0) as i32 as u32);
            p.place(w.p);
            p.speed(w.v);
            p.place(w.d);
        }
        _ => {
            p.place(w.p);
            p.speed(w.v);
        }
    }
}
/// Whoever sends nonsense is not listened to: every number is looked at before it is used.
fn read(e: &mut Eye, from: usize, clock: i32, stamp: u32) -> Option<Word> {
    let what = e.u8();
    let at = clock + (e.u16().wrapping_sub(stamp) as u16 as i16) as i32;
    let mut w = Word { what, a: 0, b: 0, much: 0.0, p: ZERO, v: ZERO, d: ZERO, at };
    let foe = |k: i32| k >= 0 && k < JETS as i32 || k >= 100 && k < 100 + SITES as i32;
    let ok = match what {
        word::LAUNCH => {
            let (by, id, to) = (e.u16() as i32, e.u16() as i32, e.u16() as i32 - 1);
            (w.a, w.b, w.much) = (by | id << 12, to, e.u8() as f32);
            (w.p, w.v) = (e.place(), e.speed());
            let (x, y) = (e.small(32000.0), e.small(32000.0));
            w.d = v3(x, y, e.small(32000.0));
            let who = |k: i32| foe(k) || k >= PLAYER && k < PLAYER + CREW as i32;
            who(by) && (who(to) || to == NOBODY) && w.much < 3.0 && w.d.len() > 0.5
        }
        word::LOST | word::SAY | word::FLARE => {
            w.a = e.u16() as i32;
            what != word::FLARE || w.a < JETS as i32 || w.a == PLAYER + from as i32
        }
        word::HURT => {
            (w.a, w.much) = (e.u8() as i32, e.u16() as f32 * 0.1);
            foe(w.a)
        }
        word::KILL => {
            (w.a, w.b) = (e.u8() as i32, e.u8() as i32);
            w.b = if w.b < CREW as i32 { PLAYER + w.b } else { NOBODY };
            foe(w.a)
        }
        word::SPAWN | word::SITE => {
            w.a = e.u8() as i32;
            w.b = (e.u8() | e.u8() << 8) as i32;
            w.b |= (e.u16() << 16) as i32 & 0x7fff_0000;
            w.much = e.u16() as f32 * 0.1;
            (w.p, w.v) = (e.place(), e.speed());
            w.d = e.place();
            // Nothing else is put on the map while a mission goes on.
            if what == word::SPAWN { w.a < JETS as i32 } else { w.a < SITES as i32 && (w.b & 15) as u32 == props::CRUISE }
        }
        word::DOWN => {
            (w.p, w.v) = (e.place(), e.speed());
            w.a = from as i32;
            true
        }
        _ => false,
    };
    if ok && e.whole() { Some(w) } else { None }
}
fn bits(p: &mut Pen, n: usize, on: impl Fn(usize) -> bool) {
    for k in 0..n / 8 {
        let mut b = 0;
        for i in 0..8 {
            b |= (on(k * 8 + i) as u32) << i;
        }
        p.u8(b);
    }
}
/// Writes the next message when it is time for one.
pub fn send(w: &mut World, real: f32) {
    let World { net, game: g, .. } = w;
    let war = &mut g.war;
    net.due -= real;
    for s in net.stale.iter_mut() {
        *s += real;
    }
    if net.due > 0.0 {
        return;
    }
    // More often for those who fly close together.
    let me = war.crew[net.own];
    let close = war.crew.iter().enumerate().any(|(k, q)| k != net.own && q.on && me.on && (q.p - me.p).len() < 1000.0);
    net.due = max(net.due + if close { 0.05 } else { 0.1 }, 0.0);
    net.turn = net.turn.wrapping_add(1);
    let now = net.now as i32;
    // What was done to the enemy here since the last time.
    for k in 0..JETS + SITES {
        if war.debt[k] > 0.0 {
            let much = war.debt[k];
            war.debt[k] = 0.0;
            if !war.chief {
                net.put(Word { what: word::HURT, a: if k < JETS { k as i32 } else { 100 + (k - JETS) as i32 }, b: 0, much, p: ZERO, v: ZERO, d: ZERO, at: now });
            }
        }
    }
    // Words that everybody has heard are done with.
    let mut least = net.first + net.n as u32;
    for k in 0..CREW {
        if k != net.own && net.here >> k & 1 != 0 {
            least = least.min(net.peers[k].has);
        }
    }
    let done = (least.max(net.first) - net.first) as usize;
    if done > 0 {
        for k in done..net.n {
            (net.queue[k - done], net.sent[k - done]) = (net.queue[k], net.sent[k]);
        }
        (net.first, net.n) = (net.first + done as u32, net.n - done);
    }
    // New ones go out at once, the others again after a while.
    let old = net.n > 0 && net.sent[0] != 0 && now - net.sent[0] > 240;
    let mut from = 0;
    while !old && from < net.n && net.sent[from] != 0 {
        from += 1;
    }
    // Each time a message with an odd beginning is lost, the next one that is old mends it.
    let stamp = (net.now - g.rest as f64 * 1000.0) as i32;
    let mut p = Pen { b: &mut net.out, n: 0 };
    p.u8(net.own as u32 | (war.chief as u32) << 3 | ((from == 0) as u32) << 4 | (me.on as u32) << 5);
    p.u8(net.round);
    p.u16(stamp as u32 & 0xffff);
    p.u8(net.reign);
    p.u8(net.first + from as u32);
    let count = p.n;
    p.u8(0);
    p.u8(net.here);
    for k in 0..CREW {
        if k != net.own && net.here >> k & 1 != 0 {
            p.u8(net.peers[k].next);
        }
    }
    // The aircraft.
    let l = &me.look;
    p.place(me.p);
    p.turn(quat(&me.b));
    p.speed(me.v);
    p.u8((clamp(l.load, -12.0, 12.0) * 10.0) as i32 as u32 & 255);
    p.part(l.pull);
    p.part(l.bank);
    p.part(l.pedal);
    p.u8((l.core * 15.0) as u32 & 15 | ((l.burn * 15.0) as u32 & 15) << 4);
    p.u8((l.gear * 15.0) as u32 & 15 | ((l.brake * 15.0) as u32 & 15) << 4);
    p.u8((l.sweep * 15.0) as u32 & 15 | (l.ground as u32) << 4 | (l.firing as u32) << 5 | (l.out as u32) << 6);
    p.u8(l.hp as u32);
    p.u8(if l.target < 0 { 255 } else { l.target as u32 });
    p.u8(l.kills);
    p.u16((l.score / 10).min(65535));
    if war.chief {
        p.u8(g.phase);
        p.u16((g.clock * 10.0) as u32);
        p.u8(g.waves);
        p.u8(war.through.min(15) | g.ended << 4);
        p.u16((clamp(g.fuse, 0.0, 600.0) * 100.0) as u32);
        bits(&mut p, JETS, |k| war.jets[k].on && war.jets[k].side == 1);
        bits(&mut p, SITES, |k| war.sites[k].on);
        // Those who are near somebody, and those not told of for long.
        let at = p.n;
        p.u8(0);
        let mut told = 0;
        let mut taken = 0u32;
        for _ in 0..MOST {
            let mut best = (0.045, JETS);
            for (k, j) in war.jets.iter().enumerate() {
                if !j.on || j.side != 1 || taken >> k & 1 != 0 {
                    continue;
                }
                let mut far = 1e9;
                for (n, q) in war.crew.iter().enumerate() {
                    if q.on && n != net.own {
                        far = min(far, (q.p - j.p).len());
                    }
                }
                let much = net.stale[k] / (1.0 + far * (1.0 / 6000.0));
                if much > best.0 {
                    best = (much, k);
                }
            }
            let k = best.1;
            if k == JETS {
                break;
            }
            taken |= 1 << k;
            net.stale[k] = 0.0;
            let j = &war.jets[k];
            p.u8(k as u32);
            p.place(j.p);
            p.turn(quat(&j.b));
            p.speed(j.v);
            p.u8(clamp(j.hp, 0.0, 255.0) as u32);
            p.u8(if j.target >= PLAYER { (j.target - PLAYER) as u32 } else { 7 } | ((j.firing > 0.0) as u32) << 3 | ((j.burn * 15.0) as u32 & 15) << 4);
            p.part(clamp(j.load, -10.0, 10.0) * 0.1);
            p.part(clamp(j.roll, -5.0, 5.0) * 0.2);
            told += 1;
        }
        p.b[at] = told;
        // And one of the things on the ground, in turn.
        let on = war.sites.iter().filter(|s| s.on).count();
        let pick = if on > 0 { net.turn as usize % on } else { 0 };
        let one = war.sites.iter().enumerate().filter(|(_, s)| s.on).nth(pick);
        match one {
            Some((k, s)) => {
                p.u8(k as u32);
                p.u8((clamp(s.hp / max(s.full, 1.0), 0.0, 1.0) * 255.0) as u32);
                p.place(s.p);
                p.speed(s.v);
            }
            None => p.u8(255),
        }
    }
    let mut n = 0;
    let start = p.n;
    while from + n < net.n && n < 60 && p.n - start < WORDS {
        write(&mut p, &net.queue[from + n]);
        net.sent[from + n] = now.max(1);
        n += 1;
    }
    p.b[count] = n as u8;
    let n = p.n;
    net.nout = if n <= BOX { n } else { 0 };
    net.sum[0] += n as f32;
    net.sum[2] += 1.0;
}

// ---------------------------------------------------------------- hearing
/// Takes in a message of `n` bytes that the page has laid into `inbox`.
pub fn hear(w: &mut World, n: usize) {
    let World { net, game: g, land, .. } = w;
    let war = &mut g.war;
    let mut e = Eye { b: &net.inbox, n: 0, end: n.min(BOX) };
    let head = e.u8();
    let (from, lead, whole, flies) = (head as usize & 7, head >> 3 & 1 != 0, head >> 4 & 1 != 0, head >> 5 & 1 != 0);
    let round = e.u8();
    let stamp = e.u16();
    let reign = e.u8();
    let (first, count) = (e.u8(), e.u8());
    let here = e.u8();
    if !net.on || from == net.own || round != net.round || !e.whole() {
        return;
    }
    let now = net.now as i32;
    let q = &mut net.peers[from];
    // Whoever was away is told how everything stands.
    if now - q.heard > SILENT {
        (q.sure, q.track.n) = (false, 0);
        if war.chief {
            net.again = !0;
            for s in war.sites.iter_mut() {
                s.fresh = s.on && s.flies() && s.ends[0].x == 0.0;
            }
        }
        // He may have forgotten what he had heard.
        q.has = net.first;
    }
    q.heard = now;
    net.here |= 1 << from;
    war.crew[from].here = true;
    // His clock, without the turns that sixteen bits leave out.
    q.clock = if q.any { q.clock + (stamp.wrapping_sub(q.clock as u32) as u16 as i16) as i32 } else { stamp as i32 };
    let clock = q.clock;
    let lag = (net.now - clock as f64) as f32;
    // The quickest message of late says how the clocks stand. It is forgotten slowly, since clocks and ways change.
    q.lag = if !q.any || lag < q.lag { lag } else { q.lag + min((lag - q.lag) * 0.02, 0.5) };
    q.any = true;
    for k in 0..CREW {
        if k != from && here >> k & 1 != 0 {
            let has = e.u8();
            if k == net.own {
                let d = has.wrapping_sub(q.has) & 255;
                if d <= net.n as u32 {
                    q.has += d;
                }
            }
        }
    }
    // The one with the longer reign is the chief, and of two with the same the first.
    if lead && (reign > net.reign || reign == net.reign && from < net.chief) {
        (net.reign, net.chief) = (reign, from);
        war.chief = false;
        for t in net.jets.iter_mut() {
            t.n = 0;
        }
    }
    let t = net.shown(from);
    let q = &mut net.peers[from];
    let (p, b, v) = (e.place(), e.turn(), e.speed());
    let look = {
        let load = e.u8() as u8 as i8 as f32 * 0.1;
        let (pull, bank, pedal) = (e.part(), e.part(), e.part());
        let (x, y, z) = (e.u8(), e.u8(), e.u8());
        let half = |x: u32| (x & 15) as f32 / 15.0;
        let (hp, target) = (e.u8() as f32, e.u8() as i32);
        let kills = e.u8();
        Look { load, pull, bank, pedal, core: half(x), burn: half(x >> 4), gear: half(y), brake: half(y >> 4), sweep: half(z), hp, target: if target == 255 { NOBODY } else { target }, kills, score: e.u16() * 10, ground: z >> 4 & 1 != 0, firing: z >> 5 & 1 != 0, out: z >> 6 & 1 != 0 }
    };
    if !e.whole() {
        return;
    }
    let newest = clock > q.last;
    if newest {
        q.last = clock;
        if look.hp + 10.0 < war.crew[from].look.hp {
            // He was hit, and gets the same rest as anybody else.
            war.crew[from].calm = war.time + 5.0 - 3.5 * war.hard;
        }
        war.crew[from].look = look;
        if flies {
            let d = q.track.push(Snap { t: clock, p, v, q: b }, t);
            net.sum[3] = max(net.sum[3], d);
            net.sum[4] += d;
            net.sum[5] += 1.0;
            if !war.crew[from].on && q.nheld == 0 {
                war.crew[from].on = true;
                (war.crew[from].p, war.crew[from].v, war.crew[from].b) = (p, v, axes(b));
            }
        }
    }
    if lead {
        let (phase, time, waves, more, fuse) = (e.u8(), e.u16(), e.u8(), e.u8(), e.u16());
        let mut on = [false; JETS + SITES];
        for k in 0..(JETS + SITES) / 8 {
            let b = e.u8();
            for i in 0..8 {
                on[k * 8 + i] = b >> i & 1 != 0;
            }
        }
        // Only the one who is chief now, and only what is new.
        let real = from == net.chief && !war.chief && newest;
        if real && e.whole() {
            (g.phase, g.clock, g.waves) = (phase, time as f32 * 0.1, waves);
            (war.through, g.ended) = (more & 15, more >> 4 & 3);
            if abs(g.fuse - fuse as f32 * 0.01) > 0.3 || fuse == 0 {
                g.fuse = fuse as f32 * 0.01;
            }
            for k in 0..JETS + SITES {
                let (mine, gone) = if k < JETS { (war.jets[k].on, war.jets[k].gone) } else { (war.sites[k - JETS].on, war.sites[k - JETS].gone) };
                net.doubt[k] = if mine != on[k] && gone <= 0.0 { net.doubt[k] + 1 } else { 0 };
                // Words may still be on their way, so it takes a while until he is believed against them.
                if net.doubt[k] > 12 && mine {
                    if k < JETS {
                        war.jets[k].on = false;
                    } else {
                        war.sites[k - JETS].on = false;
                    }
                }
                if net.doubt[k] > 12 && !mine && k >= JETS && war.sites[k - JETS].full > 0.0 {
                    war.sites[k - JETS].on = true;
                }
            }
        }
        let n = e.u8();
        for _ in 0..n {
            let k = e.u8() as usize;
            let (p, b, v) = (e.place(), e.turn(), e.speed());
            let (hp, more) = (e.u8() as f32, e.u8());
            let (load, roll) = (e.part() * 10.0, e.part() * 5.0);
            if !e.whole() || k >= JETS {
                return;
            }
            if !real {
                continue;
            }
            let d = net.jets[k].push(Snap { t: clock, p, v, q: b }, t);
            net.sum[6] = max(net.sum[6], d);
            let j = &mut war.jets[k];
            if j.gone <= 0.0 {
                // Never more than here, where hits count at once.
                j.hp = if j.on { min(j.hp, hp) } else { hp };
            }
            j.target = if more & 7 == 7 && war.crew[7].here == false { NOBODY } else { PLAYER + (more & 7) as i32 };
            j.firing = (more >> 3 & 1) as f32 * 0.3;
            (j.burn, j.load, j.roll) = ((more >> 4) as f32 / 15.0, load, roll);
            if net.doubt[k] > 12 && !j.on && on[k] {
                // The word of its coming was never heard.
                war.spawn(k, p, atan2(v.x, -v.z), 1, 0.1, p, false);
                (war.jets[k].hp, war.jets[k].fresh) = (hp, false);
                net.doubt[k] = 0;
            }
        }
        let k = e.u8() as usize;
        if k < SITES {
            let (hp, p, v) = (e.u8() as f32 / 255.0, e.place(), e.speed());
            let s = &mut war.sites[k];
            if real && e.whole() && s.on {
                s.hp = min(s.hp, hp * s.full + 1.0);
                if v.len() > 0.5 && s.kind != props::SHIP {
                    // As far as it has come since.
                    let q = p + v * (LATE * 0.001);
                    let off = q - s.p;
                    s.p = if off.len() > 80.0 { q } else { s.p + off * 0.3 };
                    s.v = v;
                    if s.kind == props::LAUNCHER {
                        s.p.y = max(height(land, s.p.x, s.p.z), 0.0);
                    }
                }
            }
        }
    }
    let q = &mut net.peers[from];
    let mut now_ = [None; 60];
    let mut n = 0;
    if whole && (!q.sure || (first.wrapping_sub(q.next) & 255) < 128) {
        // The beginning of all he still has to say.
        q.next += first.wrapping_sub(q.next) & 255;
        q.sure = true;
    }
    for k in 0..count {
        let Some(word) = read(&mut e, from, clock, stamp) else { break };
        if !q.sure || (first + k) & 255 != q.next & 255 {
            continue;
        }
        // Damage counts at once, everything that is seen when its time has come.
        let soon = word.what == word::HURT || word.what == word::LOST || word.what == word::KILL && word.b == PLAYER + net.own as i32;
        if soon && n < 60 {
            now_[n] = Some(word);
            n += 1;
        } else if !soon {
            if q.nheld >= HELD {
                break;
            }
            q.held[q.nheld] = word;
            q.nheld += 1;
        }
        q.next += 1;
    }
    for word in now_[..n].iter().flatten() {
        happen(w, from, word);
    }
}

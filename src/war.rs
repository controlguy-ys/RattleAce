//! Everything else that flies, shoots and burns: other aircraft and their pilots, missiles, guns, targets on the
//! ground, and the smoke that all of them leave.

use crate::film::puff;
use crate::fly::{G, air};
use crate::gpu::*;
use crate::hangar::{plan, spec};
use crate::jet::{SLOTS, part};
use crate::land::{Land, height, under};
use crate::math::*;
use crate::props;
use crate::town::{self, Town};

pub const JETS: usize = 24;
pub const SITES: usize = 40;
pub const SHOTS: usize = 72;
pub const ROUNDS: usize = 768;
pub const BITS: usize = 3600;
pub const CHUNKS: usize = 144;
pub const TRAILS: usize = 160;
pub const KNOTS: usize = 72;
/// Whom a missile follows: jets from 0, sites from 100, and players from here on, each by his number.
pub const PLAYER: i32 = 1000;
/// Where the flying fortress stands among the sites, and the first car of the train.
pub const FORTRESS: usize = 20;
/// The way of the train: as many places, each so many metres from the last.
pub const RAILS: usize = 1000;
pub const STEP: f32 = 40.0;
/// Shells of great guns on their way.
const FLAKS: usize = 16;
pub const NOBODY: i32 = -1;
/// As many as can fly together.
pub const CREW: usize = 8;

/// One of the players as everybody else sees him. On a flight alone there is only the first.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Mate {
    /// Whether he takes part, and whether his aircraft is in the air.
    pub here: bool,
    pub on: bool,
    pub kind: u32,
    pub p: V3,
    pub v: V3,
    pub b: M34,
    pub flare: f32,
    /// Until when nobody fires another missile at him.
    pub calm: f32,
    /// What he tells of himself, for those that see him.
    pub look: Look,
    pub trails: [i32; 2],
    pub gun: f32,
    pub drawn_p: V3,
    pub drawn_b: M34,
    pub drawn: Look,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Look {
    pub load: f32,
    pub pull: f32,
    pub bank: f32,
    pub pedal: f32,
    pub core: f32,
    pub burn: f32,
    pub gear: f32,
    pub brake: f32,
    pub sweep: f32,
    pub hp: f32,
    pub target: i32,
    pub kills: u32,
    pub score: u32,
    pub ground: bool,
    pub firing: bool,
    /// He has no aircraft left to come back with.
    pub out: bool,
}
/// Something that the others have to hear of. What the numbers mean depends on what it is: see src/net.rs.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Word {
    pub what: u32,
    pub a: i32,
    pub b: i32,
    pub much: f32,
    pub p: V3,
    pub v: V3,
    pub d: V3,
    /// When it happened, on the clock of who tells it.
    pub at: i32,
}
pub mod word {
    pub const LAUNCH: u32 = 1;
    pub const LOST: u32 = 2;
    pub const HURT: u32 = 3;
    pub const KILL: u32 = 4;
    pub const SPAWN: u32 = 5;
    pub const SITE: u32 = 6;
    pub const SAY: u32 = 7;
    pub const FLARE: u32 = 8;
    pub const DOWN: u32 = 9;
}
pub const MAIL: usize = 64;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Jet {
    pub on: bool,
    pub p: V3,
    pub v: V3,
    pub b: M34,
    pub was: M34,
    pub hp: f32,
    pub full: f32,
    /// 0 flies with the player, 1 against.
    pub side: u32,
    pub kind: u32,
    pub ace: f32,
    pub mode: u32,
    pub clock: f32,
    pub target: i32,
    pub home: V3,
    pub roll: f32,
    pub load: f32,
    pub burn: f32,
    pub reload: f32,
    pub flares: u32,
    pub threat: f32,
    pub dying: f32,
    pub trail: [i32; 2],
    pub seed: u32,
    pub gun: f32,
    pub goal: bool,
    /// How close to roofs and ground this pilot dares to go.
    pub low: f32,
    /// Whether the others have still to hear of it, whether its gun fires, and for how long what is told of it from
    /// elsewhere does not count, since here it is already down.
    pub fresh: bool,
    /// One that only flies ahead, to be shot at, and one with a name.
    pub tame: bool,
    pub named: bool,
    pub firing: f32,
    pub gone: f32,
    pub drawn_p: V3,
    pub drawn_b: M34,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Site {
    pub on: bool,
    pub p: V3,
    pub yaw: f32,
    pub kind: u32,
    pub hp: f32,
    pub full: f32,
    pub v: V3,
    pub reload: f32,
    pub goal: bool,
    pub down: f32,
    pub aim: f32,
    /// Those that go to and fro do so between these two places.
    pub ends: [V3; 2],
    /// Until its gun fires again.
    pub gun: f32,
    pub fresh: bool,
    pub gone: f32,
    pub drawn_p: V3,
    pub drawn_yaw: f32,
}
impl Site {
    /// Whether it is in the air, so that nothing of it is left on the ground.
    pub fn flies(&self) -> bool {
        self.kind == props::HELI || self.kind == props::CRUISE || self.kind >= props::CORE && self.kind <= props::TURRET
    }
    /// The axes of the flying fortress, and where it is. It leans into its endless turn.
    pub fn frame(&self) -> M34 {
        M34 { t: self.p, ..M34::yaw(-self.yaw, ZERO).then(&M34::roll(if self.kind == props::BATTLE { 0.0 } else { -0.10 })) }
    }
    /// Whether a place lies inside of something large that flies.
    pub fn holds(&self, p: V3) -> bool {
        if !self.on {
            return false;
        }
        if self.kind == props::FORT {
            let q = self.frame().back(p - self.p) * (1.0 / props::HUGE);
            let (a, b, h) = props::fort_edge(q.x);
            let k = clamp((q.z - a) / (b - a), 0.0, 1.0);
            abs(q.x) < props::SPAN && q.z > a && q.z < b && abs(q.y) < h * min(4.0 * k, min(1.0, 1.6 * (1.0 - k)))
        } else if self.kind == props::BOMBER {
            let q = M34::yaw(-self.yaw, ZERO).back(p - self.p) * (1.0 / props::GIANT);
            let x = abs(q.x);
            abs(q.z) < 23.0 && x < 1.9 && abs(q.y) < 1.9 || x < 26.0 && abs(q.y - 0.75 + 0.035 * x) < 0.7 && q.z > -6.5 + 0.68 * x && q.z < 3.6 + 0.42 * x
        } else if self.kind == props::BATTLE {
            let q = M34::yaw(-self.yaw, ZERO).back(p - self.p);
            let x = abs(q.x);
            abs(q.z) < props::KEEL * 0.5 && x < props::beam(q.z) && q.y < 19.0 || abs(q.z - 4.0) < 58.0 && x < 15.0 && q.y < 34.0 || abs(q.z + 30.0) < 10.0 && x < 9.0 && q.y < 86.0
        } else {
            false
        }
    }
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Shot {
    pub on: bool,
    pub p: V3,
    pub v: V3,
    pub b: M34,
    pub was: M34,
    pub age: f32,
    /// The number of who fired, and that of the shot among his.
    pub by: i32,
    pub id: u32,
    pub target: i32,
    pub lost: bool,
    pub kind: u32,
    pub trail: i32,
    pub near: f32,
    pub spin: f32,
    pub drawn_p: V3,
    pub drawn_b: M34,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Round {
    pub on: bool,
    pub p: V3,
    pub v: V3,
    pub age: f32,
    pub mine: bool,
    /// Only to be seen: whether it hits is found out where it was fired.
    pub blank: bool,
    pub bright: bool,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Bit {
    pub p: V3,
    pub v: V3,
    pub age: f32,
    pub life: f32,
    pub s0: f32,
    pub s1: f32,
    pub kind: u32,
    pub color: V3,
    pub alpha: f32,
    pub seed: f32,
    pub heat: f32,
    pub spin: f32,
    pub drag: f32,
    pub sink: f32,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Chunk {
    pub on: bool,
    pub mesh: u32,
    pub p: V3,
    pub v: V3,
    pub b: M34,
    pub was: M34,
    pub axis: V3,
    pub rate: f32,
    pub age: f32,
    pub fire: f32,
    pub trail: i32,
    pub mid: V3,
    pub drawn_p: V3,
    pub drawn_b: M34,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Trail {
    pub on: bool,
    pub fed: bool,
    pub kind: u32,
    pub n: u32,
    pub head: u32,
    pub gap: f32,
    pub life: f32,
    pub wide: f32,
    pub grow: f32,
    pub color: V3,
    pub alpha: f32,
    pub seed: f32,
    pub knots: [(V3, f32, f32); KNOTS],
}
/// What the page should let be heard, and what the picture should flash with.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Event {
    pub kind: f32,
    pub p: V3,
    pub size: f32,
}
pub mod event {
    pub const BLAST: f32 = 1.0;
    pub const LAUNCH: f32 = 2.0;
    pub const HIT_ME: f32 = 3.0;
    pub const KILL: f32 = 4.0;
    pub const FLARE: f32 = 5.0;
    pub const MISS: f32 = 6.0;
    pub const GUN_HIT: f32 = 7.0;
    /// Flown under a bridge.
    pub const UNDER: f32 = 8.0;
    /// Something reached the tower that the player should guard.
    pub const TOWER: f32 = 9.0;
    /// A place found, by its number; a gate flown through, and one missed.
    pub const FOUND: f32 = 10.0;
    pub const GATE: f32 = 11.0;
    pub const PAST: f32 = 12.0;
    pub const THUNDER: f32 = 13.0;
    /// Home and standing on the runway.
    pub const HOME: f32 = 14.0;
    /// Something done that nobody had asked for, an enemy with a name shot down, and a step of a lesson learned.
    pub const SIDE: f32 = 15.0;
    pub const NAMED: f32 = 16.0;
    pub const STEP: f32 = 17.0;
}

#[repr(C)]
pub struct War {
    pub jets: [Jet; JETS],
    pub sites: [Site; SITES],
    pub shots: [Shot; SHOTS],
    pub rounds: [Round; ROUNDS],
    pub bits: [Bit; BITS],
    pub chunks: [Chunk; CHUNKS],
    pub trails: [Trail; TRAILS],
    pub nextbit: usize,
    pub nextchunk: usize,
    pub nextround: usize,
    pub events: [Event; 32],
    pub nevents: u32,
    pub flash: [(V3, V3, f32); 2],
    pub time: f32,
    pub seed: u32,
    /// All players, which of them sits here, and whether this is where the enemy is thought for.
    pub crew: [Mate; CREW],
    pub own: usize,
    pub chief: bool,
    /// Whether there are others at all.
    pub shared: bool,
    pub hurt: f32,
    /// What the others have to hear of, and what was done to each enemy here since they last did.
    pub mail: [Word; MAIL],
    pub nmail: usize,
    pub debt: [f32; JETS + SITES],
    pub shots_made: u32,
    /// Set when a missile of the player's hits or misses: which one, and what it did.
    pub ended: (i32, u32),
    pub kills: u32,
    pub ground_kills: u32,
    pub score: u32,
    pub hard: f32,
    pub wind: V3,
    /// Where the city was hit, how wide, and how long ago.
    pub scars: [(V3, f32, f32); crate::frame::SCARS],
    pub nextscar: usize,
    /// How many of them came through to the tower.
    pub through: u32,
    /// What cruise missiles go for in a real place, or nothing.
    pub prey: V3,
    /// The way of the train, how far its front has come on it, and how fast it is.
    pub rail: [V3; RAILS],
    pub nrail: usize,
    pub train: (f32, f32),
    /// Where great shells will burst, in how long, and how large.
    pub flaks: [(V3, f32, f32); FLAKS],
    /// What the wingmen are told: 0 as they like, 1 the target of the player, 2 to cover him, 3 each another enemy.
    pub order: u32,
    /// Whether they may use their long missiles, and what the player aims at.
    pub heavy: bool,
    pub mark: i32,
    /// The types in the air: that of the player and his wingmen, that of the enemy, that of his leaders, and another of each.
    pub types: [u32; 5],
}

impl War {
    /// Something blew up against a house.
    pub fn strike(&mut self, p: V3, size: f32) {
        self.scars[self.nextscar] = (p, 7.0 * size, 0.01);
        self.nextscar = (self.nextscar + 1) % self.scars.len();
        for _ in 0..(22.0 * size) as i32 {
            // Dust, and glass that rains down and glitters.
            let (d, a, b, c) = (self.any(), self.rnd(), self.rnd(), self.both());
            self.bit(Bit { p: p + d * (4.0 * size), v: d * (14.0 * size), age: -0.05 * a, life: 2.5 + 3.0 * b, s0: 2.5 * size, s1: (10.0 + 6.0 * a) * size, kind: puff::SMOKE, color: v3(0.36, 0.34, 0.31), alpha: 0.6, seed: a, heat: 0.0, spin: c * 2.0, drag: 1.6, sink: 1.0 });
            let e = self.any();
            self.bit(Bit { p, v: e * (30.0 * size) + UP * 8.0, age: 0.0, life: 1.6 + 1.6 * a, s0: 0.12, s1: 0.08, kind: puff::SPARK, color: v3(3.0, 3.4, 3.8), alpha: 0.9, seed: b, heat: 0.2, spin: 0.0, drag: 0.5, sink: 9.8 });
        }
    }
    pub fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        unit(self.seed.wrapping_mul(0x2545F491))
    }
    pub fn both(&mut self) -> f32 {
        self.rnd() * 2.0 - 1.0
    }
    pub fn any(&mut self) -> V3 {
        v3(self.both(), self.both(), self.both())
    }
    /// The number of the player who sits here, and what the others see of him.
    pub fn myself(&self) -> i32 {
        PLAYER + self.own as i32
    }
    pub fn seen(&mut self, p: V3, v: V3, b: M34) {
        let q = &mut self.crew[self.own];
        (q.p, q.v, q.b) = (p, v, b);
    }
    /// The player nearest to a place, or nobody.
    pub fn nearest(&self, p: V3) -> i32 {
        let mut best = (1e9, NOBODY);
        for (k, q) in self.crew.iter().enumerate() {
            let d = (q.p - p).len();
            if q.on && d < best.0 {
                best = (d, PLAYER + k as i32);
            }
        }
        best.1
    }
    /// Whether something large in the air, or a ship, lies on a path within two seconds and a half, and which way leads past it.
    pub fn giant(&self, p: V3, v: V3, a: V3) -> Option<V3> {
        for s in self.sites.iter().filter(|s| s.on && s.kind >= props::BOMBER && s.kind <= props::BATTLE && s.kind != props::TURRET) {
            for k in 1..17 {
                let t = 0.15 * k as f32;
                let q = p + (v - s.v) * t + a * (0.5 * t * t);
                if [ZERO, UP * 9.0, UP * -9.0].iter().any(|e| s.holds(q + *e)) {
                    // Over it for whoever is above its middle, under it for the others, and never down to the sea.
                    let way = v.norm();
                    let off = if p.y > s.p.y - 4.0 || s.kind == props::BATTLE { UP } else { -UP };
                    return Some((off - way * off.dot(way)).norm());
                }
            }
        }
        None
    }
    /// Where the train's way is after so many metres.
    pub fn along(&self, s: f32) -> V3 {
        let n = self.nrail.max(2);
        let t = clamp(s / STEP, 0.0, (n - 1) as f32 - 0.001);
        let k = t as usize;
        mix3(self.rail[k], self.rail[k + 1], t - k as f32)
    }
    /// How a car of the train stands: between its two bogies.
    pub fn car(&self, s: &Site) -> M34 {
        let at = self.train.0 - s.ends[0].x;
        let half = 0.36 * props::LONG[(s.ends[1].x as usize).min(3)];
        let (a, b) = (self.along(at + half), self.along(at - half));
        M34 { t: (a + b) * 0.5, ..M34::facing(a - b, UP) }
    }
    /// A great gun fires at where somebody will be. The shell bursts there, and hurts whoever is near.
    fn flak(&mut self, from: V3, who: i32, size: f32) {
        let him = self.crew[(who - PLAYER).max(0) as usize & 7];
        let t = (him.p - from).len() / 900.0;
        let e = self.any();
        let to = him.p + him.v * t + e * (110.0 - 50.0 * self.hard);
        let v = (to - from) * (1.0 / max(t, 0.1));
        self.boom(from, v * 0.03, 2.4, false);
        self.bit(Bit { p: from, v, age: 0.0, life: t, s0: 2.4, s1: 1.6, kind: puff::GLOW, color: v3(46.0, 26.0, 10.0), alpha: 1.0, seed: 0.0, heat: 1.0, spin: 0.0, drag: 0.0, sink: 0.0 });
        for q in self.flaks.iter_mut() {
            if q.2 <= 0.0 {
                *q = (to, t, size);
                return;
            }
        }
    }
    fn bursts(&mut self, dt: f32) {
        for k in 0..FLAKS {
            let (p, t, size) = self.flaks[k];
            if size <= 0.0 {
                continue;
            }
            self.flaks[k].1 = t - dt;
            if t > dt {
                continue;
            }
            self.flaks[k].2 = 0.0;
            self.boom(p, ZERO, size, false);
            for _ in 0..10 {
                // Black smoke that hangs in the sky.
                let (d, a, b) = (self.any(), self.rnd(), self.both());
                self.bit(Bit { p: p + d * (6.0 * size), v: d * (9.0 * size), age: -0.1 * a, life: 7.0 + 5.0 * a, s0: 6.0 * size, s1: 19.0 * size, kind: puff::SMOKE, color: v3(0.035, 0.032, 0.03), alpha: 0.85, seed: a, heat: 0.0, spin: b * 2.0, drag: 1.5, sink: 0.2 });
            }
            let me = self.crew[self.own];
            let far = (me.p - p).len();
            if me.on && far < 95.0 {
                let much = if far < 40.0 { 12.0 + 8.0 * self.hard } else { 4.0 + 3.0 * self.hard };
                let me = self.myself();
                self.harm(me, much, NOBODY);
            }
        }
    }
    /// Lets the others hear of something.
    pub fn post(&mut self, w: Word) {
        if self.shared && self.nmail < MAIL {
            self.mail[self.nmail] = w;
            self.nmail += 1;
        }
    }
    pub fn note(what: u32, a: i32, b: i32) -> Word {
        Word { what, a, b, much: 0.0, p: ZERO, v: ZERO, d: ZERO, at: 0 }
    }
    pub fn tell(&mut self, kind: f32, p: V3, size: f32) {
        self.events[(self.nevents & 31) as usize] = Event { kind, p, size };
        self.nevents += 1;
    }
    pub fn bit(&mut self, b: Bit) {
        self.bits[self.nextbit] = b;
        self.nextbit = (self.nextbit + 1) % BITS;
    }
    pub fn trail(&mut self, kind: u32, gap: f32, life: f32, wide: f32, grow: f32, color: V3, alpha: f32) -> i32 {
        // Alone there have always been fewer, and the enemy's luck hangs on how many there are.
        for k in 0..if self.shared { TRAILS } else { 56 } {
            if !self.trails[k].on {
                let seed = self.rnd();
                let t = &mut self.trails[k];
                (t.on, t.fed, t.kind, t.n, t.head, t.gap, t.life, t.wide, t.grow, t.color, t.alpha, t.seed) = (true, true, kind, 0, 0, gap, life, wide, grow, color, alpha, seed);
                return k as i32;
            }
        }
        -1
    }
    /// Leads a trail on to `p`. `much` says how thick it is there.
    pub fn feed(&mut self, k: i32, p: V3, much: f32) {
        if k < 0 {
            return;
        }
        let now = self.time;
        let t = &mut self.trails[k as usize];
        t.fed = true;
        let last = t.knots[((t.head + KNOTS as u32 - 1) % KNOTS as u32) as usize];
        if t.n == 0 || (last.0 - p).len() > t.gap {
            // It begins thin, not with a cut edge.
            t.knots[t.head as usize] = (p, now, much * min((t.n as f32 + 0.3) * 0.22, 1.0));
            t.head = (t.head + 1) % KNOTS as u32;
            t.n = (t.n + 1).min(KNOTS as u32);
        }
    }
    pub fn boom(&mut self, p: V3, v: V3, size: f32, ground: bool) {
        self.tell(event::BLAST, p, size);
        // What a blast looks like has lots of its own, so that it never changes how the battle goes.
        let luck = self.seed;
        self.seed = luck ^ 0x5bd1_e995 | 1;
        let k = if self.flash[0].2 > self.flash[1].2 { 1 } else { 0 };
        self.flash[k] = (p, v3(1.0, 0.62, 0.30) * (2600.0 * size * size), 1.0);
        // Whatever blows up on the sea throws up a column of water.
        let sea = ground && p.y < 2.1;
        if sea {
            for i in 0..34 {
                let (a, b, c, d) = (self.rnd(), self.rnd(), self.rnd(), self.any());
                let t = i as f32 / 34.0;
                let low = i % 4 == 0;
                let v = if low { v3(d.x, 0.10, d.z) * (22.0 * size.sqrt() * (0.6 + a)) } else { v3(d.x, 0.0, d.z) * (5.0 * size.sqrt()) + UP * ((16.0 + 34.0 * t) * size.sqrt()) };
                self.bit(Bit { p: p + v3(d.x, 0.0, d.z) * (2.0 * size) + UP * size, v, age: -0.05 * a, life: 2.8 + 2.4 * b, s0: 1.5 * size, s1: if low { 7.0 * size } else { (6.5 - 3.5 * t + 1.5 * c) * size }, kind: puff::SMOKE, color: v3(0.95, 0.99, 1.02), alpha: if low { 0.5 } else { 0.85 }, seed: c, heat: 0.0, spin: 0.0, drag: if low { 1.8 } else { 0.35 }, sink: if low { 0.0 } else { 9.0 } });
            }
        }
        // Fire that rolls out, cools from the outside and is left as smoke.
        for _ in 0..(13.0 + 7.0 * size) as i32 {
            let d = self.any();
            let d = if ground { v3(d.x, abs(d.y) * 1.3, d.z) } else { d };
            let (a, b, c, e) = (self.rnd(), self.rnd(), self.rnd(), self.rnd());
            let k = 0.07 + 0.10 * c;
            self.bit(Bit { p: p + d * (2.4 * size), v: v * 0.50 + d * (17.0 * size * (0.35 + a)), age: -0.05 * a, life: 3.3 + 3.6 * b + 0.5 * size, s0: 2.0 * size, s1: (6.0 + 5.5 * c) * size, kind: puff::FIRE, color: v3(k, k * 0.95, k * 0.9), alpha: 0.95, seed: e, heat: 1.25 + 0.35 * b, spin: 0.0, drag: 1.7, sink: -2.6 });
        }
        // Burning pieces shoot out of it, and each draws a finger of smoke behind it.
        for _ in 0..4 + min(size, 4.0) as i32 {
            let d = self.any().norm();
            let d = if ground { v3(d.x, abs(d.y) + 0.35, d.z) } else { d };
            let (a, e) = (self.rnd(), self.rnd());
            for i in 0..13 {
                let t = (i + 1) as f32 / 13.0;
                let (j, r) = (self.any(), 0.80 + 0.45 * self.rnd());
                self.bit(Bit { p: p + d * (2.0 * size), v: v * 0.50 + d * ((12.0 + (22.0 + 20.0 * a) * t) * (0.4 + 0.6 * size)) + j * (1.1 * size * (0.3 + t)), age: -0.01 * i as f32, life: 3.1 + 1.6 * (1.0 - t), s0: (1.2 - 0.8 * t) * size * r, s1: (4.2 - 2.9 * t) * size * r, kind: puff::FIRE, color: v3(0.11, 0.10, 0.095), alpha: 0.85, seed: e + r, heat: 1.0 + 0.4 * t, spin: 0.0, drag: 1.0, sink: 3.0 });
            }
        }
        if ground && !sea {
            // Dust runs along the ground, and earth is thrown up.
            for i in 0..20 {
                let (a, b, c) = (self.rnd(), self.rnd(), self.rnd());
                let r = (i as f32 + a) * (PI * 2.0 / 14.0);
                let (d, up) = (v3(cos(r), 0.0, sin(r)), i >= 14);
                let v = if up { d * (5.0 * size) + UP * ((16.0 + 22.0 * b) * size.sqrt()) } else { d * ((20.0 + 9.0 * b) * size) + UP * 1.5 };
                self.bit(Bit { p: p + d * (2.0 * size), v, age: -0.04 * a, life: 3.6 + 2.6 * b, s0: 1.6 * size, s1: (6.0 + 4.0 * c) * size, kind: puff::SMOKE, color: v3(0.44, 0.38, 0.30), alpha: 0.62, seed: c, heat: 0.0, spin: 0.0, drag: if up { 0.7 } else { 2.0 }, sink: if up { 7.0 } else { -0.2 } });
            }
        }
        for _ in 0..(26.0 * size) as i32 {
            let d = self.any().norm();
            let (a, b) = (self.rnd(), self.rnd());
            let d = if ground { v3(d.x, abs(d.y), d.z) } else { d };
            self.bit(Bit { p, v: v * 0.7 + d * (35.0 + 130.0 * a * size.sqrt()), age: 0.0, life: 0.5 + 1.4 * b, s0: 0.10, s1: 0.05, kind: puff::SPARK, color: v3(40.0, 17.0, 5.0), alpha: 1.0, seed: 0.0, heat: 1.0, spin: 0.0, drag: 0.9, sink: 9.0 });
        }
        self.bit(Bit { p, v, age: 0.0, life: 0.13, s0: 11.0 * size, s1: 19.0 * size, kind: puff::GLOW, color: v3(60.0, 38.0, 20.0), alpha: 1.0, seed: 0.0, heat: 1.0, spin: 0.0, drag: 0.0, sink: 0.0 });
        if !ground {
            self.bit(Bit { p, v, age: 0.0, life: 0.30, s0: 4.0 * size, s1: 44.0 * size, kind: puff::RING, color: ONE, alpha: 0.20, seed: 0.0, heat: 0.0, spin: 0.0, drag: 0.0, sink: 0.0 });
        }
        self.seed = luck;
    }
    pub fn chunk(&mut self, mesh: u32, b: &M34, p: V3, v: V3, rate: f32, fire: f32, mid: V3) {
        let axis = self.any().norm();
        let trail = if fire > 0.2 { self.trail(1, 9.0, 3.2, 1.0, 1.6, v3(0.07, 0.065, 0.06), 0.8) } else { -1 };
        let k = self.nextchunk;
        if self.chunks[k].on && self.chunks[k].trail >= 0 {
            self.trails[self.chunks[k].trail as usize].fed = false;
        }
        self.chunks[k] = Chunk { on: true, mesh, p, v, b: *b, was: M34 { t: p, ..*b }, axis, rate, age: 0.0, fire, trail, mid, drawn_p: p, drawn_b: *b };
        self.nextchunk = (k + 1) % if self.shared { CHUNKS } else { 72 };
    }
    /// Breaks an aircraft of a type into its parts, whose meshes are those of a slot.
    pub fn wreck(&mut self, slot: u32, kind: u32, b: &M34, p: V3, v: V3) {
        let first = SLOTS[slot as usize] as u32;
        let q = plan(kind);
        let along = |a: (f32, f32, f32), b: (f32, f32, f32), s: f32, c: f32| v3(mix(a.0, b.0, s), 0.0, mix(mix(a.1, b.1, s), mix(a.2, b.2, s), c));
        let (flap, ail, slat, tail) = (along(q.root, q.tip, 0.27, 0.87), along(q.root, q.tip, 0.68, 0.87), along(q.root, q.tip, 0.5, 0.08), along(q.troot, q.ttip, 0.5, 0.5));
        let fin = v3(q.fx + 0.4, q.fy + q.fhigh * 0.45, mix(q.froot.1, q.ftip.1, 0.45));
        self.boom(p, v, 1.7, false);
        // Wings and tails fly off; the body goes on burning.
        for (mesh, x, y, z) in [(4u32, flap.x, q.wy, flap.z), (5, -flap.x, q.wy, flap.z), (6, ail.x, q.wy, ail.z), (7, -ail.x, q.wy, ail.z), (8, tail.x, q.ty, tail.z), (9, -tail.x, q.ty, tail.z), (10, fin.x, fin.y, fin.z), (11, -fin.x, fin.y, fin.z), (2, slat.x, q.wy, slat.z), (3, -slat.x, q.wy, slat.z), (1, 0.0, 0.9, -5.0), (12, 0.0, 0.9, -0.8)] {
            if mesh == 11 && q.fins == 1 {
                continue;
            }
            let at = v3(x, y, z);
            let d = b.dir(at).norm();
            let (a, c, e) = (self.rnd(), self.rnd(), self.any());
            self.chunk(first + mesh, b, p + b.dir(at), v * (0.80 + 0.15 * a) + (d + e * 0.6) * (16.0 + 26.0 * c), 3.0 + 9.0 * a, if c > 0.5 { 0.8 } else { 0.1 }, at);
        }
        let a = self.rnd();
        self.chunk(first, b, p, v * 0.92, 1.0 + 1.5 * a, 1.0, ZERO);
        if q.swing > 0.0 {
            for (n, s) in [(0u32, 1.0f32), (1, -1.0)] {
                let (at, c, e) = (v3(s * mix(q.root.0, q.tip.0, 0.5), q.wy, slat.z + 1.0), self.rnd(), self.any());
                self.chunk(first + part::PANEL as u32 + n, b, p + b.dir(at), v * 0.86 + b.x * (s * 24.0) + e * 9.0, 2.0 + 4.0 * c, 0.6, at);
            }
        }
    }

    // ------------------------------------------------------------ targets
    /// Where a target is, how it moves, and whether it is still there.
    pub fn about(&self, k: i32) -> (V3, V3, bool) {
        if k >= PLAYER {
            let q = &self.crew[(k - PLAYER) as usize & 7];
            (q.p, q.v, q.on)
        } else if k >= 100 && ((k - 100) as usize) < SITES {
            let s = &self.sites[(k - 100) as usize];
            (if s.kind == props::FORT { s.frame().point(props::REACTOR * props::HUGE) } else if s.flies() { s.p } else { s.p + UP * if s.kind == props::BATTLE { 46.0 } else if s.kind == props::TRAIN { 9.0 } else { 6.0 } }, s.v, s.on && (s.kind != props::FORT && s.kind != props::BATTLE || s.goal))
        } else if k >= 0 && (k as usize) < JETS {
            let j = &self.jets[k as usize];
            (j.p, j.v, j.on && j.dying <= 0.0)
        } else {
            (ZERO, ZERO, false)
        }
    }
    /// Whether one more missile may go for a player. More than he can keep track of is no fun.
    fn room(&self, who: i32) -> bool {
        let n = self.shots.iter().filter(|s| s.on && !s.lost && s.target == who).count();
        n < if self.hard < 0.25 { 1 } else if self.hard < 0.75 { 2 } else { 4 } && self.time > self.crew[(who - PLAYER) as usize & 7].calm
    }
    /// Whether it is found out here if a shot hits: a player knows that of what is meant for him and of what he fired.
    /// So he always sees what he gets, however late the others hear of it.
    fn judge(&self, by: i32, target: i32) -> bool {
        !self.shared || if target >= PLAYER { target == self.myself() } else if by >= PLAYER { by == self.myself() } else { self.chief }
    }
    /// The number of points for something hostile.
    fn worth(&self, k: i32) -> u32 {
        if k >= 100 {
            let s = &self.sites[(k - 100) as usize];
            if s.kind == props::FORT || s.kind == props::BATTLE { 8000 } else if s.kind == props::BOMBER { 2500 } else if s.kind == props::GUN || s.kind == props::TRAIN { 1500 } else if s.goal { 1200 } else { 500 }
        } else { 1000 + (self.jets[k as usize].ace * 1500.0) as u32 }
    }
    /// Counts what one of the players has shot down.
    pub fn credit(&mut self, k: i32, by: i32) {
        if by == self.myself() {
            if k >= 100 {
                self.ground_kills += 1;
                self.score += self.worth(k);
            } else if self.jets[k as usize].side == 1 {
                self.kills += 1;
                self.score += self.worth(k);
            }
        }
    }
    /// Hits something. Whoever does not think for the enemy sees at once what comes of it, and tells the one who does.
    pub fn harm(&mut self, k: i32, much: f32, by: i32) {
        if k >= PLAYER {
            if k != self.myself() {
                return;
            }
            let much = if much < 90.0 { much * spec(self.crew[self.own].kind).frail } else { much };
            self.hurt += much;
            if much > 10.0 {
                // Time to get over it.
                self.crew[self.own].calm = self.time + 5.0 - 3.5 * self.hard;
            }
            let p = self.crew[self.own].p;
            self.tell(event::HIT_ME, p, much);
            return;
        }
        if !self.chief {
            self.debt[if k >= 100 { JETS + (k - 100) as usize } else { k as usize }] += much;
        }
        self.wound(k, much, by);
    }
    pub fn wound(&mut self, k: i32, much: f32, by: i32) {
        let gone = if self.chief { 0.0 } else { 1.5 };
        if k >= 100 {
            let s = &mut self.sites[(k - 100) as usize];
            // The heart of the tunnel is shut away until the way to it is open.
            if !s.on || (s.kind == props::CORE || s.kind == props::FORT || s.kind == props::BATTLE) && !s.goal {
                return;
            }
            s.hp -= much;
            if s.hp <= 0.0 {
                s.on = false;
                let (p, kind, v, up) = (s.p, s.kind, s.v, s.flies());
                s.down = if up { 0.0 } else { 0.01 };
                let b = M34::yaw(-s.yaw, ZERO);
                let big = if kind == props::SHIP { 3.4 } else if kind == props::CORE || kind == props::FORT || kind == props::BATTLE { 5.0 } else if kind == props::BOMBER { 5.0 } else if kind == props::GUN || kind == props::TRAIN { 3.6 } else if up { 1.5 } else { 2.3 };
                self.boom(if up { p } else { p + UP * 5.0 }, v, big, !up);
                if kind == props::BOMBER {
                    // It goes down slowly, in one piece and burning from one wing tip to the other.
                    let a = self.both();
                    self.chunk(props::BOMBER_M as u32, &b, p, v * 0.95, 0.16 + 0.08 * a, 1.0, ZERO);
                    for k in 0..7 {
                        let (e, c) = (self.any(), self.rnd());
                        let x = 19.0 * (k as f32 - 3.0);
                        self.boom(p + b.x * x + b.z * (0.6 * abs(x)) + e * 7.0, v * 0.85, 2.0 + 1.6 * c, false);
                    }
                }
                if kind == props::TRAIN && self.sites[(k - 100) as usize].ends[1].x == 3.0 {
                    // Freight takes its neighbours along.
                    let n = (k - 100) as usize;
                    self.boom(p + UP * 14.0, v, 5.0, true);
                    self.boom(p + UP * 40.0, UP * 30.0, 4.0, false);
                    for q in [n - 1, n + 1] {
                        if q < SITES && self.sites[q].on && self.sites[q].kind == props::TRAIN {
                            self.harm(100 + q as i32, 130.0, by);
                        }
                    }
                }
                if kind == props::HELI {
                    // It falls, turning, and the rotor goes its own way.
                    let (a, c) = (self.rnd(), self.any());
                    self.chunk(props::HELI_M as u32, &b, p, v * 0.8 + c * 6.0, 2.0 + 3.0 * a, 1.0, ZERO);
                    self.chunk(props::ROTOR as u32, &b, p + UP * 2.4, v + c * 22.0 + UP * 14.0, 9.0, 0.0, ZERO);
                }
                self.tell(event::KILL, p, big);
                self.sites[(k - 100) as usize].gone = gone;
                self.fell(k, by);
            }
        } else {
            let j = &mut self.jets[k as usize];
            if !j.on || j.dying > 0.0 {
                return;
            }
            j.hp -= much;
            j.threat = 1.0;
            if j.hp <= 0.0 {
                let (b, p, v, kind) = (j.b, j.p, j.v, j.kind);
                j.on = false;
                let trails = j.trail;
                j.trail = [-1, -1];
                j.gone = gone;
                for t in trails {
                    if t >= 0 {
                        self.trails[t as usize].fed = false;
                    }
                }
                self.wreck(kind, self.types[kind as usize], &b, p, v);
                self.tell(event::KILL, p, 2.0);
                self.fell(k, by);
            } else {
                let p = j.p;
                let v = j.v;
                self.boom(p, v, 0.7, false);
            }
        }
    }

    /// The one who thinks for the enemy says whose it was.
    fn fell(&mut self, k: i32, by: i32) {
        if self.chief {
            self.credit(k, by);
            self.post(War::note(word::KILL, k, by));
        }
    }

    // ------------------------------------------------------------ missiles
    pub fn launch(&mut self, by: i32, p: V3, b: &M34, v: V3, target: i32, kind: u32) -> i32 {
        self.shots_made += 1;
        // Those of different players must not have the same number.
        let id = self.own as u32 | (self.shots_made & 8191) << 3;
        let k = self.shoot(by, id, p, b, v, target, kind);
        if k >= 0 {
            self.post(Word { much: kind as f32, p, v, d: -b.z, ..War::note(word::LAUNCH, by | (id as i32) << 12, target) });
        }
        k
    }
    pub fn shoot(&mut self, by: i32, id: u32, p: V3, b: &M34, v: V3, target: i32, kind: u32) -> i32 {
        for k in 0..SHOTS {
            if self.shots[k].on {
                continue;
            }
            let c = v3(0.62, 0.62, 0.64);
            if target >= PLAYER {
                // Some seconds until the next one.
                let q = &mut self.crew[(target - PLAYER) as usize & 7];
                q.calm = max(q.calm, self.time + if self.hard < 0.25 { 9.0 } else if self.hard < 0.75 { 7.0 } else { 2.0 });
            }
            let trail = self.trail(0, 11.0, if by >= PLAYER { 7.5 } else { 6.0 }, 0.55, 0.55, c, 0.92);
            self.shots[k] = Shot { on: true, p, v, b: *b, was: M34 { t: p, ..*b }, age: 0.0, by, id, target, lost: target < 0, kind, trail, near: 1e9, spin: 0.0, drawn_p: p, drawn_b: *b };
            self.tell(event::LAUNCH, p, if by == self.myself() { 1.0 } else { 0.6 });
            return k as i32;
        }
        -1
    }
    fn missiles(&mut self, dt: f32, land: &Land, town: &Town) {
        for k in 0..SHOTS {
            let mut s = self.shots[k];
            if !s.on {
                continue;
            }
            s.was = M34 { t: s.p, ..s.b };
            s.age += dt;
            let (tp, tv, there) = self.about(s.target);
            let mine = s.by == self.myself();
            let judge = self.judge(s.by, s.target);
            let speed = s.v.len();
            // Falls clear of the rail before the motor lights.
            let lit = s.age > 0.22 && s.age < 3.4;
            let mut a = ZERO;
            if there && !s.lost && s.age > 0.32 {
                let r = tp - s.p;
                let d = r.len();
                // A steady bearing means that both will meet.
                let vr = tv - s.v;
                let turn = r.cross(vr) * (1.0 / max(d * d, 1.0));
                a = -(s.v * (1.0 / speed)).cross(turn) * (4.2 * vr.len()) + UP * G;
                let most = (if s.by >= PLAYER || s.by >= 0 && s.by < 100 && self.jets[s.by as usize].side == 0 { 38.0 } else { 19.0 + 7.0 * self.hard }) * G * clamp(speed / 620.0, 0.35, 1.1);
                let l = a.len();
                if l > most {
                    a = a * (most / l);
                }
                // The seeker cannot look over its shoulder.
                let look = r.dot(s.v) / (d * speed);
                if look < if s.by >= PLAYER { 0.25 } else { 0.5 } && s.age > 0.9 {
                    s.lost = true;
                }
                if s.target >= PLAYER && judge && self.crew[self.own].flare > 0.0 && d < 2600.0 && self.rnd() < dt * (2.1 - 0.8 * self.hard) {
                    s.lost = true;
                    self.post(War::note(word::LOST, s.id as i32, 0));
                }
                // From where it was to where it is, how near did it pass?
                let rel = s.v - tv;
                let t = clamp(r.dot(rel) / max(rel.dot(rel), 1.0), 0.0, dt * 1.5);
                let miss = (r - rel * t).len();
                let reach = if s.target >= 100 && s.target < 1000 { [16.0f32, 16.0, 16.0, 16.0, 30.0, 16.0, 16.0, 16.0, 30.0, 32.0, 32.0, 20.0, 40.0, 24.0, 24.0][(self.sites[(s.target - 100) as usize].kind as usize).min(14)] } else { 11.0 };
                if miss < reach {
                    s.on = false;
                    let much = if s.target >= PLAYER { 13.0 + 4.0 * self.hard + 14.0 * self.hard * self.hard } else { 100.0 };
                    let p = s.p + rel * t;
                    self.boom(p, tv * 0.6, 0.9, false);
                    if judge {
                        self.harm(s.target, much, s.by);
                    }
                    if mine {
                        self.ended = (k as i32, if self.about(s.target).2 { 1 } else { 2 });
                    }
                } else if d > s.near + 60.0 && s.age > 1.2 && r.dot(rel) < 0.0 {
                    s.lost = true;
                }
                s.near = min(s.near, d);
            }
            let (rho, _) = air(s.p.y);
            let way = s.v * (1.0 / max(speed, 1.0));
            let push = if lit { 265.0 } else { 0.0 };
            let slow = speed * speed * rho * 0.00020;
            s.v = s.v + (way * (push - slow) + a - UP * G) * dt;
            if s.age < 0.30 {
                s.v = s.v - s.b.y * (14.0 * dt);
            }
            s.p = s.p + s.v * dt;
            s.spin += dt * 3.0;
            if s.age > 0.28 {
                let t = M34::facing(s.v, s.b.y);
                s.b = M34 { t: ZERO, ..t };
            }
            if s.age > 0.24 && s.trail >= 0 {
                let much = if lit { 1.0 } else { clamp(1.0 - (s.age - 3.4) * 1.6, 0.0, 1.0) };
                if much > 0.0 {
                    self.feed(s.trail, s.p + s.b.z * 1.9, much);
                }
            }
            let floor = under(land, s.p);
            if s.on && s.p.y < floor + 1.0 {
                s.on = false;
                self.boom(v3(s.p.x, floor + 1.0, s.p.z), ZERO, 0.9, true);
                if mine {
                    self.ended = (k as i32, 0);
                }
            }
            // A house stops it, whoever it was meant for, and so does the hull of the fortress.
            if s.on && (town.hits(s.p, 1.0) || self.sites[FORTRESS].kind == props::FORT && self.sites[FORTRESS].holds(s.p)) {
                s.on = false;
                let p = s.p - way * 4.0;
                self.boom(p, ZERO, 1.0, false);
                self.strike(p, 1.4);
                // Close enough counts.
                if mine && there && s.target >= 100 && (tp - p).len() < 42.0 {
                    self.harm(s.target, 100.0, s.by);
                    self.ended = (k as i32, if self.about(s.target).2 { 1 } else { 2 });
                } else if mine {
                    self.ended = (k as i32, 0);
                }
            }
            if s.on && s.age > if s.lost { 6.0 } else { 11.0 } {
                s.on = false;
                if mine {
                    self.ended = (k as i32, 0);
                    self.tell(event::MISS, s.p, 1.0);
                }
            }
            if !s.on && s.trail >= 0 {
                self.trails[s.trail as usize].fed = false;
            }
            self.shots[k] = s;
        }
    }

    // ------------------------------------------------------------ guns
    pub fn fire(&mut self, p: V3, v: V3, d: V3, spread: f32, mine: bool, blank: bool) {
        let e = self.any();
        let k = self.nextround;
        self.rounds[k] = Round { on: true, p, v: v + (d + e * spread).norm() * 1040.0, age: 0.0, mine, blank, bright: blank || k % 3 == 0 };
        self.nextround = (k + 1) % ROUNDS;
    }
    fn bullets(&mut self, dt: f32, land: &Land, town: &Town) {
        for k in 0..ROUNDS {
            let mut r = self.rounds[k];
            if !r.on {
                continue;
            }
            r.age += dt;
            let step = r.v * dt;
            let mut hit = NOBODY;
            let mut near = |p: V3, v: V3, size: f32| {
                let (q, u) = (p - r.p, step - v * dt);
                let t = clamp(q.dot(u) / max(u.dot(u), 1e-6), 0.0, 1.0);
                (q - u * t).len() < size
            };
            if r.mine {
                for j in 0..JETS {
                    let t = &self.jets[j];
                    if t.on && t.side == 1 && near(t.p, t.v, 7.0) {
                        hit = j as i32;
                    }
                }
                for j in 0..SITES {
                    let t = &self.sites[j];
                    if t.on && near(if t.flies() { t.p } else { t.p + UP * 5.0 }, t.v, if t.kind == props::SHIP { 24.0 } else if t.kind == props::BOMBER || t.kind == props::FORT || t.kind == props::BATTLE { 30.0 } else if t.kind > props::TURRET { 18.0 } else { 11.0 }) {
                        hit = 100 + j as i32;
                    }
                }
            } else {
                for (n, q) in self.crew.iter().enumerate() {
                    if q.on && near(q.p, q.v, 6.0) {
                        hit = PLAYER + n as i32;
                    }
                }
            }
            r.p = r.p + step;
            r.v.y -= G * dt;
            let floor = under(land, r.p);
            let wall = hit == NOBODY && town.hits(r.p, 0.0);
            if hit != NOBODY || wall || r.p.y < floor {
                r.on = false;
                let p = if wall { r.p - step * 0.6 } else if hit != NOBODY { r.p } else { v3(r.p.x, floor + 0.5, r.p.z) };
                let (a, b) = (self.rnd(), self.any());
                self.bit(Bit { p, v: b * 6.0 + UP * 3.0, age: 0.0, life: 0.5 + 0.5 * a, s0: 0.5, s1: 3.0, kind: puff::SMOKE, color: if hit != NOBODY { v3(0.3, 0.3, 0.3) } else if wall { v3(0.42, 0.40, 0.37) } else if floor <= 0.0 { v3(0.8, 0.85, 0.9) } else { v3(0.30, 0.25, 0.19) }, alpha: 0.6, seed: a, heat: 0.0, spin: a * 6.0, drag: 2.0, sink: 0.0 });
                if hit != NOBODY {
                    self.bit(Bit { p, v: b * 30.0, age: 0.0, life: 0.18, s0: 1.2, s1: 0.4, kind: puff::GLOW, color: v3(30.0, 18.0, 8.0), alpha: 1.0, seed: 0.0, heat: 1.0, spin: 0.0, drag: 1.0, sink: 0.0 });
                    if r.mine && !r.blank {
                        self.tell(event::GUN_HIT, p, 0.3);
                    }
                    if !r.blank {
                        // Only the player's own rounds count for him, and those of his wingmen.
                        self.harm(hit, if hit >= PLAYER { 0.8 + 0.9 * self.hard } else { 7.0 }, if r.mine { self.myself() } else { NOBODY });
                    }
                }
            }
            if r.age > 1.7 {
                r.on = false;
            }
            self.rounds[k] = r;
        }
    }

    // ------------------------------------------------------------ pilots
    pub fn spawn(&mut self, k: usize, p: V3, heading: f32, side: u32, ace: f32, home: V3, goal: bool) {
        let kind = if side == 0 { 0 } else if ace < 0.5 { 1 } else { 2 };
        // Every other pair, and every other leader, is of the second type.
        let other = if kind == 1 { k & 2 != 0 } else { k & 1 != 0 };
        let kind = if kind > 0 && other && self.types[kind as usize + 2] < 90 { kind + 2 } else { kind };
        let b = M34::yaw(-heading, ZERO);
        let seed = 77 + k as u32 * 31;
        self.jets[k] = Jet { on: true, p, v: -b.z * 230.0, b, was: M34 { t: p, ..b }, hp: if ace > 0.5 { 180.0 } else { 100.0 }, full: if ace > 0.5 { 180.0 } else { 100.0 }, side, kind, ace, mode: 0, clock: 0.0, target: NOBODY, home, roll: 0.0, load: 1.0, burn: 0.0, reload: 6.0 + (if k < 12 { k } else { k - 12 }) as f32 * 1.7, flares: 3 + (ace * 4.0) as u32, threat: 0.0, dying: 0.0, trail: [-1, -1], seed, gun: 0.0, goal, low: 420.0, fresh: true, tame: false, named: false, firing: 0.0, gone: 0.0, drawn_p: p, drawn_b: b };
    }
    /// Which player an enemy goes for: he stays with one, and others go for those who have fewer after them.
    fn quarry(&self, k: usize, j: &Jet) -> i32 {
        if !self.shared {
            // Some go for the wingmen, so that not all are upon the player.
            return if k % 4 == 3 && self.jets[JETS - 1].on { JETS as i32 - 1 } else { self.myself() };
        }
        let (at, _, there) = self.about(j.target);
        if j.target >= PLAYER && there && (at - j.p).len() < 9000.0 {
            return j.target;
        }
        let mut best = (1e9, NOBODY);
        for (n, q) in self.crew.iter().enumerate() {
            let id = PLAYER + n as i32;
            let taken = self.jets.iter().filter(|e| e.on && e.side == 1 && e.target == id).count();
            let c = (q.p - j.p).len() + 2500.0 * taken as f32;
            if q.on && c < best.0 {
                best = (c, id);
            }
        }
        best.1
    }
    /// Fires the gun of an aircraft at what it is after.
    fn strafe(&mut self, j: &Jet, tp: V3, tv: V3) {
        let (to, nose) = (tp - j.p, -j.b.z);
        let far = to.len();
        let skill = 0.45 + 0.30 * self.hard + 0.35 * j.ace;
        let aim = (to + tv * (far / 1040.0) - j.v * (far / 1040.0)).norm();
        self.fire(j.p + nose * 8.0, j.v, mix3(nose, aim, 0.8).norm(), 0.016 - 0.006 * skill, j.side == 0, false);
    }
    /// What an aircraft leaves behind: vortices from the wing tips when it pulls, and smoke when it is hit.
    fn wisps(&mut self, j: &mut Jet, dt: f32) {
        let hard = smooth(4.2, 7.0, j.load);
        if hard > 0.0 && j.trail[0] < 0 {
            j.trail = [self.trail(2, 9.0, 1.3, 0.12, 0.35, v3(0.9, 0.92, 0.95), 0.30), self.trail(2, 9.0, 1.3, 0.12, 0.35, v3(0.9, 0.92, 0.95), 0.30)];
        }
        if j.trail[0] >= 0 {
            let own = plan(self.types[j.kind as usize]);
            let tip = own.wing_tip(0.3) - own.balance();
            for (n, s) in [1.0f32, -1.0].iter().enumerate() {
                let q = j.p + j.b.dir(v3(tip.x * s, tip.y, tip.z));
                self.feed(j.trail[n], q, hard);
                if hard <= 0.0 && j.trail[n] >= 0 {
                    self.trails[j.trail[n] as usize].fed = false;
                }
            }
            if hard <= 0.0 {
                j.trail = [-1, -1];
            }
        }
        if j.hp < 60.0 && self.rnd() < dt * 24.0 {
            let (a, b) = (self.rnd(), self.both());
            self.bit(Bit { p: j.p + j.b.z * 6.0, v: j.v * 0.3, age: 0.0, life: 1.8, s0: 0.8, s1: 5.0, kind: puff::SMOKE, color: v3(0.10, 0.10, 0.10), alpha: 0.6, seed: a, heat: 0.0, spin: b * 3.0, drag: 1.2, sink: -1.0 });
        }
    }
    /// Aircraft that somebody else thinks for: where they are has been set already, and here follows what they leave.
    fn mirror(&mut self, dt: f32) {
        for k in 0..JETS {
            let mut j = self.jets[k];
            j.gone = max(j.gone - dt, 0.0);
            if j.on {
                j.clock += dt;
                let (tp, tv, there) = self.about(j.target);
                j.gun -= dt;
                if j.firing > 0.0 && there && j.gun < 0.0 {
                    j.gun = 0.07;
                    self.strafe(&j, tp, tv);
                }
                self.wisps(&mut j, dt);
            }
            self.jets[k] = j;
        }
    }
    /// The other players, as they tell of themselves.
    fn mates(&mut self, dt: f32) {
        for n in 0..CREW {
            let mut q = self.crew[n];
            q.flare = max(q.flare - dt, 0.0);
            if n != self.own && q.here {
                let hard = if q.on { smooth(3.6, 6.8, abs(q.look.load)) * smooth(6000.0, 2500.0, q.p.y) } else { 0.0 };
                let own = plan(q.kind);
                let cg = own.balance();
                let tip = own.wing_tip(q.look.sweep);
                for (i, s) in [1.0f32, -1.0].iter().enumerate() {
                    if hard > 0.02 {
                        if q.trails[i] < 0 {
                            q.trails[i] = self.trail(2, 6.0, 1.7, 0.07, 0.30, v3(0.92, 0.94, 0.97), 0.50);
                        }
                        let at = q.p + q.b.dir(v3(tip.x * s, tip.y, tip.z) - cg);
                        self.feed(q.trails[i], at, hard);
                    } else if q.trails[i] >= 0 {
                        self.trails[q.trails[i] as usize].fed = false;
                        q.trails[i] = -1;
                    }
                }
                q.gun -= dt;
                if q.on && q.look.firing && q.gun < 0.0 {
                    // Only the bright ones.
                    q.gun = 0.0375;
                    let at = q.p + q.b.dir(v3(0.62, 0.52, -4.1) - cg);
                    self.fire(at, q.v, -q.b.z, 0.0022, true, true);
                }
                if q.on && q.look.hp < 40.0 && self.rnd() < dt * 24.0 {
                    let (a, b) = (self.rnd(), self.both());
                    self.bit(Bit { p: q.p + q.b.z * 6.0, v: q.v * 0.3, age: 0.0, life: 1.8, s0: 0.8, s1: 5.0, kind: puff::SMOKE, color: v3(0.10, 0.10, 0.10), alpha: 0.6, seed: a, heat: 0.0, spin: b * 3.0, drag: 1.2, sink: -1.0 });
                }
            }
            self.crew[n] = q;
        }
    }
    fn pilots(&mut self, dt: f32, land: &Land, town: &Town) {
        if !self.chief {
            return self.mirror(dt);
        }
        for k in 0..JETS {
            let mut j = self.jets[k];
            if !j.on {
                continue;
            }
            j.was = M34 { t: j.p, ..j.b };
            if j.clock == 0.0 && j.side == 1 {
                // Not inside a mountain.
                j.p.y = max(j.p.y, height(land, j.p.x, j.p.z) + 300.0);
            }
            j.clock += dt;
            j.threat = max(j.threat - dt * 0.4, 0.0);
            let speed = j.v.len();
            let nose = -j.b.z;
            // Is a missile coming?
            let mut danger = (1e9, ZERO, -1);
            for (n, s) in self.shots.iter().enumerate() {
                if s.on && !s.lost && s.target == k as i32 {
                    let d = (s.p - j.p).len();
                    if d < danger.0 {
                        danger = (d, s.p, n as i32);
                    }
                }
            }
            // Whom to go for.
            let mut t = NOBODY;
            let me = self.crew[self.own];
            if j.side == 1 {
                t = self.quarry(k, &j);
                j.target = t;
            } else {
                // Under cover, those near the player count. When they spread out, each leaves the other his own.
                let from = if self.order == 2 { me.p } else { j.p };
                let mate = &self.jets[if k == JETS - 1 { JETS - 2 } else { JETS - 1 }];
                let taken = if self.order == 3 && mate.on && k != JETS - 1 { mate.target } else { NOBODY };
                let mut best = [9000.0f32, 15_000.0, 3500.0, 15_000.0][self.order.min(3) as usize];
                let mut second = NOBODY;
                for (n, e) in self.jets.iter().enumerate() {
                    let d = (e.p - from).len();
                    if e.on && e.side == 1 && d < best {
                        if n as i32 == taken {
                            second = taken;
                        } else {
                            (best, t) = (d, n as i32);
                        }
                    }
                }
                if t == NOBODY {
                    t = second;
                }
                let deep = self.mark >= 100 && self.sites[(self.mark - 100) as usize].kind == props::CORE;
                if self.order == 1 && !deep && self.about(self.mark).2 {
                    t = self.mark;
                }
                j.target = t;
            }
            let (tp, tv, there) = self.about(t);
            let to = tp - j.p;
            let far = to.len();
            let mut want = (j.home - j.p).norm();
            let mut pull = 3.0;
            let mut fast = 235.0;
            // Some types are quicker or turn better than others.
            let (quick, agile) = if j.side == 1 { spec(self.types[j.kind as usize]).foe } else { (1.0, 1.0) };
            // The player it is after.
            let him = if t >= PLAYER { self.crew[(t - PLAYER) as usize & 7] } else { me };
            let shy = spec(him.kind).seen;
            let skill = 0.45 + 0.30 * self.hard + 0.35 * j.ace;
            let leash = if self.order == 1 || self.order == 3 { 15_000.0 } else { 6500.0 };
            // Whoever covers does not let himself be drawn away.
            let astray = self.order == 2 && (j.p - me.p).len() > 1500.0;
            if j.side == 0 && (t == NOBODY || !there || far > leash || astray) {
                // Holds its place beside the player.
                let s = if k == JETS - 1 { 1.0 } else { -1.0 };
                let slot = me.p + me.b.x * (46.0 * s) + me.b.z * 38.0 + UP * 4.0;
                let d = slot - j.p;
                want = (d + me.v * 2.6).norm();
                fast = clamp(me.v.len() + d.dot(me.v.norm()) * 0.22, 130.0, 420.0);
                pull = 7.0;
            } else if there && far < 15000.0 {
                // Aims ahead of the target, and breaks off when it gets too near.
                let lead = clamp(far / 900.0, 0.0, 2.2) * (0.5 + 0.5 * skill);
                want = (to + tv * lead).norm();
                pull = 4.2 + 3.6 * skill;
                fast = clamp((230.0 + (far - 700.0) * 0.05) * quick, 190.0, 350.0 * quick);
                let ahead = nose.dot(to) / max(far, 1.0);
                if j.mode == 1 {
                    want = (j.b.y * 0.7 + nose + v3(0.0, 0.35, 0.0)).norm();
                    if j.clock > 2.4 {
                        (j.mode, j.clock) = (0, 0.0);
                    }
                } else if far < 420.0 {
                    (j.mode, j.clock) = (1, 0.0);
                }
                // Behind him: turn in hard, weaving so that a gun has a hard time.
                if t >= PLAYER {
                    let his = -him.b.z;
                    if his.dot(to) < -0.86 * far && far < 1700.0 {
                        let s = gpu_sin(j.clock * 1.1 + j.seed as f32);
                        want = (nose + j.b.x * (1.4 * s) + UP * (0.5 * gpu_cos(j.clock * 0.7)) + j.b.y * 0.8).norm();
                        pull = 5.0 + 3.4 * skill;
                    }
                }
                j.reload -= dt;
                let long = j.side == 0 && self.heavy && t < 100;
                let reach = if long { 6000.0 } else if t >= PLAYER { 3600.0 * shy } else { 3600.0 };
                if ahead > 0.90 && far > 650.0 && far < reach && j.reload < 0.0 && (t < PLAYER || self.room(t)) && town.clear(j.p, tp) {
                    j.reload = ((13.0 - 5.0 * skill) + 6.0 * self.rnd()) * if long { 1.5 } else if j.side == 0 { 2.4 } else { 1.0 };
                    let (p, b, v) = (j.p - j.b.y * 0.9, j.b, j.v);
                    self.launch(k as i32, p, &b, v, t, long as u32);
                }
                j.gun -= dt;
                if ahead > 0.996 && far < 950.0 && j.gun < 0.0 && town.clear(j.p, tp) {
                    j.gun = 0.07;
                    j.firing = 0.25;
                    self.strafe(&j, tp, tv);
                }
            }
            if j.tame {
                // Straight on, for somebody who learns.
                (want, pull, fast) = ((j.home - j.p).norm(), 2.0, 165.0);
                j.reload = 9.0;
            } else if danger.0 < 2600.0 {
                // Across the missile's path, and flares when it is close.
                let r = (danger.1 - j.p).norm();
                let side = r.cross(UP).norm();
                let side = if side.dot(nose) < 0.0 { -side } else { side };
                want = (side + v3(0.0, -0.25, 0.0) + j.b.y * 0.25).norm();
                pull = 5.5 + 3.5 * skill;
                fast = 340.0;
                if j.flares > 0 && danger.0 < 900.0 && self.rnd() < dt * (0.55 + 1.5 * j.ace) {
                    j.flares -= 1;
                    let (p, v, b) = (j.p, j.v, j.b);
                    self.flare(p, v, &b);
                    self.post(War::note(word::FLARE, k as i32, 0));
                    if self.rnd() < 0.26 + 0.40 * j.ace {
                        self.shots[danger.2 as usize].lost = true;
                        let id = self.shots[danger.2 as usize].id;
                        self.post(War::note(word::LOST, id as i32, 0));
                    }
                }
            }
            // The ground comes first.
            let (jp, jv) = (j.p, j.v);
            let ahead = |s: f32| {
                let q = jp + jv * s;
                q.y - max(max(height(land, q.x, q.z), 0.0), town.below(q))
            };
            let low = min(ahead(0.0), min(ahead(1.6), min(ahead(3.2), ahead(5.0) + 80.0)));
            if low < j.low {
                want = mix3(want, v3(nose.x, 0.0, nose.z).norm() + UP * 0.9, smooth(j.low, j.low * 0.45, low)).norm();
                pull = max(pull, 7.5);
            }
            // And the houses before that.
            if j.p.y < town::ROOF && town.meets(j.p, j.v, j.b.y * (j.load * G) - UP * G, 2.6, 13.0) < 1e8 {
                let (out, _, _) = town.way_out(j.p, j.v, j.b.y, 62.0, |q: V3| max(height(land, q.x, q.z), 0.0) + 12.0, j.b.y, 0.0);
                want = (nose * 0.30 + out).norm();
                pull = 9.0;
                fast = 230.0;
            }
            if j.p.y > 7600.0 {
                want.y = min(want.y, -0.1);
            }
            pull *= agile;
            // From where to go, to the load and the bank that lead there.
            let across = want - nose * want.dot(nose);
            let off = atan2(across.len(), want.dot(nose));
            let most = min(pull, (speed / 105.0) * (speed / 105.0));
            let a = across.norm() * (min(off * 5.0, 1.0) * most * G) + UP * G;
            let l = a - nose * a.dot(nose);
            let need = clamp(l.len() / G, 0.0, most + 0.6);
            let l = l.norm();
            let bank = atan2(l.dot(j.b.x), l.dot(j.b.y));
            let quick = (2.6 + 1.2 * skill) * (0.5 + 0.5 * agile);
            j.roll = ease(j.roll, clamp(bank * 3.6, -quick, quick), 7.0, dt);
            j.load = ease(j.load, need * max(cos(bank), -0.12), 5.0, dt);
            let pitch = G / max(speed, 60.0) * (j.load - j.b.y.y);
            let yaw = -G / max(speed, 60.0) * j.b.x.y * -0.0;
            let r = M34::about(v3(0.0, 0.0, 1.0), -j.roll * dt).then(&M34::about(v3(1.0, 0.0, 0.0), pitch * dt)).then(&M34::about(UP, yaw * dt));
            j.b = M34 { x: j.b.dir(r.x), y: j.b.dir(r.y), z: j.b.dir(r.z), t: ZERO }.square();
            // Speed: thrust against the drag of air and of lift.
            let v = speed / 250.0;
            let drag = 2.6 * v * v * (1.0 + 1.4 * smooth(330.0, 360.0, speed)) + 0.085 * j.load * j.load / max(v * v, 0.2);
            let push = clamp(drag + (fast - speed) * 0.5, 0.0, 13.5);
            j.burn = ease(j.burn, smooth(7.0, 11.0, push), 3.0, dt);
            let speed = max(speed + (push - drag - G * nose.y) * dt, 90.0);
            let alpha = 0.018 + 0.021 * (j.load - 1.0) / max(v * v, 0.3);
            j.v = (-j.b.z - j.b.y * alpha).norm() * speed;
            j.p = j.p + j.v * dt;
            j.firing = max(j.firing - dt, 0.0);
            self.wisps(&mut j, dt);
            if j.p.y < max(height(land, j.p.x, j.p.z), 0.0) + 2.0 || town.hits(j.p, 3.0) {
                if town.hits(j.p, 3.0) {
                    let p = j.p;
                    self.strike(p, 2.2);
                }
                j.hp = 0.0;
                self.jets[k] = j;
                self.harm(k as i32, 1.0, NOBODY);
                continue;
            }
            self.jets[k] = j;
        }
    }
    pub fn flare(&mut self, p: V3, v: V3, b: &M34) {
        self.tell(event::FLARE, p, 1.0);
        for n in 0..6 {
            let s = if n % 2 == 0 { 1.0 } else { -1.0 };
            let (a, c) = (self.rnd(), self.rnd());
            self.bit(Bit { p: p + b.z * 5.0 - b.y * 0.6, v: v * 0.86 - b.y * (16.0 + 9.0 * a) + b.x * (s * (8.0 + 20.0 * c)), age: -0.09 * n as f32, life: 2.6 + a, s0: 2.6, s1: 1.4, kind: puff::GLOW, color: v3(70.0, 46.0, 24.0), alpha: 1.0, seed: 1.0, heat: 1.0, spin: 0.0, drag: 0.55, sink: 7.0 });
        }
    }

    // ------------------------------------------------------------ on the ground
    fn posts(&mut self, dt: f32, land: &Land, town: &Town) {
        // What was hit in the city burns for a while.
        for k in 0..self.scars.len() {
            let (p, size, age) = self.scars[k];
            if size <= 0.0 {
                continue;
            }
            self.scars[k].2 += dt;
            if age < 45.0 && self.rnd() < dt * 7.0 {
                let (a, b, c) = (self.rnd(), self.both(), self.any());
                let fire = a > 0.62 && age < 25.0;
                self.bit(Bit { p: p + c * (size * 0.35), v: v3(3.0 + b, 6.0 + 5.0 * a, 1.0), age: 0.0, life: if fire { 1.2 } else { 7.0 }, s0: size * 0.30, s1: if fire { size * 0.45 } else { size * 1.7 }, kind: if fire { puff::FIRE } else { puff::SMOKE }, color: v3(0.05, 0.047, 0.045), alpha: 0.75, seed: a, heat: 1.0, spin: b * 3.0, drag: 0.15, sink: -0.6 });
            }
        }
        for k in 0..SITES {
            let mut s = self.sites[k];
            s.gone = max(s.gone - dt, 0.0);
            if s.kind == props::TRAIN && s.full > 0.0 {
                // A car that burns is dragged along.
                let on = s.on;
                self.travel(&mut s, dt, land);
                s.on = on;
                let front = s.ends[1].x == 0.0;
                if front && s.on && self.rnd() < dt * 7.0 {
                    let (a, b) = (self.rnd(), self.both());
                    let m = self.car(&s);
                    self.bit(Bit { p: m.point(v3(0.0, 21.0, if a > 0.5 { -19.0 } else { -11.0 })), v: v3(2.0 + b, 13.0 + 5.0 * a, 1.0), age: 0.0, life: 9.0, s0: 4.0, s1: 30.0, kind: puff::SMOKE, color: v3(0.10, 0.095, 0.09), alpha: 0.75, seed: a, heat: 0.0, spin: b * 2.0, drag: 0.25, sink: -0.4 });
                }
            }
            if s.on && s.kind == props::BOMBER && s.hp < 0.7 * s.full && self.rnd() < dt * if s.hp < 0.4 * s.full { 34.0 } else { 16.0 } {
                // The more it has taken, the more of its engines burn.
                let (a, b, c) = (self.rnd(), self.both(), self.rnd());
                let x = [27.0f32, -40.0, 52.0, -18.0][(c * if s.hp < 0.4 * s.full { 3.99 } else { 1.0 }) as usize & 3];
                let m = M34::yaw(-s.yaw, s.p);
                let fire = a > 0.55;
                self.bit(Bit { p: m.point(v3(x, -2.0, 9.0 + 0.3 * abs(x))), v: s.v * 0.35, age: 0.0, life: if fire { 0.9 } else { 5.0 }, s0: 4.0, s1: if fire { 7.0 } else { 26.0 }, kind: if fire { puff::FIRE } else { puff::SMOKE }, color: v3(0.05, 0.045, 0.04), alpha: 0.8, seed: a, heat: 1.2, spin: b * 3.0, drag: 0.9, sink: -0.6 });
            }
            if s.down > 0.0 {
                s.down += dt;
                // What burned goes on smoking.
                if s.down < 60.0 && self.rnd() < dt * 9.0 {
                    let (a, b, c) = (self.rnd(), self.both(), self.any());
                    let big = if s.kind == props::SHIP { 1.8 } else if s.kind == props::BATTLE { 5.0 } else if s.kind > props::TURRET { 2.2 } else { 1.0 };
                    let fire = a > 0.6;
                    self.bit(Bit { p: s.p + v3(c.x * 8.0 * big, 4.0, c.z * 8.0 * big), v: v3(3.0 + b, 9.0 + 5.0 * a, 1.0), age: 0.0, life: if fire { 1.6 } else { 9.0 }, s0: 4.0 * big, s1: if fire { 6.0 * big } else { 24.0 * big }, kind: if fire { puff::FIRE } else { puff::SMOKE }, color: v3(0.045, 0.042, 0.04), alpha: 0.85, seed: a, heat: 1.0, spin: b * 3.0, drag: 0.15, sink: -0.6 });
                }
            }
            if s.on {
                self.travel(&mut s, dt, land);
                if !s.on {
                    self.sites[k] = s;
                    continue;
                }
                s.reload -= dt;
                let who = self.nearest(s.p);
                let him = self.crew[(who - PLAYER).max(0) as usize & 7];
                let d = him.p - s.p;
                let far = d.len();
                let heli = s.kind == props::HELI;
                let sky = s.kind == props::TURRET;
                let car = if s.kind == props::TRAIN { s.ends[1].x as u32 } else { 9 };
                let great = s.kind == props::GUN || car == 1;
                let armed = s.kind == props::LAUNCHER || s.kind == props::SHIP || heli || sky || car == 2;
                if great && who != NOBODY {
                    s.aim = s.aim + clamp(turn(s.aim, atan2(d.x, -d.z)), -0.5 * dt, 0.5 * dt);
                    if self.chief && s.reload < 0.0 && far > 700.0 && far < 7000.0 && town.clear(s.p + UP * 24.0, him.p) {
                        s.reload = 14.0 - 5.0 * self.hard + 6.0 * self.rnd();
                        let way = v3(gpu_sin(s.aim), 0.30, -gpu_cos(s.aim));
                        let from = if car == 1 { self.car(&s).point(v3(0.0, 22.0, -23.0)) } else { s.p + way * 42.0 + UP * 2.0 };
                        self.flak(from, who, if car == 1 { 2.6 } else { 3.4 });
                    }
                }
                // Guns against whoever comes close, in bursts.
                s.gun -= dt;
                let sky = sky || car == 1;
                if (sky || s.kind == props::BOMBER) && self.chief && far < 1500.0 && s.gun < 0.0 {
                    // Those that only pass by defend themselves less.
                    let shy = if s.kind == props::BOMBER && !s.goal { 2.2 } else { 1.0 };
                    s.gun = shy * if gpu_sin(self.time * 1.7 + k as f32 * 2.1) > -0.2 { 0.14 } else { 0.7 };
                    let from = s.p + if car == 1 { UP * 16.0 } else if sky { UP * 7.0 } else { -s.v.norm() * 66.0 };
                    let to = him.p - from;
                    let aim = (to + (him.v - s.v) * (to.len() / 1040.0)).norm();
                    if sky || aim.dot(s.v) < 0.0 {
                        self.fire(from + aim * 6.0, s.v, aim, 0.050 - 0.020 * self.hard, false, false);
                    }
                }
                if armed && who != NOBODY {
                    let shy = spec(him.kind).seen;
                    s.aim = s.aim + clamp(turn(s.aim, atan2(d.x, -d.z)), -1.2 * dt, 1.2 * dt);
                    // Whoever stays behind houses is not seen.
                    if (if heli || s.kind == props::TURRET { far < 3400.0 * shy && far > 600.0 } else { far < 5200.0 * shy && d.y > 120.0 }) && s.reload < 0.0 && self.chief && self.room(who) && town.clear(s.p + UP * 5.0, him.p) {
                        s.reload = ((27.0 - 14.0 * self.hard) + 7.0 * self.rnd()) * if heli { 2.2 } else if s.ends[0].x != 0.0 { 1.4 } else { 1.0 };
                        let dir = (d.norm() + UP * 0.35).norm();
                        let b = M34::facing(dir, UP);
                        let p = s.p + UP * if s.kind == props::SHIP || car == 2 { 16.0 } else if heli { -2.0 } else { 5.0 };
                        self.launch(100 + k as i32, p, &b, dir * 60.0, who, 1);
                    }
                }
            }
            self.sites[k] = s;
        }
    }

    /// Moves something that is not an aircraft of its own will.
    fn travel(&mut self, s: &mut Site, dt: f32, land: &Land) {
        if s.kind == props::TURRET {
            // It stands on the fortress, and falls with it.
            let m = self.sites[FORTRESS].frame();
            (s.p, s.v, s.yaw) = (m.point(s.ends[0]), self.sites[FORTRESS].v, self.sites[FORTRESS].yaw);
            s.on = self.sites[FORTRESS].on;
            return;
        }
        if s.kind == props::BATTLE && (self.prey - s.p).flat() < 2600.0 {
            // Near enough to lie still.
            s.v = s.v * exp_neg(dt * 0.4);
        }
        if s.kind == props::GUN {
            let ship = &self.sites[(s.ends[1].x as usize).min(SITES - 1)];
            (s.p, s.v, s.yaw) = (ship.frame().point(s.ends[0]), ship.v, ship.yaw);
            return;
        }
        if s.kind == props::TRAIN {
            let m = self.car(s);
            (s.p, s.yaw) = (m.t, atan2(-m.z.x, m.z.z));
            s.v = -m.z * self.train.1;
            return;
        }
        if s.kind == props::FORT {
            // Round and round: `ends` has the middle of its way, and how wide that is.
            let (r, v) = (s.ends[1].x, s.ends[1].y);
            s.aim += v / r * dt;
            let (n, c) = (gpu_sin(s.aim), gpu_cos(s.aim));
            s.p = s.ends[0] + v3(n * r, 0.0, -c * r);
            s.v = v3(c, 0.0, n) * v;
            s.yaw = atan2(s.v.x, -s.v.z);
            return;
        }
        if s.kind == props::BOMBER {
            // Straight from one place to the other. There it drops what it has brought, or is gone.
            s.p = s.p + s.v * dt;
            if (s.p - s.ends[0]).dot(s.v) > (s.ends[1] - s.ends[0]).dot(s.v) {
                s.on = false;
                if s.goal {
                    self.through += self.chief as u32;
                    let at = self.prey;
                    for _ in 0..5 {
                        let e = self.any();
                        let p = v3(at.x + 160.0 * e.x, 0.0, at.z + 160.0 * e.z);
                        self.boom(v3(p.x, max(height(land, p.x, p.z), 0.0) + 2.0, p.z), ZERO, 3.0, true);
                    }
                    self.tell(event::TOWER, at, 3.0);
                }
            }
            return;
        }
        if s.kind == props::CRUISE && self.prey.y > 0.0 {
            // Straight there, over the hills and most roofs, and down at the end.
            let r = self.prey - s.p;
            let far = (r.x * r.x + r.z * r.z).sqrt();
            let way = v3(r.x, 0.0, r.z) * (1.0 / max(far, 1.0));
            let ahead = |d: f32| max(height(land, s.p.x + way.x * d, s.p.z + way.z * d), 0.0);
            let y = if far > 1500.0 { max(max(ahead(0.0), ahead(500.0)), max(ahead(1100.0), ahead(1800.0))) + 150.0 } else { self.prey.y };
            let to = s.p + way * min(far, 700.0);
            let d = v3(to.x - s.p.x, y - s.p.y, to.z - s.p.z).norm();
            let speed = s.v.len();
            s.v = mix3(s.v.norm(), d, min(dt * 1.9, 1.0)).norm() * speed;
            s.p = s.p + s.v * dt;
            s.yaw = atan2(s.v.x, -s.v.z);
            if far < 26.0 {
                s.on = false;
                self.through += self.chief as u32;
                let p = s.p;
                self.boom(p, ZERO, 3.2, false);
                self.strike(p, 3.4);
                self.tell(event::TOWER, p, 3.0);
            }
            return;
        }
        if s.kind == props::CRUISE {
            // Low over the bay, up the river between the bridges' gates, and then to the tower.
            let to = if s.p.x < town::TOWER.x - 520.0 {
                let x = s.p.x + 380.0;
                v3(x, if x < -3600.0 { 38.0 } else { 62.0 }, town::stream(max(x, -4300.0)).0 + s.aim)
            } else {
                town::TOWER + UP * 150.0
            };
            let d = (to - s.p).norm();
            let speed = s.v.len();
            s.v = mix3(s.v.norm(), d, min(dt * 1.9, 1.0)).norm() * speed;
            s.p = s.p + s.v * dt;
            s.yaw = atan2(s.v.x, -s.v.z);
            let r = town::TOWER - s.p;
            if r.x * r.x + r.z * r.z < 26.0 * 26.0 {
                s.on = false;
                self.through += self.chief as u32;
                let p = s.p;
                self.boom(p, ZERO, 3.2, false);
                self.strike(p, 3.4);
                self.tell(event::TOWER, p, 3.0);
            }
            return;
        }
        let way = s.ends[1] - s.ends[0];
        let long = way.len();
        if long < 1.0 {
            s.p = s.p + s.v * dt;
            return;
        }
        // To and fro. It slows down to turn round.
        let d = way * (1.0 / long);
        let at = (s.p - s.ends[0]).dot(d);
        let top = if s.kind == props::HELI { 31.0 } else { 9.0 };
        let on = s.v.dot(d);
        let to = if at > long { -top } else if at < 0.0 { top } else if on >= 0.0 { top } else { -top };
        let next = toward(on, to, dt * top * 0.35);
        s.v = d * if abs(next) < 0.01 { 0.02 * to } else { next };
        s.p = s.p + s.v * dt;
        if s.kind != props::HELI {
            s.p.y = max(height(land, s.p.x, s.p.z), 0.0);
        }
        let want = atan2(s.v.x, -s.v.z);
        s.yaw += clamp(turn(s.yaw, want), -1.3 * dt, 1.3 * dt);
    }

    // ------------------------------------------------------------ everything
    pub fn step(&mut self, dt: f32, land: &Land, town: &Town) {
        self.time += dt;
        self.mates(dt);
        self.pilots(dt, land, town);
        self.missiles(dt, land, town);
        self.bullets(dt, land, town);
        self.posts(dt, land, town);
        self.bursts(dt);
        for f in self.flash.iter_mut() {
            f.2 = max(f.2 - dt * 3.2, 0.0);
        }
        for k in 0..CHUNKS {
            let mut c = self.chunks[k];
            if !c.on {
                continue;
            }
            c.was = M34 { t: c.p, ..c.b };
            c.age += dt;
            c.v = c.v + (c.v * (-0.00055 * c.v.len()) - UP * G) * dt;
            c.p = c.p + c.v * dt;
            let r = M34::about(c.axis, c.rate * dt);
            c.b = M34 { x: r.dir(c.b.x), y: r.dir(c.b.y), z: r.dir(c.b.z), t: ZERO };
            if c.fire > 0.2 {
                self.feed(c.trail, c.p, min(c.fire, 1.0));
                if self.rnd() < dt * 38.0 * c.fire {
                    let (a, b) = (self.rnd(), self.both());
                    self.bit(Bit { p: c.p, v: c.v * 0.6, age: 0.0, life: 0.5 + 0.4 * a, s0: 0.9 * c.fire, s1: 2.6 * c.fire, kind: puff::FIRE, color: v3(0.08, 0.07, 0.065), alpha: 0.9, seed: a, heat: 1.2, spin: b * 3.0, drag: 1.4, sink: -2.0 });
                }
                c.fire -= dt * 0.11;
            }
            let floor = under(land, c.p);
            // The giants fall all the way.
            let giant = c.mesh == props::BOMBER_M as u32 || c.mesh == props::FORT_M as u32;
            if c.p.y < floor || c.age > if giant { 60.0 } else { 16.0 } {
                c.on = false;
                if c.trail >= 0 {
                    self.trails[c.trail as usize].fed = false;
                }
                if c.p.y < floor && c.mid.len() < 0.1 {
                    self.boom(v3(c.p.x, floor + 1.0, c.p.z), ZERO, if giant { 7.0 } else { 1.6 }, true);
                }
            }
            self.chunks[k] = c;
        }
        let now = self.time;
        for t in self.trails.iter_mut() {
            if t.on && !t.fed && (t.n == 0 || now - t.knots[((t.head + KNOTS as u32 - 1) % KNOTS as u32) as usize].1 > t.life) {
                t.on = false;
            }
        }
        let wind = self.wind;
        for b in self.bits.iter_mut() {
            if b.life <= 0.0 {
                continue;
            }
            b.age += dt;
            if b.age < 0.0 {
                b.p = b.p + b.v * dt;
                continue;
            }
            if b.age > b.life {
                b.life = 0.0;
                continue;
            }
            let k = exp_neg(b.drag * dt);
            b.v = (b.v - wind) * k + wind;
            b.v.y -= b.sink * dt;
            b.p = b.p + b.v * dt;
        }
    }
}

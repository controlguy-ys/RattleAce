//! The player's side of it: his aircraft and weapons, the cameras, and how a mission goes.

use crate::World;
use crate::fly::*;
use crate::gpu::*;
use crate::hangar::plan;
use crate::land::height;
use crate::math::*;
use crate::land;
use crate::net;
use crate::places::*;
use crate::props;
use crate::land::{inside, under};
use crate::spots;
use crate::town;
use crate::war::*;

/// What the page writes: see `I` in web/v8/input.js for the order.
pub mod key {
    pub const PULL: usize = 0;
    pub const BANK: usize = 1;
    pub const PEDAL: usize = 2;
    pub const POWER: usize = 3;
    pub const FIRE: usize = 4;
    pub const GUN: usize = 5;
    pub const FLARE: usize = 6;
    pub const BRAKE: usize = 7;
    pub const LOOK_X: usize = 8;
    pub const LOOK_Y: usize = 9;
    pub const LOOSE: usize = 10;
    pub const WATCH: usize = 11;
    pub const HELP: usize = 12;
    pub const SHOTCAM: usize = 13;
    pub const LOOKING: usize = 14;
    pub const FAR: usize = 15;
    pub const ZOOM: usize = 16;
    pub const EASY: usize = 17;
    pub const LEVEL: usize = 18;
    pub const BLUR: usize = 19;
}
pub mod view {
    pub const CHASE: u32 = 0;
    pub const PIT: u32 = 1;
    pub const NOSE: u32 = 2;
    pub const PASS: u32 = 3;
    pub const SHOT: u32 = 4;
    pub const AFTER: u32 = 5;
    pub const TITLE: u32 = 6;
    pub const LOST: u32 = 7;
    pub const AWAY: u32 = 8;
    pub const WING: u32 = 9;
    pub const FIN: u32 = 10;
    pub const FRONT: u32 = 11;
    pub const FOE: u32 = 12;
    pub const ORBIT: u32 = 13;
    /// Those that one button goes through, and those behind a longer press of it.
    pub const MAIN: [u32; 3] = [CHASE, PIT, NOSE];
    pub const MORE: [u32; 7] = [AWAY, FIN, WING, FRONT, FOE, PASS, ORBIT];
    /// Whether the player chose it, so not that of a missile or of the end.
    pub fn own(v: u32) -> bool {
        v < 4 || v >= 8
    }
}
pub const REPORT: usize = 1024;
pub const MOST_GATES: usize = 26;
/// Hostile places on the map: where they are, in kilometres.
const HOSTILE: [(f32, f32); 3] = [(-3.4, -8.2), (-8.6, -12.2), (-12.0, -14.8)];

#[repr(C)]
pub struct Game {
    pub input: [f32; 64],
    pub report: [f32; REPORT],
    pub me: Craft,
    pub war: War,
    pub was_b: M34,
    pub was_p: V3,
    pub mission: u32,
    pub hard: u32,
    pub phase: u32,
    pub clock: f32,
    pub total: f32,
    pub limit: f32,
    pub says: [u32; 16],
    pub nsays: u32,
    pub hp: f32,
    pub alive: bool,
    pub ended: u32,
    pub missiles: i32,
    pub specials: i32,
    pub ammo: i32,
    pub flares: i32,
    pub weapon: u32,
    pub rail: [f32; 2],
    pub rail2: [f32; 4],
    pub held: f32,
    pub gun_t: f32,
    pub flare_t: f32,
    pub barrel: f32,
    pub target: i32,
    pub lock: f32,
    pub locked: bool,
    pub multi: [i32; 4],
    pub warn: f32,
    pub trails: [i32; 2],
    pub contrails: [i32; 2],
    // Cameras.
    pub view: u32,
    pub base_view: u32,
    pub cam: M34,
    pub off: V3,
    pub anchor: V3,
    pub fov: f32,
    pub follow: i32,
    pub after: f32,
    pub after_at: V3,
    pub after_result: u32,
    pub pass_at: V3,
    pub pass_t: f32,
    pub pace: f32,
    pub head: V3,
    pub look: (f32, f32),
    pub gray: f32,
    pub shake: f32,
    pub reset: bool,
    pub floor: f32,
    pub waves: u32,
    pub paused: bool,
    pub flow: bool,
    pub night: f32,
    pub title: f32,
    pub taken: f32,
    pub pose: crate::scene::Pose,
    pub drawn_b: M34,
    pub drawn_p: V3,
    pub hands: (f32, f32, f32, f32),
    /// Seconds for which the computer still pulls away from the ground.
    pub saving: f32,
    /// Whether a house stands between the player and the target.
    pub hidden: bool,
    /// Which way it pulls then: up, or around a house.
    pub dodge: V3,
    pub force: f32,
    /// Then the engines wait, whatever the lever says.
    pub slowed: bool,
    /// The course: its gates, how many, which one is next, the time since the first, and what missed ones cost.
    pub gates: [V3; MOST_GATES],
    pub ngates: u32,
    pub gate: u32,
    pub race: f32,
    pub fine: f32,
    /// Places seen on this flight, and hostile ones that have woken up.
    pub found: u32,
    pub awake: u32,
    /// Seconds until the tunnel falls in.
    pub fuse: f32,
    pub boom_t: f32,
    pub steam_t: f32,
    pub liners: [i32; 3],
    pub indoors: f32,
    /// Rain: 0 none, 1 rain, 2 a storm; the cloud cover without it; and when and where it flashes next.
    pub sky: u32,
    pub cover: f32,
    pub bolt_t: f32,
    pub bolt_age: f32,
    pub bolt_at: V3,
    pub spray_t: f32,
    /// How much it pushes the pilot into his seat, for the camera.
    pub kick: f32,
    /// Whether the mission can go on from half way.
    pub halfway: bool,
    /// Time that has gone by since the last step, what is held now, and what was pressed since then.
    pub rest: f32,
    pub hand: [f32; 64],
    pub tap: [f32; 3],
    /// Where things really are while they are drawn a little ahead of it.
    pub shown: Shown,
    /// With others: how many times one can still come back, since when one is down, and where the mission began.
    pub spare: i32,
    pub away: f32,
    pub begin: (V3, f32),
    pub landed: bool,
    /// How far a step of a lesson is, and how far it goes; what there is besides the mission: 1 it is there, 2 done,
    /// 3 gone; the enemy with a name: 1 he is there, 2 shot down; and the time until he comes.
    pub done: f32,
    pub asked: f32,
    pub side: u32,
    pub named: u32,
    pub side_t: f32,
}
/// Among the sites, what there is besides the mission; and the enemy with a name among the aircraft.
pub const EXTRA: usize = 38;
const NAMED: usize = JETS - 6;
/// The game goes on in steps of this length, however quickly pictures follow each other.
pub const TICK: f32 = 16667.0 * 1e-6;
#[repr(C)]
pub struct Shown {
    pub on: bool,
    pub me: (V3, M34),
    pub jets: [(V3, M34); JETS],
    pub shots: [V3; SHOTS],
    pub chunks: [(V3, M34); CHUNKS],
    pub sites: [V3; SITES],
}
/// Puts everything where it will be by the time that this picture is of. The next step starts from where it was.
fn ahead(w: &mut World) {
    let g = &mut w.game;
    let t = g.rest;
    if t <= 0.0 || g.shown.on {
        return;
    }
    g.shown.on = true;
    g.shown.me = (g.me.p, g.me.b);
    if g.alive {
        let l = g.me.w.len();
        g.me.p = g.me.p + g.me.v * t;
        if l > 1e-6 {
            g.me.b = M34 { t: ZERO, ..g.me.b.then(&M34::about(g.me.w * (1.0 / l), l * t)) };
        }
    }
    let s = &mut g.shown;
    for (j, q) in g.war.jets.iter_mut().zip(s.jets.iter_mut()) {
        *q = (j.p, j.b);
        // Those that somebody else thinks for are where they belong already.
        if j.on && g.war.chief {
            j.p = j.p + j.v * t;
            let pitch = G / max(j.v.len(), 60.0) * (j.load - j.b.y.y);
            j.b = M34 { t: ZERO, ..j.b.then(&M34::about(v3(0.0, 0.0, 1.0), -j.roll * t)).then(&M34::about(v3(1.0, 0.0, 0.0), pitch * t)) };
        }
    }
    for (j, q) in g.war.shots.iter_mut().zip(s.shots.iter_mut()) {
        *q = j.p;
        j.p = j.p + j.v * t;
    }
    for (j, q) in g.war.chunks.iter_mut().zip(s.chunks.iter_mut()) {
        *q = (j.p, j.b);
        if j.on {
            j.p = j.p + j.v * t;
            let r = M34::about(j.axis, j.rate * t);
            j.b = M34 { x: r.dir(j.b.x), y: r.dir(j.b.y), z: r.dir(j.b.z), t: ZERO };
        }
    }
    for (j, q) in g.war.sites.iter_mut().zip(s.sites.iter_mut()) {
        *q = j.p;
        if j.on {
            j.p = j.p + j.v * t;
        }
    }
}
fn behind(w: &mut World) {
    let g = &mut w.game;
    let s = &mut g.shown;
    if !s.on {
        return;
    }
    s.on = false;
    (g.me.p, g.me.b) = s.me;
    for (j, q) in g.war.jets.iter_mut().zip(s.jets.iter()) {
        (j.p, j.b) = *q;
    }
    for (j, q) in g.war.shots.iter_mut().zip(s.shots.iter()) {
        j.p = *q;
    }
    for (j, q) in g.war.chunks.iter_mut().zip(s.chunks.iter()) {
        (j.p, j.b) = *q;
    }
    for (j, q) in g.war.sites.iter_mut().zip(s.sites.iter()) {
        j.p = *q;
    }
}

fn km(x: f32, z: f32, y: f32) -> V3 {
    v3(x * 1000.0, y, z * 1000.0)
}
/// A place in the frame of an airfield: `a` metres along its runway and `b` across.
fn on(q: &Place, a: f32, b: f32) -> V3 {
    let (s, c) = (sin(q.turn), cos(q.turn));
    v3(q.x * 1000.0 + a * s + b * c, q.high, q.z * 1000.0 - a * c + b * s)
}

/// The nearest ground that is dry and not too steep, for what has to stand somewhere. On some islands the sea has taken
/// the place that was meant.
fn ashore(w: &World, p: V3) -> V3 {
    let fit = |q: V3| {
        let h = height(&w.land, q.x, q.z);
        let far = |x: f32, z: f32| abs(height(&w.land, q.x + x, q.z + z) - h);
        h > 5.0 && max(max(far(40.0, 0.0), far(-40.0, 0.0)), max(far(0.0, 40.0), far(0.0, -40.0))) < 34.0
    };
    for k in 0..400 {
        // Round and round, wider each time.
        let (a, r) = (2.4 * k as f32, 95.0 * (k as f32).sqrt());
        let q = v3(p.x + sin(a) * r, p.y, p.z + cos(a) * r);
        if fit(q) {
            return q;
        }
    }
    p
}
/// The nearest place where the sea is deep enough for something so long, all around.
fn afloat(w: &World, p: V3, long: f32) -> V3 {
    for k in 0..600 {
        let (a, r) = (2.4 * k as f32, 120.0 * (k as f32).sqrt());
        let q = v3(p.x + sin(a) * r, 0.0, p.z + cos(a) * r);
        if (0..9).all(|i| {
            let (b, l) = (TAU * i as f32 / 8.0, if i == 8 { 0.0 } else { long });
            height(&w.land, q.x + sin(b) * l, q.z + cos(b) * l) < -9.0
        }) {
            return q;
        }
    }
    p
}
fn site(w: &mut World, k: usize, p: V3, yaw: f32, kind: u32, hp: f32, v: V3, goal: bool) {
    // Whoever comes with friends finds it harder to break.
    let hp = if kind == props::CRUISE { hp } else { hp * (1.0 + 0.25 * (w.net.many() - 1) as f32) };
    let p = if kind == props::LAUNCHER && w.land.chart.seed != 0 { ashore(w, p) } else { p };
    let y = if kind == props::SHIP { 0.0 } else { height(&w.land, p.x, p.z) };
    w.game.war.sites[k] = Site { on: true, p: v3(p.x, y, p.z), yaw, kind, hp, full: hp, v, reload: 5.0 + k as f32 * 2.3, goal, down: 0.0, aim: yaw, ends: [ZERO; 2], gun: 0.0, fresh: true, gone: 0.0, drawn_p: v3(p.x, y, p.z), drawn_yaw: yaw };
}
/// Something that goes to and fro between two places in the city, at `y` metres over the streets.
fn patrol(w: &mut World, k: usize, kind: u32, a: (f32, f32), b: (f32, f32), y: f32, hp: f32) {
    let (a, b) = (v3(a.0, town::LEVEL + y, a.1), v3(b.0, town::LEVEL + y, b.1));
    let d = (b - a).norm();
    site(w, k, mix3(a, b, 0.3 + 0.13 * (k % 4) as f32), atan2(d.x, -d.z), kind, hp, d * 8.0, true);
    let s = &mut w.game.war.sites[k];
    s.ends = [a, b];
    s.p.y = a.y;
    s.reload = 7.0 + 2.6 * k as f32;
}
fn cruise(w: &mut World, k: usize, n: i32) {
    let side = [-22.0f32, 20.0, 0.0][(n % 3) as usize];
    site(w, k, v3(-11800.0 - 60.0 * n as f32, 0.0, 12100.0 + 900.0 * side.signum()), 0.5 * PI, props::CRUISE, 24.0, v3(192.0 + 10.0 * w.game.war.hard, 0.0, 0.0), true);
    let s = &mut w.game.war.sites[k];
    (s.aim, s.p.y) = (side, 70.0);
}

/// Whether a mission teaches something, and whether wingmen come along.
pub fn teaches(mission: u32) -> bool {
    mission == 11 || mission == 12
}
fn team(mission: u32) -> bool {
    mission >= 1 && mission <= 4 || mission == 10 || mission >= 13 && mission <= 16 || sortie(mission)
}
/// Bombers in a wedge on their way to what they are after.
fn raid(w: &mut World, first: usize, n: usize, a: V3, b: V3) {
    let d = v3(b.x - a.x, 0.0, b.z - a.z).norm();
    let side = v3(-d.z, 0.0, d.x);
    let hp = [200.0f32, 300.0, 400.0][w.game.hard.min(2) as usize];
    for k in 0..n {
        let row = ((k + 1) / 2) as f32;
        let off = side * (if k & 1 == 1 { 260.0 } else { -260.0 } * row) - d * (230.0 * row) + UP * (30.0 * row);
        bomber(w, first + k, a + off, b + off, 165.0, hp, true);
    }
}
fn bomber(w: &mut World, k: usize, a: V3, b: V3, speed: f32, hp: f32, goal: bool) {
    let d = (b - a).norm();
    site(w, k, a, atan2(d.x, -d.z), props::BOMBER, hp, d * speed, goal);
    let s = &mut w.game.war.sites[k];
    (s.p, s.ends, s.reload) = (a, [a, b], 1e9);
}
/// A cruise missile from one of the ships.
fn salvo(w: &mut World, k: usize, from: V3) {
    let at = w.game.war.prey;
    let d = v3(at.x - from.x, 0.0, at.z - from.z).norm();
    let v = d * (176.0 + 14.0 * w.game.war.hard) + UP * 40.0;
    site(w, k, from, atan2(d.x, -d.z), props::CRUISE, 24.0, v, true);
    w.game.war.sites[k].p = from + UP * 26.0;
    let b = M34::facing(d + UP, UP);
    w.game.war.boom(from + UP * 20.0, d * 40.0, 0.8, false);
    let _ = b;
}
/// The flying fortress and its turrets.
fn fortress(w: &mut World) {
    let hp = [400.0f32, 600.0, 800.0][w.game.hard.min(2) as usize];
    site(w, FORTRESS, km(-2.0, -5.0, 0.0), 0.0, props::FORT, hp, ZERO, false);
    let s = &mut w.game.war.sites[FORTRESS];
    (s.ends, s.aim, s.reload) = ([km(-2.0, 3.0, 4500.0), v3(8000.0, 112.0, 0.0)], 2.2, 1e9);
    for (k, q) in props::POSTS.iter().enumerate() {
        site(w, FORTRESS + 1 + k, ZERO, 0.0, props::TURRET, 100.0, ZERO, true);
        let s = &mut w.game.war.sites[FORTRESS + 1 + k];
        (s.ends, s.reload) = ([*q * props::HUGE, ZERO], 9.0 + 4.0 * k as f32);
    }
}
/// The battleship, that steams towards a place, and its four great guns.
fn battleship(w: &mut World, p: V3, to: V3) {
    let hp = [400.0f32, 500.0, 700.0][w.game.hard.min(2) as usize];
    let d = v3(to.x - p.x, 0.0, to.z - p.z).norm();
    let yaw = atan2(d.x, -d.z);
    site(w, SHIP, p, yaw, props::BATTLE, hp, d * 13.0, false);
    w.game.war.sites[SHIP].p = v3(p.x, 0.0, p.z);
    for (k, q) in props::GUNS.iter().enumerate() {
        site(w, SHIP + 1 + k, p, yaw, props::GUN, [100.0f32, 150.0, 200.0][w.game.hard.min(2) as usize], ZERO, true);
        let s = &mut w.game.war.sites[SHIP + 1 + k];
        (s.ends, s.reload, s.aim) = ([*q, v3(SHIP as f32, 0.0, 0.0)], 4.0 + 2.2 * k as f32, if q.z < 0.0 { yaw } else { yaw + PI });
    }
}
/// Among the sites, the battleship. Its guns follow it.
const SHIP: usize = 12;
/// The armoured train on its way: two engines, guns, missiles and freight between them.
fn train(w: &mut World) {
    let long = crate::rail::lay(w);
    w.game.war.train = (max(long - [15_500.0f32, 14_000.0, 12_500.0][w.game.hard.min(2) as usize], 700.0), 30.0);
    let mut back = 0.0;
    for (k, kind) in [0usize, 1, 2, 3, 1, 2, 3, 3, 1, 0].iter().enumerate() {
        let half = props::LONG[*kind] * 0.5;
        back += half;
        let hp = [260.0f32, 180.0, 140.0, 90.0][*kind] * [0.75f32, 1.0, 1.35][w.game.hard.min(2) as usize];
        site(w, TRAIN + k, ZERO, 0.0, props::TRAIN, hp, ZERO, *kind != 3);
        let s = &mut w.game.war.sites[TRAIN + k];
        (s.ends, s.reload) = ([v3(back, 0.0, 0.0), v3(*kind as f32, 0.0, 0.0)], 8.0 + 2.7 * k as f32);
        // The last engine looks back.
        back += half + 1.5;
        let m = w.game.war.car(&w.game.war.sites[TRAIN + k]);
        let s = &mut w.game.war.sites[TRAIN + k];
        (s.p, s.yaw, s.drawn_p) = (m.t, atan2(-m.z.x, m.z.z), m.t);
    }
}
/// Among the sites, the first car of the train.
const TRAIN: usize = 20;
/// How far the train still has to go.
pub fn left(w: &War) -> f32 {
    max((w.nrail as f32 - 1.0) * STEP - 60.0 - w.train.0, 0.0)
}
/// Whether a mission is one that the page has laid out for a real place.
pub fn sortie(mission: u32) -> bool {
    mission >= 21 && mission <= 25
}
/// The next cruise missile on its way to what they are after.
fn incoming(w: &mut World, k: usize, n: u32) {
    let at = w.game.war.prey;
    let a = w.plan[17] + [0.0f32, 0.5, -0.45, 0.25, -0.2, 0.7, -0.7][(n % 7) as usize];
    let lim = |x: f32| clamp(x, -23_500.0, 23_500.0);
    let p = v3(lim(at.x + sin(a) * 12_500.0), 0.0, lim(at.z - cos(a) * 12_500.0));
    let d = v3(at.x - p.x, 0.0, at.z - p.z).norm();
    site(w, k, p, atan2(d.x, -d.z), props::CRUISE, 24.0, d * (178.0 + 14.0 * w.game.war.hard), true);
    w.game.war.sites[k].p.y = max(height(&w.land, p.x, p.z), 0.0) + 180.0;
}
/// Puts everything of such a mission in its place.
fn posts(w: &mut World) {
    let plan = w.plan;
    w.game.war.prey = if plan[0] == 23.0 { v3(plan[5], max(plan[6], 30.0), plan[7]) } else { ZERO };
    for k in 0..(plan[1] as usize).min(16) {
        let q = &plan[24 + k * 6..30 + k * 6];
        let kind = q[0] as u32;
        let (p, yaw, goal) = (v3(q[1], 0.0, q[2]), q[3], q[5] > 0.5);
        let way = v3(sin(yaw), 0.0, -cos(yaw));
        site(w, k, p, yaw, kind, [60.0f32, 100.0, 100.0, 100.0, 200.0, 100.0, 40.0][kind.min(6) as usize], if kind == props::SHIP { way * 5.0 } else if kind == props::HELI { way * 8.0 } else { ZERO }, goal);
        if kind == props::HELI {
            // To and fro, higher than what stands on the way.
            let mut y: f32 = 0.0;
            for i in 0..=20 {
                let e = p + way * (90.0 * i as f32 - 900.0);
                y = max(y, max(height(&w.land, e.x, e.z), w.town.below(v3(e.x, 3000.0, e.z))));
            }
            let s = &mut w.game.war.sites[k];
            s.ends = [p - way * 900.0 + UP * (y + 90.0), p + way * 900.0 + UP * (y + 90.0)];
            s.p.y = y + 90.0;
            s.reload = 9.0 + 3.0 * k as f32;
        }
    }
}
/// Enemy fighters around what the mission is about, that come towards the player.
fn fighters(w: &mut World, first: usize, n: usize, lead: f32) {
    let (p, at) = (heart(&w.game), v3(w.plan[5], 0.0, w.plan[7]));
    let mut d = v3(at.x - p.x, 0.0, at.z - p.z);
    if d.len() < 1500.0 {
        d = v3(sin(w.plan[17]), 0.0, -cos(w.plan[17]));
    }
    let d = d.norm();
    let side = v3(-d.z, 0.0, d.x);
    // Not nearer than seven kilometres.
    let far = max((at - v3(p.x, 0.0, p.z)).len() + 1500.0, 7200.0);
    for k in 0..n {
        let q = p + d * far + side * (420.0 * (k as f32 - 0.5 * (n as f32 - 1.0)));
        let y = max(height(&w.land, q.x, q.z), 0.0) + 1500.0 + 160.0 * k as f32;
        w.game.war.spawn(first + k, v3(q.x, y, q.z), atan2(-d.x, d.z), 1, if k == 0 { lead } else { 0.1 }, p, true);
    }
}

/// The middle of the players that are in the air. Alone it is where the player is.
fn heart(g: &Game) -> V3 {
    let (mut sum, mut n) = (ZERO, 0.0);
    for q in g.war.crew.iter().filter(|q| q.on) {
        sum = sum + q.p;
        n += 1.0;
    }
    if !g.war.shared || n == 0.0 { g.me.p } else { sum * (1.0 / n) }
}
/// With more players more of the enemy come: behind a wave that has just begun there are further rows of it.
fn reinforce(w: &mut World) {
    let many = w.net.many();
    if many < 2 {
        return;
    }
    let g = &mut w.game;
    let mut wave = [0usize; JETS];
    let mut m = 0;
    for (k, j) in g.war.jets.iter().enumerate() {
        if j.on && j.fresh && j.side == 1 {
            wave[m] = k;
            m += 1;
        }
    }
    let want = (m as f32 * (1.0 + FOES * (many - 1) as f32) + 0.5) as usize;
    for i in m..want {
        // The last places belong to wingmen and drones.
        let Some(k) = (0..JETS - 4).find(|k| !g.war.jets[*k].on) else { return };
        let (j, row) = (g.war.jets[wave[i % m]], (i / m) as f32);
        let d = j.v.norm();
        let p = j.p - d * (520.0 * row) + v3(-d.z, 0.0, d.x) * (150.0 * row) + UP * (130.0 * row);
        // The larger the crew, the more of them are led by somebody who knows how.
        let lead = i % 8 < many as usize / 2;
        g.war.spawn(k, p, atan2(d.x, -d.z), 1, if lead { max(j.ace * 0.8, 0.55) } else { 0.1 }, j.home, j.goal);
        // They do not wait longer with their first shot because there are many of them.
        (g.war.jets[k].low, g.war.jets[k].reload) = (j.low, 5.0 + 1.5 * (i % 6) as f32);
    }
    // None of them inside a mountain, before the others hear where they are. One in four for each friend takes two hits.
    let mut n = 0;
    for j in g.war.jets.iter_mut() {
        if j.on && j.fresh && j.side == 1 {
            if n % 8 < 2 * many as usize - 2 && j.full < 160.0 {
                (j.hp, j.full) = (160.0, 160.0);
            }
            n += 3;
            j.p.y = max(j.p.y, height(&w.land, j.p.x, j.p.z) + 300.0);
        }
    }
}
/// How many more of the enemy there are for each player after the first.
const FOES: f32 = 0.6;

pub fn start(w: &mut World, mission: u32, hard: u32) {
    let keep = w.game.input;
    let base = w.game.base_view;
    let kinds = w.kinds;
    unsafe { std::ptr::write_bytes(&mut w.game as *mut Game as *mut u8, 0, std::mem::size_of::<Game>()) };
    let g = &mut w.game;
    g.input = keep;
    g.base_view = base;
    g.view = base;
    (g.mission, g.hard) = (mission, hard);
    g.war.seed = 0x1234567 + mission * 977;
    g.war.hard = hard as f32 * 0.5;
    g.war.wind = v3(6.0, 0.0, 3.0);
    (g.war.types, g.me.kind) = ([kinds[0], kinds[1], kinds[2], crate::scene::NONE, crate::scene::NONE], kinds[0]);
    w.net.begin(&mut g.war, mission != 9);
    if !g.war.shared {
        (g.war.types[3], g.war.types[4]) = (kinds[3], kinds[4]);
    }
    g.war.crew[g.war.own].kind = kinds[0];
    g.spare = [3, 2, 1][hard.min(2) as usize];
    let sp = g.me.spec();
    (g.hp, g.alive, g.pace) = (100.0, true, 1.0);
    (g.missiles, g.specials, g.ammo, g.flares) = (([70, 58, 44][hard.min(2) as usize] as f32 * sp.short) as i32, sp.long, 1800, [40, 28, 24][hard.min(2) as usize]);
    (g.target, g.follow) = (NOBODY, -1);
    g.war.mark = NOBODY;
    g.multi = [NOBODY; 4];
    g.trails = [-1, -1];
    g.contrails = [-1, -1];
    g.liners = [-1; 3];
    g.reset = true;
    g.cam = IDENT;
    let l = &mut w.live;
    l.wind = g.war.wind;
    l.haze = 1.0;
    l.night = 0.0;
    l.sea_w = v3(0.7, 0.60, 0.0);
    let mut sky = |e: f32, a: f32, cover: f32| {
        l.sun = v3(cos(e * DEG) * sin(a * DEG), sin(e * DEG), -cos(e * DEG) * cos(a * DEG));
        l.cover = cover;
    };
    match mission {
        0 => {
            sky(36.0, 128.0, 0.0);
            let q = &PLACES[HOME];
            let p = on(q, -1480.0, 0.0);
            g.me.place(p + UP * 2.33, q.turn, 0.5);
            (g.me.gear, g.me.gear_down, g.me.throttle, g.me.core) = (1.0, true, 0.0, 0.1);
        }
        1 => {
            sky(21.0, 96.0, -0.01);
            g.me.place(km(-10.5, 21.0, 3700.0), 0.42, 245.0);
        }
        2 => {
            sky(47.0, 215.0, -0.07);
            g.me.place(km(-21.5, 13.5, 1500.0), 1.45, 255.0);
        }
        3 => {
            sky(5.5, 288.0, 0.05);
            l.night = 0.55;
            g.me.place(km(12.0, 20.5, 3900.0), -0.55, 250.0);
        }
        4 => {
            sky(1.2, 262.0, -0.03);
            l.night = 1.0;
            g.me.place(km(-9.2, 14.6, 950.0), 1.27, 245.0);
        }
        6 => {
            // Over the lake, down the gorge, and out to the sea.
            sky(24.0, 62.0, -0.04);
            g.me.place(km(1.0, -15.1, 930.0), 2.80, 220.0);
        }
        7 => {
            sky(-2.5, 262.0, -0.03);
            l.night = 1.0;
            g.me.place(km(2.05, 18.6, 420.0), 0.0, 230.0);
        }
        8 => {
            sky(13.0, 250.0, 0.0);
            l.night = 0.25;
            g.me.place(km(-13.2, -15.9, 520.0), 2.35, 230.0);
        }
        10 => {
            sky(17.0, 236.0, 0.03);
            l.night = 0.2;
            g.me.place(km(-15.6, -15.4, 1250.0), 2.05, 240.0);
        }
        11 => {
            // Lessons, over the open sea.
            sky(40.0, 140.0, -0.06);
            g.me.place(km(-18.5, 18.6, 1300.0), 0.5 * PI, 235.0);
        }
        12 => {
            sky(33.0, 118.0, -0.10);
            let q = &PLACES[HOME];
            g.me.place(on(q, -1900.0 - 9_200.0, 0.0) + UP * 560.0, q.turn, 165.0);
        }
        13 => {
            sky(34.0, 205.0, -0.03);
            g.me.place(km(8.6, 15.5, 3700.0), -0.12, 250.0);
        }
        14 => {
            sky(4.5, 292.0, 0.04);
            l.night = 0.6;
            g.me.place(km(-3.0, 21.5, 4900.0), 0.05, 255.0);
        }
        15 => {
            sky(16.0, 230.0, 0.0);
            l.night = 0.35;
            g.me.place(km(14.5, 20.5, 950.0), -1.45, 240.0);
        }
        16 => {
            sky(26.0, 118.0, -0.07);
        }
        5 => {
            // The city at night, with nobody to fight.
            sky(-2.5, 262.0, -0.03);
            l.night = 1.0;
            g.me.place(km(-6.2, 12.9, 420.0), 1.62, 235.0);
        }
        21..=25 => {
            let q = &w.plan;
            sky(q[13], q[14], q[15]);
            l.night = q[16];
        }
        _ => {
            // The title: over the city when its lights go on.
            sky(1.2, 262.0, -0.02);
            l.night = 1.0;
            g.me.place(km(-0.9, 13.9, 1330.0), 1.05, 205.0);
            g.view = view::TITLE;
        }
    }
    // Whoever comes to see a city begins in front of what it is known for.
    let come = w.land.chart.real != 0 && (mission == 0 || mission == 5) && w.plan[0] == 99.0;
    if come {
        let q = &w.plan;
        sky(q[13], q[14], q[15]);
        l.night = q[16];
    }
    if w.land.chart.real != 0 {
        // Over a real town everything happens around its middle.
        let p = match mission {
            1 => km(-4.5, 11.0, 3700.0),
            3 => km(5.0, 11.5, 3900.0),
            0 => km(-1.5, 8.5, 900.0),
            5 => km(-2.6, 5.4, 700.0),
            _ => km(-2.6, 3.4, 1400.0),
        };
        let turn = [0.17f32, 0.42, 0.0, -0.55][if mission == 1 || mission == 3 { mission as usize } else { 0 }] + if mission == 9 { 0.55 } else { 0.0 };
        g.me.place(p, turn, if mission == 0 { 210.0 } else { 235.0 });
        (g.me.gear, g.me.gear_down) = (0.0, false);
        (g.me.throttle, g.me.core) = (0.6, 0.75);
        g.phase = (mission == 0) as u32;
        if sortie(mission) {
            let q = &w.plan;
            g.me.place(v3(q[8], q[9], q[10]), q[11], 235.0);
            (g.me.throttle, g.me.core) = (0.6, 0.75);
        }
        if come {
            let q = &w.plan;
            g.me.place(v3(q[8], q[9], q[10]), q[11], 195.0);
            (g.me.throttle, g.me.core) = (0.55, 0.7);
            g.phase = 1;
            // Not into a house, nor into what stands just ahead.
            let (p, v) = (g.me.p, g.me.v);
            for k in 0..8 {
                let t = 0.5 * k as f32;
                let e = v3(p.x + v.x * t, 5000.0, p.z + v.z * t);
                g.me.p.y = max(g.me.p.y, max(max(height(&w.land, e.x, e.z), w.town.below(e)), 0.0) + 55.0);
            }
        }
    }
    let q = w.land.chart.places[HOME];
    let runway = w.land.chart.real != 0 && !come && (mission == 0 || sortie(mission) && mission != 23) && q.long > 0.0;
    if runway {
        // Where there is an airport, one takes off from it.
        let p = on(&q, 70.0 - q.long * 1000.0, 0.0);
        g.me.place(v3(p.x, height(&w.land, p.x, p.z) + 2.33, p.z), q.turn, 0.5);
        (g.me.gear, g.me.gear_down, g.me.throttle, g.me.core) = (1.0, true, 0.0, 0.1);
        g.phase = 0;
    }
    if !runway && !come && (mission != 0 || w.land.chart.real != 0) {
        let (p, v) = (g.me.p, g.me.v);
        let over = |t: f32| height(&w.land, p.x + v.x * t, p.z + v.z * t);
        g.me.p.y = max(p.y, max(over(0.0), max(over(4.0), over(9.0))) + if w.land.chart.real == 0 { 230.0 } else if mission == 9 { 1380.0 } else { 480.0 });
    }
    g.me.core = max(g.me.core, 0.7 * (mission != 0) as i32 as f32);
    g.night = l.night;
    if g.war.shared && mission != 9 {
        // Beside and behind the first, two by two.
        let n = w.net.rank();
        let (s, row) = (if n & 1 == 1 { 1.0 } else { -1.0 }, ((n + 1) / 2) as f32);
        if g.me.gear_down {
            g.me.p = g.me.p + g.me.b.x * (s * 11.0) - g.me.b.z * (46.0 * (n / 2) as f32);
            g.me.p.y = max(height(&w.land, g.me.p.x, g.me.p.z), 0.0) + 2.33;
        } else {
            g.me.p = g.me.p + g.me.b.x * (s * 44.0 * row) + g.me.b.z * (36.0 * row);
        }
    }
    g.begin = (g.me.p, g.me.heading());
    g.war.seen(g.me.p, g.me.v, g.me.b);
    g.war.crew[g.war.own].on = true;
    let (h, p) = (g.me.heading(), g.me.p);
    let b = g.me.b;
    if !g.war.shared && team(mission) && !runway {
        g.war.spawn(JETS - 1, p + b.x * 52.0 + b.z * 40.0, h, 0, 0.3, p, false);
        g.war.spawn(JETS - 2, p - b.x * 52.0 + b.z * 46.0, h, 0, 0.3, p, false);
    }
    if w.land.chart.real != 0 {
        // Where mountains are high, the clouds leave their peaks free.
        let n = land::N as f32 * 0.5 * CELL;
        let mut top: f32 = 0.0;
        for j in 0..32 {
            for i in 0..32 {
                top = max(top, height(&w.land, n * (i as f32 - 15.5) / 16.0, n * (j as f32 - 15.5) / 16.0));
            }
        }
        if mission != 1 && mission != 3 {
            w.live.cover -= 0.34 * smooth(1100.0, 1900.0, top);
        }
        w.game.cover = w.live.cover;
        weather(w);
        if sortie(mission) {
            posts(w);
            stale(w);
            say(w, mission * 10 + 1);
        }
        say(w, if sortie(mission) { if runway { 1 } else { 0 } } else if runway { 1 } else if mission == 0 || mission == 5 { 3 } else { mission * 10 + 1 });
        return;
    }
    // People live here in every mission; whom they fight for differs.
    let base = PLACES[BASE];
    let goal = mission == 2;
    if mission == 2 {
        let r = PLACES[RADAR];
        site(w, 0, km(r.x, r.z, 0.0), r.turn, props::RADAR, 100.0, ZERO, true);
        site(w, 1, km(-9.2, 12.8, 0.0), 3.6, props::SHIP, 200.0, v3(sin(3.6), 0.0, -cos(3.6)) * 6.0, true);
        site(w, 2, km(-7.2, 13.5, 0.0), 3.5, props::SHIP, 200.0, v3(sin(3.5), 0.0, -cos(3.5)) * 6.0, true);
        let q = on(&base, -300.0, -420.0);
        site(w, 3, q, base.turn, props::DEPOT, 100.0, ZERO, true);
        let q = on(&base, 260.0, -430.0);
        site(w, 4, q, base.turn, props::DEPOT, 100.0, ZERO, true);
        for (k, x, z) in [(5usize, -5.6f32, 7.6f32), (6, 1.4, 1.8), (7, 4.6, -3.1), (8, -2.1, -5.4), (9, -5.2, -9.6)] {
            site(w, k, km(x, z, 0.0), 0.0, props::LAUNCHER, 60.0, ZERO, false);
        }
        for k in 0..4 {
            let q = on(&base, -420.0 + 190.0 * k as f32, 330.0);
            site(w, 10 + k, q, base.turn + 0.5 * PI, props::HANGAR, 100.0, ZERO, false);
        }
    } else if mission == 10 {
        // Ships in the fjord and launchers in the valley guard both mouths. What matters lies in the middle.
        site(w, 1, km(-10.4, -12.9, 0.0), 2.3, props::SHIP, 200.0, v3(sin(2.3), 0.0, -cos(2.3)) * 5.0, true);
        site(w, 2, km(-9.3, -14.2, 0.0), 3.3, props::SHIP, 200.0, v3(sin(3.3), 0.0, -cos(3.3)) * 4.0, true);
        site(w, 5, km(-4.3, -9.9, 0.0), 0.6, props::LAUNCHER, 60.0, ZERO, true);
        site(w, 6, km(-3.6, -7.2, 0.0), 0.6, props::LAUNCHER, 60.0, ZERO, hard > 0);
        let t = &w.land.tube;
        let p = t.point(v3(0.0, 0.0, -0.5 * w.land.long));
        site(w, 12, p, 0.0, props::CORE, 170.0, ZERO, false);
        w.game.war.sites[12].p = p + UP * HEART;
        for k in 0..4 {
            let q = on(&base, -420.0 + 190.0 * k as f32, 330.0);
            site(w, 14 + k, q, base.turn + 0.5 * PI, props::HANGAR, 100.0, ZERO, false);
        }
    } else if mission >= 5 && mission <= 8 {
        course(w, mission);
    } else if mission == 0 {
        // Not everybody on this island is a friend.
        for k in 0..4 {
            let q = on(&base, -420.0 + 190.0 * k as f32, 330.0);
            site(w, 10 + k, q, base.turn + 0.5 * PI, props::HANGAR, 100.0, ZERO, false);
        }
        site(w, 5, km(-4.3, -9.9, 0.0), 0.6, props::LAUNCHER, 60.0, ZERO, false);
        site(w, 6, km(-2.6, -6.9, 0.0), 0.6, props::LAUNCHER, 60.0, ZERO, false);
        site(w, 1, km(-10.4, -12.9, 0.0), 2.3, props::SHIP, 200.0, v3(sin(2.3), 0.0, -cos(2.3)) * 5.0, false);
        site(w, 7, km(-11.7, -14.4, 0.0), 0.6, props::LAUNCHER, 60.0, ZERO, false);
        site(w, 8, km(-12.35, -14.6, 0.0), 0.4, props::RADAR, 100.0, ZERO, false);
        for k in [1usize, 5, 6, 7] {
            w.game.war.sites[k].reload = 1e9;
        }
    } else if mission == 4 {
        // Helicopters among the towers, and launchers that drive along the boulevards.
        let easy = hard == 0;
        let river = |x: f32| town::stream(x).0;
        patrol(w, 20, props::HELI, (1024.0, 10500.0), (1024.0, 11600.0), 190.0, 40.0);
        patrol(w, 21, props::HELI, (180.0, river(180.0)), (1700.0, river(1700.0)), 74.0, 40.0);
        patrol(w, 22, props::HELI, (2048.0, 12780.0), (2048.0, 13900.0), 160.0, 40.0);
        patrol(w, 30, props::LAUNCHER, (430.0, 11276.0), (1500.0, 11276.0), 0.0, 40.0);
        patrol(w, 31, props::LAUNCHER, (2060.0, 12800.0), (2060.0, 13700.0), 0.0, 40.0);
        if !easy {
            patrol(w, 23, props::HELI, (330.0, 11264.0), (1950.0, 11264.0), 300.0, 40.0);
        }
        if hard >= 2 {
            patrol(w, 24, props::HELI, (3072.0, 12750.0), (3072.0, 13900.0), 110.0, 40.0);
            patrol(w, 32, props::LAUNCHER, (1036.0, 10300.0), (1036.0, 11500.0), 0.0, 40.0);
        }
    } else {
        for k in 0..3 {
            let q = on(&base, -420.0 + 190.0 * k as f32, 330.0);
            site(w, 10 + k, q, base.turn + 0.5 * PI, props::HANGAR, 100.0, ZERO, false);
            w.game.war.sites[10 + k].on = goal;
        }
        if mission != 2 {
            site(w, 1, km(-9.6, 13.4, 0.0), 0.5, props::SHIP, 200.0, v3(sin(0.5), 0.0, -cos(0.5)) * 5.0, false);
            w.game.war.sites[1].on = false;
        }
    }
    if mission == 13 {
        let q = &base_of(HOME);
        w.game.war.prey = *q;
    } else if mission == 16 {
        // Beside the train and some way ahead, so that one sees it come.
        train(w);
        let s = w.game.war.train.0;
        let (a, b) = (w.game.war.along(s), w.game.war.along(s + 5200.0));
        let d = (a - b).flat_dir();
        let p = b - d * 1500.0 + v3(-d.z, 0.0, d.x) * 600.0;
        let mut most = 0.0;
        for k in 0..30 {
            let q = p + d * (200.0 * k as f32);
            most = max(most, height(&w.land, q.x, q.z));
        }
        let g = &mut w.game;
        g.me.place(v3(p.x, most + 650.0, p.z), atan2(d.x, -d.z), 235.0);
        g.begin = (g.me.p, g.me.heading());
        g.war.seen(g.me.p, g.me.v, g.me.b);
        let (h, p, b) = (g.me.heading(), g.me.p, g.me.b);
        for (k, s) in [(JETS - 1, 1.0f32), (JETS - 2, -1.0)] {
            g.war.spawn(k, p + b.x * (52.0 * s) + b.z * 40.0, h, 0, 0.3, p, false);
        }
    } else if mission == 14 {
        fortress(w);
    } else if mission == 15 {
        w.game.war.prey = spots::carrier().t + UP * 24.0;
        for (k, x, z, a) in [(1usize, -6.0f32, 22.6f32, 1.5f32), (2, -2.6, 21.2, 1.7), (3, 0.4, 23.3, 1.4)] {
            let at = afloat(w, km(x, z, 0.0), 450.0);
            site(w, k, at, a, props::SHIP, 180.0, v3(sin(a), 0.0, -cos(a)) * 5.0, true);
            w.game.war.sites[k].reload = 14.0 + 7.0 * k as f32;
        }
        for k in 0..2 {
            let (a, b) = (km(-1.0 + 2.6 * k as f32, 20.2, 120.0), km(1.5 + 2.6 * k as f32, 23.6, 120.0));
            let d = (b - a).norm();
            site(w, 10 + k, a, atan2(d.x, -d.z), props::HELI, 40.0, d * 8.0, true);
            let s = &mut w.game.war.sites[10 + k];
            (s.p, s.ends, s.reload) = (a, [a, b], 18.0 + 6.0 * k as f32);
        }
    }
    w.game.cover = w.live.cover;
    weather(w);
    stale(w);
    say(w, mission * 10 + 1);
}
/// The middle of an airfield, a little above it.
fn base_of(k: usize) -> V3 {
    let q = &PLACES[k];
    v3(q.x * 1000.0, q.high + 4.0, q.z * 1000.0)
}
/// What is there from the beginning is so for everybody.
fn stale(w: &mut World) {
    for s in w.game.war.sites.iter_mut() {
        s.fresh = false;
    }
}
/// Brings rain, or takes it away: what the page asks for, or else what the flight has. The neon city shines in the wet,
/// and on some islands it rains when they are first seen.
pub fn weather(w: &mut World) {
    let c = &w.land.chart;
    let own = if w.game.mission == 15 { 2 } else if w.game.mission == 5 && c.real == 0 { 1 } else if w.game.mission == 0 && c.seed != 0 && c.real == 0 && c.dry < 0.5 && c.seed.wrapping_mul(2_654_435) >> 9 & 3 == 0 { 1 } else { 0 };
    let sky = if w.weather == 0 { own } else { w.weather - 1 };
    w.game.sky = sky;
    let l = &mut w.live;
    l.wet = if sky > 0 { 1.0 } else { 0.0 };
    l.snow = if sky > 0 && c.cold > 1500.0 { 1.0 } else { 0.0 };
    l.cover = w.game.cover + [0.0f32, 0.30, 0.36][sky.min(2) as usize];
    l.cover_own = l.cover;
    l.haze = [1.0f32, 3.0, 3.8][sky.min(2) as usize];
    l.sea_w.x = [0.7f32, 1.0, 1.25][sky.min(2) as usize];
    // How high the swell runs.
    l.sea_w.y = [0.60f32, 2.2, 6.0][sky.min(2) as usize];
    w.game.bolt_t = 4.0;
    w.game.war.wind = v3(6.0, 0.0, 3.0) * [1.0f32, 1.5, 2.4][sky.min(2) as usize];
    l.wind = w.game.war.wind;
}
/// Lays out the gates of a course.
fn course(w: &mut World, mission: u32) {
    let mut n = 0;
    let gates = &mut w.game.gates;
    let mut add = |x: f32, z: f32, y: f32| {
        if n < MOST_GATES {
            gates[n] = km(x, z, y);
            n += 1;
        }
    };
    if mission == 6 {
        for (x, z, y) in [(1.72f32, -13.1f32, 760.0f32), (2.65, -11.95, 680.0), (4.05, -11.42, 648.0), (5.4, -11.68, 642.0)] {
            add(x, z, y);
        }
        for k in 0..10 {
            let t = 1.16 + 0.485 * k as f32;
            let q = gorge(min(t, 5.9));
            add(q.0, q.1, max(q.2, 0.0) + 80.0 + 122.0 * smooth(2.7, 1.0, t));
        }
        add(8.1, -18.2, 90.0);
        add(8.0, -19.4, 130.0);
    }
    if mission == 7 {
        // Up one boulevard, round behind the towers, down another, and along the river.
        for (x, z, y) in [(2.048f32, 16.7f32, 330.0f32), (2.048, 15.2, 210.0), (2.048, 13.9, 190.0), (2.048, 12.4, 200.0), (2.048, 11.0, 220.0), (2.048, 9.5, 260.0), (1.9, 7.9, 380.0), (0.9, 6.7, 460.0), (-0.4, 6.7, 460.0), (-1.02, 7.9, 380.0), (-1.024, 9.4, 230.0), (-1.024, 10.9, 200.0), (-1.024, 12.4, 200.0), (-1.024, 14.0, 230.0), (-1.4, 15.9, 400.0), (-2.9, 16.7, 430.0), (-4.4, 15.3, 330.0), (-4.5, 13.3, 170.0)] {
            add(x, z, y);
        }
        for x in [-2.6f32, -0.5, 1.55, 3.6, 5.65] {
            add(x, town::stream(x * 1000.0).0 * 0.001, 96.0);
        }
        add(7.6, 11.4, 200.0);
    }
    if mission == 8 {
        for (x, z, y) in [(-12.0f32, -14.5f32, 330.0f32), (-10.8, -13.7, 210.0), (-9.6, -12.94, 140.0)] {
            add(x, z, y);
        }
        let (t, l) = (w.land.tube, w.land.long);
        for s in [-420.0f32, -70.0, l + 90.0, l + 700.0] {
            let p = t.point(v3(0.0, 50.0, -s));
            add(p.x * 0.001, p.z * 0.001, p.y);
        }
        for (x, z, y) in [(-3.0f32, -7.9f32, 330.0f32), (-1.6, -6.7, 620.0), (0.4, -6.1, 900.0), (2.6, -5.6, 1050.0), (4.9, -4.9, 1290.0), (6.6, -3.4, 1150.0), (7.4, -1.2, 800.0)] {
            add(x, z, y);
        }
    }
    w.game.ngates = n as u32;
    if mission != 6 {
        // Over the hills of this island, and high enough that the way between two gates is free as well.
        for k in 0..n {
            let q = w.game.gates[k];
            if inside(&w.land, q).is_some() || mission == 8 && k < 7 {
                continue;
            }
            let mut most = 0.0;
            for i in 0..24 {
                let (a, r) = (TAU * i as f32 / 8.0, 70.0 + 90.0 * (i / 8) as f32);
                most = max(most, height(&w.land, q.x + sin(a) * r, q.z + cos(a) * r));
            }
            for i in 1..5 {
                let e = w.game.gates[(k + 1).min(n - 1)];
                let p = mix3(q, e, i as f32 / 10.0);
                most = max(most, height(&w.land, p.x, p.z));
                let e = w.game.gates[k.max(1) - 1];
                let p = mix3(q, e, i as f32 / 10.0);
                most = max(most, height(&w.land, p.x, p.z));
            }
            w.game.gates[k].y = max(q.y, most + 110.0);
        }
    }
}
/// Which way a gate looks: from the one before to the one after.
pub fn gate_way(g: &Game, k: usize) -> V3 {
    let n = g.ngates as usize;
    let (a, b) = (g.gates[k.max(1) - 1], g.gates[(k + 1).min(n - 1)]);
    let near = |q: V3| (q - g.gates[k]).norm();
    if k == 0 { near(b) } else if k + 1 >= n { -near(a) } else { (near(b) - near(a)).norm() }
}
fn fly_course(w: &mut World, dt: f32) {
    let g = &mut w.game;
    if g.gate >= g.ngates || !g.alive || g.ended != 0 {
        return;
    }
    if g.gate > 0 {
        g.race += dt;
    }
    let k = g.gate as usize;
    let d = gate_way(g, k);
    let (a, b) = ((g.was_p - g.gates[k]).dot(d), (g.me.p - g.gates[k]).dot(d));
    if a < 0.0 && b >= 0.0 {
        let q = g.was_p + (g.me.p - g.was_p) * (a / (a - b)) - g.gates[k];
        let off = q.len();
        if off < 900.0 {
            let hit = off < 56.0;
            if !hit {
                g.fine += 3.0;
            }
            if hit || k > 0 {
                g.gate += 1;
                g.war.tell(if hit { event::GATE } else { event::PAST }, g.me.p, k as f32);
            }
        }
    }
    if g.gate >= g.ngates {
        g.ended = 1;
    }
}
/// Notes which of the island's places the player has seen from near by.
fn explore(w: &mut World) {
    let g = &mut w.game;
    for (k, q) in w.land.chart.famous.iter().enumerate() {
        let (x, z) = (g.me.p.x - q.0 * 1000.0, g.me.p.z - q.1 * 1000.0);
        if g.found >> k & 1 == 0 && x * x + z * z < q.2 * q.2 * 1e6 && (k != 10 || w.town.real || inside(&w.land, g.me.p).is_some()) {
            g.found |= 1 << k;
            g.war.tell(event::FOUND, g.me.p, k as f32);
        }
    }
    if g.mission != 0 || w.land.chart.real != 0 {
        return;
    }
    if !g.war.chief {
        return;
    }
    for (k, q) in HOSTILE.iter().enumerate() {
        let near = |p: V3| {
            let (x, z) = (p.x - q.0 * 1000.0, p.z - q.1 * 1000.0);
            x * x + z * z < 5200.0 * 5200.0
        };
        if g.awake >> k & 1 == 0 && (near(g.me.p) || g.war.crew.iter().any(|q| q.on && near(q.p))) {
            if g.awake == 0 {
                for s in [1usize, 5, 6, 7] {
                    g.war.sites[s].reload = 9.0 + s as f32;
                }
            }
            g.awake |= 1 << k;
            let p = g.me.p;
            for n in 0..2 {
                let at = km(q.0 + 0.4 * n as f32, q.1, 0.0);
                let y = max(height(&w.land, at.x, at.z), 0.0) + 900.0;
                g.war.spawn(k * 2 + n, v3(at.x, y, at.z), atan2(p.x - at.x, at.z - p.z), 1, 0.1 * k as f32, at, false);
            }
            announce(w, 69);
            return;
        }
    }
}
/// Steam, smoke and the trails of airliners: what goes on in the world without anybody's doing.
fn world_goes_on(w: &mut World, dt: f32) {
    let g = &mut w.game;
    let eye = g.me.p;
    // Whoever flies low tears up water, snow or dust behind him.
    let over = g.me.p.y - g.floor;
    g.spray_t -= dt;
    if g.alive && !g.me.ground && over < 46.0 && g.me.speed > 130.0 && g.spray_t < 0.0 && g.indoors < 0.5 && (w.town.real || town::shore(eye.x, eye.z) > 4600.0) {
        g.spray_t = 0.028;
        let c = &w.land.chart;
        let sea = height(&w.land, eye.x, eye.z) < 0.5;
        let much = smooth(46.0, 14.0, over) * smooth(130.0, 260.0, g.me.speed);
        let (color, alpha) = if sea { (v3(0.86, 0.90, 0.93), 0.50) } else if c.cold > 1500.0 { (v3(0.88, 0.90, 0.94), 0.45) } else if w.live.wet > 0.5 { (v3(0.60, 0.64, 0.66), 0.30) } else { (mix3(v3(0.42, 0.38, 0.29), v3(0.62, 0.48, 0.32), c.dry), 0.26 + 0.20 * c.dry) };
        let back = g.me.b.z;
        for s in [-1.0f32, 1.0] {
            let (a, b, e) = (g.war.rnd(), g.war.both(), g.war.rnd());
            let q = g.me.p + back * (14.0 + 6.0 * a) + g.me.b.x * (s * (2.0 + 3.0 * e));
            let p = v3(q.x, max(height(&w.land, q.x, q.z), 0.0) + 0.6, q.z);
            g.war.bit(Bit { p, v: v3(b * 3.0, 6.0 + 9.0 * e * much, s * 2.0) + g.me.v * 0.10, age: 0.0, life: 1.1 + 0.9 * a, s0: 2.2, s1: 9.0 + 9.0 * e, kind: crate::film::puff::SMOKE, color, alpha: alpha * much, seed: a, heat: 0.0, spin: b * 2.0, drag: 1.2, sink: 5.0 });
        }
    }
    // Lightning, and its thunder.
    g.bolt_age += dt;
    if g.sky == 2 {
        g.bolt_t -= dt;
        if g.bolt_t < 0.0 {
            let (a, b, c) = (g.war.rnd(), g.war.rnd(), g.war.rnd());
            g.bolt_t = 3.5 + 9.0 * a;
            g.bolt_age = 0.0;
            // Mostly ahead, where it is seen.
            let way = atan2(g.me.v.x, -g.me.v.z) + (b - 0.5) * 2.2;
            let far = 2600.0 + 7500.0 * c;
            let (x, z) = (eye.x + sin(way) * far, eye.z - cos(way) * far);
            g.bolt_at = v3(x, max(height(&w.land, x, z), 0.0), z);
            let at = g.bolt_at;
            g.war.tell(event::THUNDER, at, 1.0 + b);
        }
    }
    let t = g.bolt_age;
    // It flickers: two or three strokes close after each other.
    w.live.bolt = if g.sky == 2 && t < 0.55 { max(exp_neg(t * 16.0), max(0.8 * exp_neg(abs(t - 0.14) * 26.0), 0.55 * exp_neg(abs(t - 0.30) * 18.0))) } else { 0.0 };
    g.steam_t -= dt;
    if g.steam_t < 0.0 {
        g.steam_t = 0.42;
        let q = &w.land.chart.places[PLANT];
        let m = M34::yaw(-q.turn, v3(q.x * 1000.0, q.high, q.z * 1000.0));
        if !w.town.real && (m.t - eye).len() < 13_000.0 {
            for x in [-170.0f32, -50.0, 70.0, 190.0] {
                let (a, b, c) = (g.war.rnd(), g.war.both(), g.war.both());
                g.war.bit(Bit { p: m.point(v3(x + 9.0 * b, 128.0, -120.0 + 9.0 * c)), v: v3(5.0 + b, 9.0 + 3.0 * a, 2.5 + c), age: 0.0, life: 13.0 + 4.0 * a, s0: 27.0, s1: 88.0, kind: crate::film::puff::SMOKE, color: v3(0.80, 0.82, 0.84), alpha: 0.42, seed: a, heat: 0.0, spin: b * 0.6, drag: 0.02, sink: -0.2 });
            }
        }
        for k in 0..w.town.out.n {
            let s = &w.town.out.list[k];
            if s.mesh as usize == spots::RIG && (s.m.t - eye).len() < 9000.0 {
                let (a, b, c) = (g.war.rnd(), g.war.both(), g.war.both());
                g.war.bit(Bit { p: s.m.point(v3(-93.0, 82.0, -52.0)), v: v3(6.0 + b, 9.0 + 4.0 * a, 3.0 + c), age: 0.0, life: 7.0, s0: 5.0, s1: 30.0, kind: crate::film::puff::SMOKE, color: v3(0.05, 0.05, 0.05), alpha: 0.35, seed: a, heat: 0.0, spin: b, drag: 0.05, sink: -0.8 });
            }
        }
    }
    for k in 0..3 {
        let (p, yaw) = spots::liner(k, w.live.time);
        if (p - eye).len() < 26_000.0 {
            if g.liners[k] < 0 {
                g.liners[k] = g.war.trail(3, 150.0, 34.0, 1.6, 0.9, v3(0.95, 0.96, 0.98), 0.7);
            }
            let t = g.liners[k];
            g.war.feed(t, p - v3(sin(yaw), 0.0, -cos(yaw)) * 70.0, 1.0);
        } else if g.liners[k] >= 0 {
            g.war.trails[g.liners[k] as usize].fed = false;
            g.liners[k] = -1;
        }
    }
}
/// Says something that everybody hears.
fn announce(w: &mut World, id: u32) {
    if id != 0 {
        w.game.war.post(War::note(word::SAY, id as i32, 0));
    }
    say(w, id);
}
pub fn say(w: &mut World, id: u32) {
    if id == 0 {
        return;
    }
    let g = &mut w.game;
    g.says[(g.nsays & 15) as usize] = id;
    g.nsays += 1;
}

/// Things that happen once: 1 next target, 2 next camera, 3 gear, 4 weapon, 5 pause, 6 show the flow, 7 drones,
/// 8 set the camera, 9 end the slow view, 12 go on from half way, 14 take a target by its number, 16 orders, 17 the weather,
/// 18 friends beside the player, for tests, 19 on to the next step of a lesson.
pub fn command(w: &mut World, what: u32, a: i32, b: i32, c: i32) -> i32 {
    behind(w);
    match what {
        1 => next_target(w, a != 0),
        2 => {
            let g = &mut w.game;
            if view::own(g.view) {
                let list: &[u32] = if a == 0 { &view::MAIN } else { &view::MORE };
                let mut at = 0;
                for k in 0..list.len() {
                    if list[k] == g.base_view {
                        at = k + 1;
                    }
                }
                g.base_view = list[at % list.len()];
                g.view = g.base_view;
                g.pass_t = 0.0;
                g.reset = true;
            }
        }
        3 => {
            if !w.game.me.ground {
                w.game.me.gear_down = !w.game.me.gear_down;
            }
        }
        4 => w.game.weapon = if a > 0 { (a - 1).min(1) as u32 } else { w.game.weapon ^ 1 },
        5 => w.game.paused = a != 0,
        17 => {
            // The weather, at once.
            w.weather = a.clamp(0, 3) as u32;
            weather(w);
            w.game.reset = true;
        }
        20 => {
            // For tests: the end of one of the enemies.
            let by = w.game.war.myself();
            w.game.war.harm(a, 1e6, by);
        }
        19 => {
            // On to the next step of a lesson.
            if teaches(w.game.mission) && w.game.phase < last_step(w.game.mission) {
                let next = w.game.phase + 1;
                lesson(w, next);
            }
        }
        18 => w.net.parade = a as f32,
        21 => {
            // For pictures: something of the size b/10 blows up a metres ahead and c metres above, or on the ground.
            let g = &mut w.game;
            let ground = c <= -999;
            let p = g.me.p - g.me.b.z * a as f32;
            let p = if ground { v3(p.x, land::height(&w.land, p.x, p.z) + 1.0, p.z) } else { p + UP * c as f32 };
            g.war.boom(p, ZERO, b as f32 * 0.1, ground);
        }
        6 => w.game.flow = !w.game.flow,
        7 => {
            let (p, b) = (w.game.me.p, w.game.me.b);
            let h = w.game.me.heading();
            for n in 0..2 {
                // Numbers that no mission uses.
                let k = JETS - 4 + n;
                w.game.war.spawn(k, p - b.z * 2600.0 + b.x * (240.0 * (n as f32 - 0.5)) + UP * 150.0, h, 1, 0.0, p, false);
                let j = &mut w.game.war.jets[k];
                (j.reload, j.gun, j.flares) = (1e9, 1e9, 0);
            }
        }
        8 => {
            let g = &mut w.game;
            g.base_view = a as u32;
            g.view = a as u32;
            g.pass_t = 0.0;
            g.reset = true;
        }
        10 => {
            // For tests: to a place in metres.
            let g = &mut w.game;
            g.me.p = v3(a as f32, b as f32, c as f32);
            g.reset = true;
        }
        11 => {
            // For tests: a heading in degrees and a speed.
            let g = &mut w.game;
            g.me.b = M34::yaw(-(a as f32) * DEG, ZERO);
            g.me.v = -g.me.b.z * b as f32;
            g.me.w = ZERO;
            g.reset = true;
        }
        12 => return back(w) as i32,
        16 => {
            // Orders to the wingmen. The answer: 0 there are none on this flight, 1 none is left, or what was said.
            let g = &mut w.game;
            if g.war.shared || !team(g.mission) {
                return 0;
            }
            if !g.war.jets[JETS - 1].on && !g.war.jets[JETS - 2].on {
                return 1;
            }
            if a == 4 {
                g.war.heavy = !g.war.heavy;
                return if g.war.heavy { 5 } else { 6 };
            }
            g.war.order = a.clamp(1, 3) as u32;
            return 1 + a.clamp(1, 3);
        }
        15 => {
            // To one of the places, or on the deck of the carrier.
            let k = a as usize;
            if k < FAMOUS.len() && w.game.alive && (w.game.mission == 0 || w.game.mission == 5) {
                let island = w.land.chart.real == 0;
                let (gate, ground) = (k == 10 && island, k == 2 && island);
                let q = w.land.chart.famous[k];
                let g = &mut w.game;
                if ground {
                    let m = spots::carrier();
                    let p = m.point(v3(0.0, spots::DECK.0 + 2.33, 74.0));
                    g.me.place(p, 0.35, 0.5);
                    (g.me.gear, g.me.gear_down, g.me.throttle, g.me.core) = (1.0, true, 0.0, 0.1);
                } else {
                    let (at, h) = if gate { (w.land.tube.point(v3(0.0, 50.0, 2300.0)), atan2(-w.land.tube.z.x, w.land.tube.z.z)) } else { (km(q.0 - 2.4, q.1 + 1.5, 0.0), 1.01) };
                    let mut low = max(height(&w.land, q.0 * 1000.0, q.1 * 1000.0), 0.0);
                    for i in 0..9 {
                        let u = i as f32 / 8.0;
                        low = max(low, height(&w.land, mix(at.x, q.0 * 1000.0, u), mix(at.z, q.1 * 1000.0, u)));
                    }
                    let y = if gate { at.y + 30.0 } else { low + if k == 3 && island { 1300.0 } else { 420.0 } };
                    g.me.place(v3(at.x, y, at.z), h, 225.0);
                    (g.me.throttle, g.me.core) = (0.6, 0.75);
                }
                (g.trails, g.contrails) = ([-1, -1], [-1, -1]);
                (g.was_b, g.was_p) = (g.me.b, g.me.p);
                g.war.seen(g.me.p, g.me.v, g.me.b);
                (g.reset, g.saving, g.pass_t) = (true, 0.0, 0.0);
            }
        }
        14 => {
            // The target that a finger points at.
            let g = &mut w.game;
            if a != g.target && cost(g, a) < 1e9 {
                g.target = a;
                g.lock = 0.0;
            }
        }
        13 => {
            // For tests: everything hostile is gone.
            for k in 0..JETS as i32 + SITES as i32 {
                let k = if k < JETS as i32 { k } else { 100 + k - JETS as i32 };
                if k >= 100 || w.game.war.jets[k as usize].side == 1 {
                    let by = w.game.war.myself();
                    w.game.war.harm(k, 1e6, by);
                }
            }
        }
        9 => {
            let g = &mut w.game;
            (g.follow, g.after, g.view, g.reset) = (-1, 0.0, g.base_view, true);
        }
        _ => {}
    }
    w.game.view as i32
}

/// Keeps how things stand, to come back to.
fn keep(w: &mut World) {
    // With others one comes back to them instead.
    if w.game.war.shared {
        return;
    }
    w.game.halfway = true;
    unsafe { std::ptr::copy_nonoverlapping(&w.game as *const Game, &mut w.half as *mut Game, 1) };
}
/// Back to half way: whole again, high enough, and with nothing in the air that was meant for us.
fn back(w: &mut World) -> bool {
    if !w.game.halfway || w.half.mission != w.game.mission {
        return false;
    }
    let (input, base) = (w.game.input, w.game.base_view);
    unsafe { std::ptr::copy_nonoverlapping(&w.half as *const Game, &mut w.game as *mut Game, 1) };
    let g = &mut w.game;
    (g.input, g.base_view, g.view, g.reset) = (input, base, base, true);
    let (h, mut p) = (g.me.heading(), g.me.p);
    p.y = max(p.y, max(height(&w.land, p.x, p.z), 0.0) + 1500.0);
    g.me.place(p, h, 250.0);
    g.me.core = 0.7;
    g.war.hurt = 0.0;
    for s in g.war.shots.iter_mut() {
        s.on = false;
    }
    (g.hp, g.follow, g.after, g.held, g.saving) = (100.0, -1, 0.0, 0.0, 0.0);
    (g.missiles, g.specials, g.flares, g.ammo) = (g.missiles.max(36), g.specials.max(8), g.flares.max(14), g.ammo.max(900));
    (g.rail, g.rail2, g.trails, g.contrails) = ([0.0; 2], [0.0; 4], [-1, -1], [-1, -1]);
    (g.was_b, g.was_p) = (g.me.b, g.me.p);
    g.war.seen(g.me.p, g.me.v, g.me.b);
    g.war.crew[g.war.own].on = true;
    true
}
/// Another aircraft for whoever lost his: behind the friend who is nearest, or where the mission began.
fn return_(w: &mut World) {
    let g = &mut w.game;
    let near = g.war.nearest(g.after_at);
    let (mut p, h) = if near == NOBODY {
        (g.begin.0 + UP * 900.0, g.begin.1)
    } else {
        let q = g.war.crew[(near - PLAYER) as usize & 7];
        let d = v3(q.v.x, 0.0, q.v.z).norm();
        (q.p - d * 1300.0 + UP * 260.0, atan2(d.x, -d.z))
    };
    let d = v3(sin(h), 0.0, -cos(h));
    let mut most: f32 = 0.0;
    for k in 0..8 {
        let q = p + d * (260.0 * k as f32);
        most = max(most, max(height(&w.land, q.x, q.z), w.town.below(v3(q.x, 3000.0, q.z))));
    }
    p.y = clamp(p.y, most + 380.0, 7000.0);
    g.me.place(p, h, 240.0);
    (g.me.throttle, g.me.core) = (0.7, 0.8);
    g.war.hurt = 0.0;
    (g.hp, g.alive, g.away, g.follow, g.after, g.held, g.saving) = (100.0, true, 0.0, -1, 0.0, 0.0, 0.0);
    (g.missiles, g.specials, g.flares, g.ammo) = (g.missiles.max(24), g.specials.max(4), g.flares.max(10), g.ammo.max(600));
    (g.rail, g.rail2, g.trails, g.contrails) = ([0.0; 2], [0.0; 4], [-1, -1], [-1, -1]);
    (g.was_b, g.was_p, g.view, g.reset) = (g.me.b, g.me.p, g.base_view, true);
    g.spare -= 1;
    g.war.seen(g.me.p, g.me.v, g.me.b);
    let own = g.war.own;
    (g.war.crew[own].on, g.war.crew[own].calm) = (true, g.war.time + 6.0);
}

/// How well something would do as a target: the nearer it is to where the nose points, the lower.
fn cost(g: &Game, k: i32) -> f32 {
    let (p, _, there) = g.war.about(k);
    if !there || (k < 100 && g.war.jets[k as usize].side == 0) {
        return 1e9;
    }
    let d = p - g.me.p;
    let far = d.len();
    let c = -g.me.b.z.dot(d) / max(far, 1.0);
    // What a friend aims at already comes later, so that not all go for the same.
    let taken = g.war.shared && g.war.crew.iter().enumerate().any(|(n, q)| n != g.war.own && q.on && q.look.target == k);
    // What flies towards something that is guarded does not wait.
    let hurry = if k >= 100 && g.war.sites[(k - 100) as usize].kind == props::CRUISE { 0.55 } else { 1.0 };
    far * (1.6 - c) * hurry + if c < 0.2 { 9000.0 * hurry } else { 0.0 } + if taken { 2600.0 } else { 0.0 }
}
fn next_target(w: &mut World, _back: bool) {
    let g = &mut w.game;
    // The best one that is not the one at hand; again and again leads through those ahead.
    let now = cost(g, g.target);
    let (mut best, mut first) = ((1e9, NOBODY), (1e9, NOBODY));
    for k in 0..JETS as i32 + SITES as i32 {
        let k = if k < JETS as i32 { k } else { 100 + k - JETS as i32 };
        let c = cost(g, k);
        if c < first.0 && k != g.target {
            first = (c, k);
        }
        if c > now && c < best.0 && k != g.target {
            best = (c, k);
        }
    }
    let to = if best.1 != NOBODY { best } else { first };
    if to.1 != NOBODY && to.0 < 1e9 {
        g.target = to.1;
        g.lock = 0.0;
    }
}

fn weapons(w: &mut World, dt: f32) {
    let g = &mut w.game;
    let i = g.hand;
    let me = g.war.myself();
    let nose = -g.me.b.z;
    if !g.war.about(g.target).2 {
        g.target = NOBODY;
        g.lock = 0.0;
        next_target(w, false);
    }
    let g = &mut w.game;
    let (tp, _, there) = g.war.about(g.target);
    let d = tp - g.me.p;
    let far = d.len();
    let long = g.me.spec().reach;
    let reach = if g.weapon == 1 { long } else if g.target >= 100 { 4200.0 } else { 3300.0 };
    // What stands behind a house cannot be locked.
    g.hidden = there && far < 7000.0 && !w.town.clear(g.me.p, tp);
    if there && g.mission == 14 && g.target >= 100 {
        // Nor what lies behind the hull of the fortress.
        let s = &g.war.sites[FORTRESS];
        g.hidden |= (1..12).any(|k| s.holds(tp + UP * if g.target == 100 + FORTRESS as i32 { 0.0 } else { 3.0 } - d * (9.0 * k as f32 / max(far, 1.0))));
    }
    let seen = there && far < reach && nose.dot(d) > 0.88 * far && !g.hidden;
    g.lock = if seen { min(g.lock + dt * 1.9, 1.0) } else { max(g.lock - dt * 3.0, 0.0) };
    g.locked = seen && g.lock >= 1.0;
    // The long missiles go for four at once.
    g.multi = [NOBODY; 4];
    if g.weapon == 1 {
        let mut n = 0;
        if g.locked && g.target < 100 {
            g.multi[0] = g.target;
            n = 1;
        }
        for k in 0..JETS as i32 {
            let (p, _, there) = g.war.about(k);
            let d = p - g.me.p;
            if n < 4 && there && k != g.target && g.war.jets[k as usize].side == 1 && d.len() < long && nose.dot(d) > 0.80 * d.len() {
                g.multi[n] = k;
                n += 1;
            }
        }
    }
    for r in g.rail.iter_mut() {
        *r = max(*r - dt, 0.0);
    }
    for r in g.rail2.iter_mut() {
        *r = max(*r - dt, 0.0);
    }
    let fire = i[key::FIRE] > 0.5;
    let pressed = fire && g.held <= 0.0;
    g.held = if fire { g.held + dt } else { 0.0 };
    let b = g.me.b;
    let own = plan(g.me.kind);
    let cg = own.balance();
    let at = |x: f32, y: f32, z: f32| g.me.p + b.dir(v3(x, y, z) - cg);
    // From where one leaves: its rail, or the bay in the belly.
    let rail = |k: usize| {
        let q = own.rails[k];
        if q.1 < 50.0 { at(q.0, q.1 - 0.10, q.2 + 0.4) } else { at(if k & 1 == 0 { 0.5 } else { -0.5 }, -1.25, 0.6) }
    };
    if pressed && g.alive {
        if g.weapon == 0 {
            let side = if g.rail[0] <= g.rail[1] { 0 } else { 1 };
            if g.missiles > 0 && g.rail[side] <= 0.0 {
                let k = g.war.launch(me, rail(side), &b, g.me.v, if g.locked { g.target } else { NOBODY }, 0);
                g.rail[side] = 3.4;
                g.missiles -= 1;
                if g.locked && k >= 0 {
                    g.follow = k;
                }
            }
        } else if g.specials > 0 {
            let mut first = true;
            for n in 0..4 {
                let to = if g.multi[n] != NOBODY { g.multi[n] } else { continue };
                if g.rail2[n] > 0.0 || g.specials <= 0 {
                    continue;
                }
                let k = g.war.launch(me, rail(n + 2), &b, g.me.v, to, 2);
                g.rail2[n] = 7.0;
                g.specials -= 1;
                if first && k >= 0 {
                    g.follow = k;
                    first = false;
                }
            }
        }
    }
    // The gun turns up to speed first.
    let gun = i[key::GUN] > 0.5 && g.ammo > 0 && g.alive;
    g.barrel = toward(g.barrel, if gun { 1.0 } else { 0.0 }, dt * 4.5);
    g.gun_t -= dt;
    let mut n = 0;
    while gun && g.barrel > 0.6 && g.gun_t < 0.0 && n < 4 && g.ammo > 0 {
        g.gun_t += 0.0125;
        g.ammo -= 1;
        n += 1;
        let muzzle = at(0.62, 0.52, -4.1);
        // It helps a little when the aim is nearly right.
        let mut aim = nose;
        if there && far < 1400.0 && i[key::HELP] > 0.5 {
            let (_, tv, _) = g.war.about(g.target);
            let t = far / 1060.0;
            let to = (d + (tv - g.me.v) * t + UP * (0.5 * G * t * t)).norm();
            if to.dot(nose) > 0.9985 {
                aim = mix3(nose, to, 0.75).norm();
            }
        }
        let v = g.me.v;
        g.war.fire(muzzle, v, aim, 0.0022, true, false);
        let e = g.war.both();
        g.war.bit(Bit { p: muzzle + nose * 0.9, v: v + nose * 30.0, age: 0.0, life: 0.035, s0: 0.55, s1: 0.9, kind: crate::film::puff::GLOW, color: v3(60.0, 36.0, 15.0), alpha: 1.0, seed: 0.0, heat: 1.0, spin: e, drag: 0.0, sink: 0.0 });
    }
    if g.gun_t < 0.0 {
        g.gun_t = 0.0;
    }
    g.flare_t = max(g.flare_t - dt, 0.0);
    if i[key::FLARE] > 0.5 && g.flare_t <= 0.0 && g.flares > 0 && g.alive {
        g.flares -= 1;
        g.flare_t = 1.0;
        let own = g.war.own;
        g.war.crew[own].flare = 2.2;
        let (p, v) = (g.me.p, g.me.v);
        g.war.flare(p, v, &b);
        g.war.post(War::note(word::FLARE, me, 0));
    }
}

/// How much may come through to what the player guards, before it is lost.
pub fn stands(g: &Game) -> u32 {
    let more = if g.mission == 16 { return 1 } else if g.mission == 15 { 2 } else { (g.mission == 13) as u32 };
    more + if g.hard == 0 { 3 } else { 2 }
}
/// How the mission goes on.
fn script(w: &mut World, dt: f32) {
    let g = &mut w.game;
    g.clock += dt;
    g.total += dt;
    let shared = g.war.shared;
    if shared {
        together(w, dt);
        if !w.game.war.chief {
            return;
        }
    }
    let many = w.net.many();
    let g = &mut w.game;
    // What came through to the tower hurts, and too much of it is the end.
    if g.mission == 16 {
        // The train slows down when an engine is lost, and stops without any.
        let n = [TRAIN, TRAIN + 9].iter().filter(|k| g.war.sites[**k].on).count();
        g.war.train.1 = toward(g.war.train.1, [0.0f32, 17.0, 30.0][n], dt * 2.0);
        g.war.train.0 += g.war.train.1 * dt;
        if left(&g.war) <= 0.0 && g.war.through == 0 {
            g.war.through = 9;
            let p = g.war.sites[TRAIN].p;
            g.war.tell(event::TOWER, p, 3.0);
        }
    }
    if (g.mission == 4 || g.mission == 23 || g.mission == 13 || g.mission == 15 || g.mission == 16) && g.war.through >= stands(g) && (g.alive || shared) {
        if g.waves != 9 {
            g.waves = 9;
            g.clock = 0.0;
            let id = match g.mission {
                4 => 47,
                m => m * 10 + 9,
            };
            announce(w, id);
        } else if g.clock > 4.5 {
            g.ended = 3;
        }
        return;
    }
    let foes = g.war.jets.iter().filter(|j| j.on && j.side == 1).count();
    let goals = g.war.sites.iter().filter(|s| s.on && s.goal).count();
    let p = heart(g);
    let hard = g.war.hard;
    let next = |g: &mut Game| {
        g.phase += 1;
        g.clock = 0.0;
    };
    let mut talk = 0;
    if g.ended != 0 {
        return;
    }
    if teaches(g.mission) {
        return learn(w, dt);
    }
    if shared {
        // It is lost when nobody is left who can come back.
        if g.war.crew.iter().all(|q| !q.here || !q.on && q.look.out) {
            g.ended = if sortie(g.mission) && g.phase >= 3 { 1 } else { 2 };
            return;
        }
    } else if !g.alive {
        if g.clock > 3.6 {
            // What has been done stays done, even when the way home goes wrong.
            g.ended = if sortie(g.mission) && g.phase >= 3 { 1 } else { 2 };
        }
        return;
    }
    match (g.mission, g.phase) {
        (0, 0) => {
            if if shared { g.war.crew.iter().any(|q| q.on && !q.look.ground && q.p.y - height(&w.land, q.p.x, q.p.z) > 120.0) } else { !g.me.ground && g.me.p.y - if w.town.real { g.floor - 60.0 } else { 0.0 } > 120.0 } {
                next(g);
                talk = 2;
            }
        }
        (1, 0) => {
            if g.clock > 7.0 {
                for k in 0..4 {
                    g.war.spawn(k, km(-6.0 + 0.45 * k as f32, 9.5 - 0.2 * k as f32, 3800.0 + 90.0 * k as f32) + if w.town.real { km(6.0, -10.0, 0.0) } else { ZERO }, PI + 0.35, 1, 0.0, p, true);
                }
                next(g);
                talk = 12;
            }
        }
        (1, 1) => {
            if foes == 0 && g.clock > 2.0 {
                next(g);
                talk = 13;
            }
        }
        (1, 2) => {
            if g.clock > 6.0 {
                for k in 0..5 {
                    let a = 0.5 * k as f32;
                    let d = v3(sin(a - 1.0), 0.0, -cos(a - 1.0)) * 7800.0;
                    g.war.spawn(k, v3(p.x + d.x, 3700.0 + 200.0 * k as f32, p.z + d.z), a - 1.0 + PI, 1, if k == 0 { 0.6 } else { 0.0 }, p, true);
                }
                next(g);
                talk = 14;
            }
        }
        (1, 3) => {
            if foes == 0 && g.clock > 2.0 {
                next(g);
                talk = 15;
            }
        }
        (2, 0) => {
            if g.clock > 9.0 {
                for k in 0..3 {
                    g.war.spawn(k, km(-2.0 + 0.5 * k as f32, 7.0, 2600.0 + 120.0 * k as f32), -1.7, 1, 0.0, p, false);
                }
                next(g);
                talk = 22;
            }
        }
        (2, 1) => {
            if goals <= 3 {
                next(g);
                talk = 23;
                for k in 4..7 {
                    g.war.spawn(k, km(-3.4 + 0.3 * k as f32, -9.0, 1900.0 + 150.0 * k as f32), PI, 1, if k == 4 { 0.5 } else { 0.0 }, p, false);
                }
            }
        }
        (2, 2) => {
            if goals == 0 {
                next(g);
                talk = 25;
            } else if goals == 1 && g.waves == 0 {
                g.waves = 1;
                talk = 24;
            }
        }
        (3, 0) => {
            if g.clock > 8.0 {
                for k in 0..3 {
                    g.war.spawn(k, km(7.0 + 0.5 * k as f32, 9.0, 4200.0 + 150.0 * k as f32) + if w.town.real { km(-7.0, -9.0, 0.0) } else { ZERO }, PI - 0.4, 1, 0.55 + 0.25 * hard, p, true);
                }
                next(g);
                talk = 32;
            }
        }
        (3, 1) => {
            if foes == 0 && g.clock > 2.0 {
                next(g);
                talk = 33;
            }
        }
        (3, 2) => {
            if g.clock > 7.0 {
                for k in 0..if hard < 0.25 { 3 } else { 4 } {
                    let a = 1.4 * k as f32;
                    let d = v3(sin(a), 0.0, -cos(a)) * 6800.0;
                    g.war.spawn(k, v3(p.x + d.x, 4300.0, p.z + d.z), a + PI, 1, if k == 0 { 1.4 } else { 0.7 }, p, true);
                }
                next(g);
                talk = 34;
            }
        }
        (3, 3) => {
            if foes == 0 && g.clock > 2.0 {
                next(g);
                talk = 35;
            }
        }
        (4, 0) => {
            if g.clock > 9.0 {
                // Fighters cover them, low over the roofs.
                for k in 0..if hard < 0.75 { 1 } else { 2 } {
                    g.war.spawn(k, km(2.6 + 0.5 * k as f32, 8.0, 900.0 + 120.0 * k as f32), PI + 0.6, 1, 0.0, p, false);
                    g.war.jets[k].low = 170.0;
                }
                next(g);
                talk = 42;
            }
        }
        (4, 1) => {
            if goals == 0 {
                next(g);
                talk = 43;
            }
        }
        (4, 2) => {
            // Cruise missiles, one after the other.
            let n = ((if hard < 0.25 { 3.0 } else if hard < 0.75 { 4.0 } else { 6.0f32 }) * (1.0 + 0.15 * (many - 1) as f32) + 0.5) as u32;
            if g.clock > 7.0 + 13.0 / (1.0 + 0.08 * (many - 1) as f32) * g.waves as f32 && g.waves < n {
                let k = g.waves;
                g.waves += 1;
                cruise(w, 20 + k as usize, k as i32);
                if k == 0 {
                    announce(w, 44);
                }
                return;
            }
            if g.waves == n && goals == 0 && g.clock > 10.0 {
                next(g);
                talk = 45;
                for k in 0..if hard < 0.75 { 2 } else { 3 } {
                    let a = 0.9 + 0.7 * k as f32;
                    g.war.spawn(k, v3(1500.0 + 6200.0 * sin(a), 900.0 + 90.0 * k as f32, 12000.0 - 6200.0 * cos(a)), a + PI, 1, if k == 0 { 0.9 + 0.4 * hard } else { 0.2 }, p, true);
                    g.war.jets[k].low = 150.0;
                }
            }
        }
        (4, 3) => {
            if foes == 0 && g.clock > 2.0 {
                next(g);
                talk = 46;
            }
        }
        (10, 0) => {
            if g.clock > 8.0 {
                for k in 0..if hard < 0.25 { 1 } else { 2 } {
                    g.war.spawn(k, km(-6.8 + 0.4 * k as f32, -12.6, 1700.0 + 120.0 * k as f32), -1.2, 1, 0.0, p, false);
                }
                next(g);
                talk = 102;
            }
        }
        (10, 1) => {
            if goals == 0 {
                next(g);
                g.war.sites[12].goal = true;
                if g.alive {
                    g.target = 112;
                }
                talk = 103;
            }
        }
        (10, 2) => {
            // In there only one thing matters.
            if g.target != 112 && g.war.sites[12].on && inside(&w.land, g.me.p).is_some() {
                g.target = 112;
                g.lock = 0.0;
            }
            if !g.war.sites[12].on {
                // The way out leads on through the other half.
                next(g);
                g.fuse = if hard < 0.25 { 26.0 } else if hard < 0.75 { 21.0 } else { 17.0 };
                talk = 104;
            }
        }
        (10, 3) => {
            g.fuse -= dt;
            g.boom_t -= dt;
            let q = inside(&w.land, g.me.p);
            // With others it goes on when all who live are out.
            let free = if shared { !g.war.crew.iter().any(|q| q.on && inside(&w.land, q.p).is_some()) } else { q.is_none() };
            if let (Some(q), true) = (q, g.boom_t < 0.0) {
                // Fire comes after the player.
                g.boom_t = 0.22;
                let (a, b) = (g.war.both(), g.war.rnd());
                let at = w.land.tube.point(v3(50.0 * a, 10.0 + 70.0 * b, -q.z)) - g.me.v.norm() * (130.0 + 90.0 * b);
                g.war.boom(at, ZERO, 1.6, false);
                g.shake = max(g.shake, 0.5);
            }
            if free {
                next(g);
                g.fuse = 0.0;
                let m = w.land.tube;
                for z in [30.0, -w.land.long - 30.0] {
                    g.war.boom(m.point(v3(0.0, 48.0, z)), -m.z * (if z > 0.0 { -60.0 } else { 60.0 }), 4.0, true);
                }
                for k in 0..if hard < 0.25 { 2 } else { 3 } {
                    g.war.spawn(k, km(-1.2 + 0.4 * k as f32, -5.2, 1500.0 + 130.0 * k as f32), -2.4, 1, if k == 0 { 0.7 + 0.4 * hard } else { 0.1 }, p, true);
                }
                talk = 105;
            } else if g.fuse <= 0.0 && q.is_some() {
                g.war.hurt = 1000.0;
            }
        }
        (10, 4) => {
            if foes == 0 && g.clock > 2.0 {
                next(g);
                talk = 106;
            }
        }
        (13, 0) => {
            if g.clock > 6.0 {
                let to = g.war.prey;
                raid(w, 20, 3, km(1.5, -16.5, 4700.0), v3(to.x, 4300.0, to.z));
                for k in 0..if hard < 0.25 { 2 } else { 3 } {
                    w.game.war.spawn(k, km(2.6 + 0.6 * k as f32, -9.0, 5000.0 + 120.0 * k as f32), PI - 0.3, 1, 0.0, p, false);
                }
                next(&mut w.game);
                announce(w, 132);
            }
            return;
        }
        (13, 1) => {
            if goals == 0 {
                next(g);
                talk = 133;
            }
        }
        (13, 2) => {
            if g.clock > 7.0 {
                let to = g.war.prey;
                raid(w, 20, if hard < 0.75 { 2 } else { 3 }, km(-17.0, 4.0, 4100.0), v3(to.x, 3900.0, to.z));
                for k in 0..if hard < 0.75 { 2 } else { 3 } {
                    w.game.war.spawn(4 + k, km(-9.5, 5.0 + 0.6 * k as f32, 4500.0 + 130.0 * k as f32), 1.9, 1, if k == 0 { 0.7 + 0.4 * hard } else { 0.1 }, p, true);
                }
                next(&mut w.game);
                announce(w, 134);
            }
            return;
        }
        (13, 3) => {
            if goals == 0 && foes == 0 {
                next(g);
                talk = 135;
            }
        }
        (14, 0) => {
            if g.clock > 8.0 {
                let f = g.war.sites[FORTRESS].p;
                for k in 0..if hard < 0.25 { 2 } else { 3 } {
                    g.war.spawn(k, f + v3(300.0 * k as f32 - 300.0, 260.0, 500.0), PI, 1, 0.1, f, false);
                }
                next(g);
                talk = 142;
            }
        }
        (14, 1) => {
            if goals <= 3 {
                let f = g.war.sites[FORTRESS].p;
                for k in 0..if hard < 0.75 { 2 } else { 3 } {
                    g.war.spawn(4 + k, f + v3(240.0 * k as f32 - 240.0, 180.0, 200.0), atan2(p.x - f.x, f.z - p.z), 1, if k == 0 { 0.7 + 0.4 * hard } else { 0.2 }, f, false);
                }
                next(g);
                talk = 143;
            }
        }
        (14, 2) => {
            if goals == 0 {
                g.war.sites[FORTRESS].goal = true;
                if g.alive {
                    g.target = 100 + FORTRESS as i32;
                }
                next(g);
                talk = 144;
            }
        }
        (14, 3) => {
            if !g.war.sites[FORTRESS].on {
                g.boom_t = 0.0;
                next(g);
                talk = 145;
            }
        }
        (14, 4) => {
            // It breaks apart for a while.
            g.boom_t -= dt;
            if g.boom_t < 0.0 && g.clock < 7.0 {
                g.boom_t = 0.16;
                let (a, b, c) = (g.war.both(), g.war.any(), g.war.rnd());
                let f = &g.war.sites[FORTRESS];
                let at = f.p + f.v * (g.clock * 0.7) - UP * (4.0 * g.clock * g.clock) + f.frame().x * (85.0 * a) + b * 12.0;
                g.war.boom(at, f.v * 0.6, 1.4 + 2.2 * c, false);
                g.shake = max(g.shake, 0.4);
            }
            if g.clock > 10.0 {
                g.ended = 1;
            }
        }
        (15, 0) => {
            if g.clock > 7.0 {
                for k in 0..if hard < 0.25 { 1 } else { 2 } {
                    g.war.spawn(k, km(2.0 + 0.5 * k as f32, 18.5, 900.0 + 120.0 * k as f32), 1.6, 1, 0.0, p, false);
                }
                next(g);
                talk = 152;
            }
        }
        (15, 1) => {
            // As long as a ship swims it sends one after the other.
            if g.waves < 4 + g.hard && g.clock > 20.0 + (50.0 - 12.0 * hard) * g.waves as f32 {
                let k = g.waves;
                g.waves += 1;
                let from = (0..3).map(|i| 1 + (i + k as usize) % 3).find(|i| g.war.sites[*i].on).map(|i| g.war.sites[i].p);
                if let Some(from) = from {
                    salvo(w, 22 + k as usize, from);
                    if k == 0 {
                        announce(w, 156);
                    }
                }
                return;
            }
            if goals == 0 {
                next(g);
                talk = 153;
            }
        }
        (15, 2) => {
            if g.clock > 6.0 {
                // Out of the rain comes what the others had only covered.
                let to = g.war.prey;
                let at = afloat(w, km(-3.2, 22.6, 0.0), 700.0);
                battleship(w, at, to);
                let g = &mut w.game;
                for k in 0..if hard < 0.75 { 2 } else { 3 } {
                    let a = 3.6 + 0.45 * k as f32;
                    g.war.spawn(k, v3(p.x + 7600.0 * sin(a), 1200.0 + 130.0 * k as f32, p.z - 7600.0 * cos(a)), a + PI, 1, if k == 0 { 0.7 + 0.4 * hard } else { 0.1 }, p, false);
                }
                next(g);
                announce(w, 154);
            }
            return;
        }
        (15, 3) => {
            if goals == 0 {
                g.war.sites[SHIP].goal = true;
                if g.alive {
                    g.target = 100 + SHIP as i32;
                }
                next(g);
                talk = 157;
            }
        }
        (15, 4) => {
            if !g.war.sites[SHIP].on {
                g.boom_t = 0.0;
                next(g);
                talk = 155;
            }
        }
        (15, 5) => {
            // Its magazines go one after the other.
            g.boom_t -= dt;
            if g.boom_t < 0.0 && g.clock < 6.5 {
                g.boom_t = 0.22;
                let (a, c) = (g.war.both(), g.war.rnd());
                let m = g.war.sites[SHIP].frame();
                let at = m.point(v3(9.0 * (c - 0.5), 24.0 + 20.0 * c, 170.0 * a));
                g.war.boom(at, UP * 14.0, 2.0 + 3.0 * c, true);
            }
            if g.clock > 10.0 {
                g.ended = 1;
            }
        }
        (16, 0) => {
            if g.clock > 8.0 {
                let q = g.war.sites[TRAIN].p;
                for k in 0..if hard < 0.25 { 1 } else { 2 } {
                    g.war.spawn(k, q + v3(300.0 * k as f32, 900.0, 500.0), atan2(p.x - q.x, q.z - p.z), 1, 0.0, q, false);
                }
                next(g);
                talk = 162;
            }
        }
        (16, 1) => {
            if goals <= 4 {
                let q = g.war.sites[TRAIN].p;
                for k in 0..if hard < 0.75 { 2 } else { 3 } {
                    let a = 2.0 + 0.4 * k as f32;
                    g.war.spawn(3 + k, v3(q.x + 6500.0 * sin(a), q.y + 1500.0 + 130.0 * k as f32, q.z - 6500.0 * cos(a)), a + PI, 1, if k == 0 { 0.7 + 0.4 * hard } else { 0.1 }, q, false);
                }
                next(g);
                talk = 163;
            }
        }
        (16, 2) => {
            if goals == 0 {
                next(g);
                talk = 165;
            }
        }
        (16, 3) => {
            if g.clock > 8.0 {
                g.ended = 1;
            }
        }
        (21..=25, 0) => {
            // With others it begins when most are up.
            let up = if shared {
                let (mut n, mut all) = (0, 0);
                for q in g.war.crew.iter().filter(|q| q.on) {
                    all += 1;
                    n += (!q.look.ground && q.p.y - height(&w.land, q.p.x, q.p.z) > 120.0) as u32;
                }
                n * 2 > all || g.clock > 60.0
            } else {
                !g.me.ground && (p.y - g.floor > 120.0 || g.clock > 60.0)
            };
            if up && g.clock > 4.0 {
                next(g);
                if !shared && !g.war.jets[JETS - 1].on {
                    // The wingmen were up already, and join.
                    let (b, h) = (g.me.b, g.me.heading());
                    for (k, s) in [(JETS - 1, 1.0f32), (JETS - 2, -1.0)] {
                        g.war.spawn(k, p + b.x * (180.0 * s) + b.z * 500.0 + UP * 260.0, h, 0, 0.3, p, false);
                    }
                }
                let n = w.plan[2] as usize;
                fighters(w, 0, n, 0.0);
                let id = w.game.mission * 10 + 2;
                announce(w, id);
            }
        }
        (21..=25, 1) => {
            let n = ((w.plan[12] * (1.0 + 0.15 * (many - 1) as f32) + 0.5) as u32).min(20);
            if g.waves < n {
                if g.clock > 3.0 + 15.0 / (1.0 + 0.08 * (many - 1) as f32) * g.waves as f32 {
                    let k = g.waves;
                    g.waves += 1;
                    incoming(w, 20 + k as usize, k);
                }
                return;
            }
            if goals == 0 && g.clock > 3.0 {
                next(g);
                let (id, late) = (g.mission * 10 + 3, w.plan[3] as usize);
                if late > 0 {
                    fighters(w, 3, late, if hard < 0.25 { 0.0 } else { 0.5 + 0.4 * hard });
                    announce(w, id);
                    keep(w);
                }
            }
        }
        (21..=25, 2) => {
            if foes == 0 && g.clock > 2.0 {
                next(g);
                let q = &w.land.chart.places[HOME];
                g.fuse = if q.long > 0.0 { 180.0 } else { 0.0 };
                talk = if q.long > 0.0 { 204 } else { 205 };
            }
        }
        (21..=25, 3) => {
            // Home, if there is one. Landing counts extra, and nobody has to.
            if g.fuse > 0.0 {
                g.fuse -= dt;
                if shared {
                    // Each gets his own points for it; it is over when all are down.
                    if g.war.crew.iter().all(|q| !q.on || q.look.ground && q.v.len() < 28.0) && g.war.crew.iter().any(|q| q.on) {
                        next(g);
                    } else if g.fuse <= 0.0 {
                        g.ended = 1;
                    }
                } else if home(&w.land, &g.me) {
                    g.war.score += 2000;
                    g.war.tell(event::HOME, p, 1.0);
                    next(g);
                    talk = 206;
                } else if g.fuse <= 0.0 {
                    g.ended = 1;
                }
            } else if g.clock > 6.0 {
                g.ended = 1;
            }
        }
        (21..=25, 4) => {
            g.fuse = 0.0;
            if g.clock > 4.0 {
                g.ended = 1;
            }
        }
        (10, 5) | (4, 4) | (1, 4) | (2, 3) | (3, 4) | (13, 4) => {
            if g.clock > 7.0 {
                g.ended = 1;
            }
        }
        _ => {}
    }
    if talk != 0 {
        announce(w, talk);
        if talk == 13 || talk == 23 || talk == 33 || talk == 43 || talk == 103 || talk == 133 || talk == 143 || talk == 153 || talk == 163 {
            keep(w);
        }
    }
}

/// What else there is in a mission: in which part it comes and when, what it is, from where to where, in kilometres, how
/// high and how fast, and what it takes.
fn extra(mission: u32) -> Option<(u32, f32, u32, (f32, f32), (f32, f32), f32, f32, f32)> {
    Some(match mission {
        1 => (1, 22.0, props::BOMBER, (-9.0, 3.0), (14.0, -5.0), 3500.0, 150.0, 180.0),
        2 => (1, 6.0, props::HELI, (-6.4, -10.2), (-2.2, -7.4), 420.0, 8.0, 40.0),
        3 => (1, 14.0, props::BOMBER, (3.0, 20.0), (7.0, -14.0), 4300.0, 160.0, 220.0),
        4 => (1, 35.0, props::HELI, (-2048.0 * 0.001, 10.4), (-2048.0 * 0.001, 13.9), 330.0, 8.0, 40.0),
        10 => (0, 7.0, props::HELI, (-12.6, -14.6), (-9.6, -12.8), 150.0, 8.0, 40.0),
        13 => (1, 30.0, props::BOMBER, (-8.0, 4.0), (16.0, 3.0), 5600.0, 170.0, 180.0),
        14 => (1, 12.0, props::BOMBER, (-14.0, 12.0), (13.0, -8.0), 5300.0, 160.0, 180.0),
        15 => (1, 25.0, props::SHIP, (12.6, 18.9), (12.6, 18.9), 0.0, 4.0, 160.0),
        16 => (1, 20.0, props::HELI, (-5.0, -8.0), (-1.5, -6.0), 420.0, 8.0, 40.0),
        21..=25 => (1, 24.0, props::BOMBER, (-9.0, 4.0), (10.0, -4.0), 1900.0, 150.0, 180.0),
        _ => return None,
    })
}
/// Brings it, sees what becomes of it, and sends somebody with a name after whoever has done it.
fn besides(w: &mut World, dt: f32) {
    let Some((phase, wait, kind, a, b, y, speed, hp)) = extra(w.game.mission) else { return };
    let mission = w.game.mission;
    if w.game.war.shared || w.game.ended != 0 {
        return;
    }
    if w.game.side == 0 {
        if w.game.phase != phase {
            return;
        }
        w.game.side_t += dt;
        if w.game.side_t < wait {
            return;
        }
        // Over a real place everything lies around its middle, or around what the mission is about.
        let at = w.game.war.train.0 + 3500.0;
        let mid = if mission == 16 { let q = w.game.war.along(at); v3(q.x + 3200.0, 0.0, q.z + 7000.0) } else if sortie(mission) { v3(w.plan[5], 0.0, w.plan[7]) } else if w.land.chart.real != 0 { if mission == 1 { km(6.0, -10.0, 0.0) } else { km(-7.0, -9.0, 0.0) } } else { ZERO };
        let (mut a, mut b) = (km(a.0, a.1, 0.0) + mid, km(b.0, b.1, 0.0) + mid);
        let mut most: f32 = 0.0;
        for k in 0..=24 {
            let q = mix3(a, b, k as f32 / 24.0);
            most = max(most, max(height(&w.land, q.x, q.z), if w.town.real { w.town.below(v3(q.x, 5000.0, q.z)) } else { 0.0 }));
        }
        let y = if sortie(mission) || w.land.chart.real != 0 { most + 1500.0 } else if kind == props::HELI { max(most + 90.0, y) } else { max(most + 400.0, y) };
        (a.y, b.y) = (y, y);
        if kind == props::BOMBER {
            bomber(w, EXTRA, a, b, speed, hp, false);
        } else {
            let d = if (b - a).len() > 1.0 { (b - a).norm() } else { v3(0.0, 0.0, -1.0) };
            site(w, EXTRA, a, atan2(d.x, -d.z), kind, hp, d * speed, false);
            let s = &mut w.game.war.sites[EXTRA];
            s.reload = 25.0;
            if kind == props::HELI {
                (s.p, s.ends) = (a, [a, b]);
            }
        }
        w.game.side = 1;
        w.game.side_t = 0.0;
        announce(w, 300 + mission);
        return;
    }
    let g = &mut w.game;
    if g.side == 1 && !g.war.sites[EXTRA].on {
        let p = g.war.sites[EXTRA].p;
        if g.war.sites[EXTRA].hp > 0.0 {
            g.side = 3;
            announce(w, 390);
            return;
        }
        g.side = 2;
        g.side_t = 7.0;
        // It is worth the trouble: whole again, or nearly, and with more to shoot.
        g.war.hurt = if g.alive { max(g.war.hurt - 60.0, 0.0) } else { g.war.hurt };
        (g.missiles, g.specials, g.flares) = (g.missiles + 12, g.specials + 4, g.flares + 10);
        g.war.score += 1500;
        g.war.tell(event::SIDE, p, 1.0);
        return;
    }
    if g.side == 2 && g.named == 0 && g.side_t > 0.0 {
        g.side_t -= dt;
        let busy = g.war.jets.iter().any(|j| j.on && j.side == 1) || g.war.sites.iter().any(|s| s.on && s.goal);
        if g.side_t <= 0.0 && busy && g.alive {
            let (p, d) = (g.me.p, g.me.v.flat_dir());
            let q = p + d * 7000.0 + v3(-d.z, 0.0, d.x) * 2600.0;
            let y = max(max(height(&w.land, q.x, q.z), 0.0) + 900.0, p.y + 200.0);
            let hard = g.war.hard;
            g.war.spawn(NAMED, v3(q.x, y, q.z), atan2(-d.x, d.z), 1, 0.55 + 0.25 * hard, p, false);
            g.war.jets[NAMED].named = true;
            g.war.jets[NAMED].reload = 7.0;
            g.named = 1;
            announce(w, 360 + mission);
        }
    }
    let g = &mut w.game;
    if g.named == 1 && !g.war.jets[NAMED].on {
        g.named = 2;
        let p = g.war.jets[NAMED].p;
        g.war.score += 2500;
        g.war.tell(event::NAMED, p, mission as f32);
        announce(w, 391);
    }
}

// ---------------------------------------------------------------- lessons
fn last_step(mission: u32) -> u32 {
    if mission == 11 { 10 } else { 6 }
}
/// Which way things are laid out for somebody who learns: ahead of him, and back to the middle when he has strayed.
fn way(g: &Game) -> V3 {
    let d = g.me.v.flat_dir();
    let home = km(-9.0, 18.8, 0.0) - g.me.p;
    let far = home.flat();
    (d * 1.0 + home.flat_dir() * smooth(5500.0, 9500.0, far) * 1.6).flat_dir()
}
/// The rings that are still to be flown through, from the one at hand on.
fn rings(w: &mut World) {
    let g = &mut w.game;
    let d = way(g);
    let side = v3(-d.z, 0.0, d.x);
    let low = max(g.me.p.y, 700.0);
    let mut q = v3(g.me.p.x, low, g.me.p.z);
    for k in 0..5usize {
        if k >= g.gate as usize {
            let (x, y) = [(0.0f32, 40.0f32), (330.0, 150.0), (-420.0, 40.0), (-240.0, -170.0), (0.0, 0.0)][k];
            q = q + d * (if k == g.gate as usize { 1700.0 } else { 1500.0 }) + side * x + UP * y;
            q.y = clamp(q.y, 500.0, 2600.0);
            g.gates[k] = q;
        }
    }
    g.ngates = 4;
}
/// Something that only flies ahead, to be shot at.
fn tame(w: &mut World, k: usize, far: f32, x: f32, hp: f32) {
    let g = &mut w.game;
    let d = way(g);
    let p = g.me.p + d * far + v3(-d.z, 0.0, d.x) * x + UP * 60.0;
    let p = v3(p.x, clamp(p.y, 600.0, 4000.0), p.z);
    g.war.spawn(k, p, atan2(d.x, -d.z), 1, 0.0, p + d * 60_000.0, true);
    let j = &mut g.war.jets[k];
    (j.tame, j.hp, j.full, j.flares, j.gun) = (true, hp, hp, 0, 1e9);
    j.v = d * 170.0;
}
/// A step of a lesson begins.
fn lesson(w: &mut World, step: u32) {
    let g = &mut w.game;
    (g.phase, g.clock, g.done, g.ngates, g.gate) = (step, 0.0, 0.0, 0, 0);
    g.asked = if g.mission == 11 { [0.0f32, 4.0, 1.0, 1.0, 1.5, 0.8, 2.0, 1.0, 1.0, 1.0, 0.0][step.min(10) as usize] } else { [0.0f32, 1.0, 1.0, 5.0, 1.0, 1.0, 0.0][step.min(6) as usize] };
    for j in g.war.jets.iter_mut() {
        j.on = false;
    }
    for s in g.war.sites.iter_mut() {
        s.on = false;
    }
    let mission = g.mission;
    if mission == 11 {
        match step {
            1 => rings(w),
            6 => {
                tame(w, 0, 2500.0, 130.0, 60.0);
                tame(w, 1, 2900.0, -170.0, 60.0);
            }
            7 => tame(w, 0, 850.0, 0.0, 42.0),
            9 => {
                // A target on the water ahead, or on land where there is none.
                let d = way(&w.game);
                let mut at = w.game.me.p + d * 5200.0;
                for k in 0..16 {
                    let a = 0.4 * (k / 2) as f32 * if k & 1 == 0 { 1.0 } else { -1.0 };
                    let q = w.game.me.p + (d * cos(a) + v3(-d.z, 0.0, d.x) * sin(a)) * 5200.0;
                    if height(&w.land, q.x, q.z) < -15.0 {
                        at = q;
                        break;
                    }
                }
                let sea = height(&w.land, at.x, at.z) < -1.0;
                site(w, 1, at, 0.7, if sea { props::SHIP } else { props::DEPOT }, 90.0, ZERO, true);
                w.game.war.sites[1].reload = 1e9;
            }
            _ => {}
        }
    } else if step == 3 {
        // Down a slope of three degrees.
        let q = w.land.chart.places[HOME];
        let edge = -q.long * 1000.0;
        for (k, d) in [4400.0f32, 3200.0, 2150.0, 1250.0, 520.0].iter().enumerate() {
            w.game.gates[k] = on(&q, edge - d, 0.0) + UP * (14.0 + 0.054 * d);
        }
        w.game.gates[5] = on(&q, edge + 200.0, 0.0) + UP * 6.0;
        w.game.ngates = 5;
    }
    say(w, mission * 10 + if step >= last_step(mission) { 9 } else { step.min(8) });
}
fn learn(w: &mut World, dt: f32) {
    let World { game: g, land, .. } = w;
    let last = last_step(g.mission);
    // Nobody is hurt here, and nothing runs out.
    g.war.hurt = if g.alive { 0.0 } else { g.war.hurt };
    (g.missiles, g.ammo, g.flares) = (g.missiles.max(20), g.ammo.max(900), g.flares.max(10));
    if !g.alive {
        if g.clock > 2.4 {
            let step = if g.mission == 12 { 1 } else { g.phase };
            let spare = g.spare;
            g.after_at = g.begin.0;
            return_(w);
            let g = &mut w.game;
            g.spare = spare;
            g.me.place(g.begin.0, g.begin.1, if g.mission == 12 { 165.0 } else { 235.0 });
            g.war.seen(g.me.p, g.me.v, g.me.b);
            (g.was_b, g.was_p) = (g.me.b, g.me.p);
            lesson(w, step);
        }
        return;
    }
    let c = &g.me;
    let mut full = false;
    let ring = |g: &Game, wide: f32| {
        // Through it, past it, or not there yet.
        let k = g.gate as usize;
        let d = if k == 0 { (g.gates[1] - g.gates[0]).norm() } else { (g.gates[k] - g.gates[k - 1]).norm() };
        let (a, b) = ((g.was_p - g.gates[k]).dot(d), (g.me.p - g.gates[k]).dot(d));
        if b >= 0.0 && a < 0.0 {
            let q = g.was_p + (g.me.p - g.was_p) * (a / (a - b)) - g.gates[k];
            if q.len() < wide { 1 } else { 2 }
        } else if b > 260.0 {
            2
        } else {
            0
        }
    };
    match (g.mission, g.phase) {
        (11, 0) | (12, 0) => full = g.clock > 3.0,
        (11, 1) => {
            let r = ring(g, 75.0);
            if r == 1 {
                g.gate += 1;
                g.done += 1.0;
                let p = g.me.p;
                g.war.tell(event::GATE, p, g.done);
            } else if r == 2 {
                rings(w);
                return;
            }
        }
        (11, 2) => g.done = clamp((c.speed - 235.0) / 57.0, 0.0, 1.0),
        (11, 3) => g.done = clamp((285.0 - c.speed) / 104.0, 0.0, 1.0),
        (11, 4) => g.done += if abs(c.pedal) > 0.4 { dt } else { 0.0 },
        (11, 5) => g.done += if c.sharp > 0.5 && c.load > 5.5 { dt } else { 0.0 },
        (11, 6) | (11, 7) => {
            let n = if g.phase == 6 { 2 } else { 1 };
            let up = g.war.jets[..n].iter().filter(|j| j.on).count();
            g.done = (n - up) as f32;
            // Whoever has lost them gets new ones.
            let lost = g.war.jets[..n].iter().any(|j| j.on && ((j.p - g.me.p).len() > 7500.0 || g.clock > 6.0 && (j.p - g.me.p).dot(g.me.v) < 0.0 && (j.p - g.me.p).len() > 1500.0));
            if lost {
                let (step, was) = (g.phase, g.done);
                let _ = was;
                for k in 0..n {
                    if w.game.war.jets[k].on {
                        tame(w, k, if step == 6 { 2500.0 } else { 850.0 }, if step == 6 { 130.0 - 300.0 * k as f32 } else { 0.0 }, if step == 6 { 60.0 } else { 42.0 });
                    }
                }
                return;
            }
        }
        (11, 8) => {
            let me = g.war.myself();
            let hot = g.war.shots.iter().any(|s| s.on && s.target == me && !s.lost);
            if hot && g.war.crew[g.war.own].flare > 0.0 {
                g.done = 1.0;
                for s in g.war.shots.iter_mut() {
                    s.lost = true;
                }
            } else if !hot && g.clock > 3.0 {
                // From behind, so that there is time to hear it come.
                g.clock = -3.0;
                let d = g.me.v.flat_dir();
                let p = g.me.p - d * 3300.0 + v3(-d.z, 0.0, d.x) * 700.0 + UP * 150.0;
                let b = M34::facing(g.me.p - p, UP);
                g.war.launch(JETS as i32 - 5, p, &b, (g.me.p - p).norm() * 330.0, me, 0);
            }
        }
        (11, 9) => {
            g.done = (!g.war.sites[1].on) as i32 as f32;
            if g.war.sites[1].on && (g.war.sites[1].p - g.me.p).flat() > 9500.0 {
                lesson(w, 9);
                return;
            }
        }
        (12, 1) => g.done = clamp((165.0 - c.speed) / 62.0, 0.0, 1.0),
        (12, 2) => g.done = c.gear,
        (12, 3) => {
            let r = ring(g, 150.0);
            if r != 0 {
                g.gate += 1;
                g.done += 1.0;
                let p = g.me.p;
                g.war.tell(if r == 1 { event::GATE } else { event::PAST }, p, g.done);
            }
            full = c.ground;
        }
        (12, 4) => g.done = c.ground as i32 as f32,
        (12, 5) => g.done = if c.ground { clamp((90.0 - c.speed) / 62.0, 0.0, 1.0) } else { 0.0 },
        _ => {
            if g.clock > 5.0 {
                g.ended = 1;
            }
            return;
        }
    }
    if g.mission == 12 && g.phase < 6 {
        // Past the end of the runway, or far beside it: once more.
        let q = &land.chart.places[HOME];
        let d = g.me.p - on(q, 0.0, 0.0);
        let along = d.x * sin(q.turn) - d.z * cos(q.turn);
        if along > q.long * 1000.0 + 200.0 && !(g.me.ground && g.me.speed < 60.0) || abs(d.x * cos(q.turn) + d.z * sin(q.turn)) > 3500.0 {
            let (p, h) = g.begin;
            g.me.place(p, h, 165.0);
            (g.was_b, g.was_p, g.reset) = (g.me.b, g.me.p, true);
            (g.trails, g.contrails) = ([-1, -1], [-1, -1]);
            lesson(w, 1);
            say(w, 128);
            return;
        }
    }
    if full || g.asked > 0.0 && g.done >= g.asked - 0.01 {
        let (p, next) = (g.me.p, (g.phase + 1).min(last));
        if g.phase > 0 {
            g.war.tell(event::STEP, p, g.phase as f32);
        }
        lesson(w, next);
    }
}

/// Whether an aircraft stands on one of the runways.
fn home(land: &land::Land, c: &Craft) -> bool {
    c.ground && c.speed < 28.0 && land.chart.places.iter().any(|q| {
        let d = c.p - on(q, 0.0, 0.0);
        q.long > 0.0 && abs(d.x * sin(q.turn) - d.z * cos(q.turn)) < q.long * 1000.0 + 150.0 && abs(d.x * cos(q.turn) + d.z * sin(q.turn)) < 60.0
    })
}
/// What goes on for each player by himself when several fly together.
fn together(w: &mut World, dt: f32) {
    let g = &mut w.game;
    if !g.alive {
        g.away += dt;
        if g.away > 5.0 && g.spare > 0 && g.ended == 0 {
            return_(w);
        }
        return;
    }
    if sortie(g.mission) && g.phase == 3 && !g.landed && home(&w.land, &g.me) {
        g.landed = true;
        g.war.score += 2000;
        let p = g.me.p;
        g.war.tell(event::HOME, p, 1.0);
        say(w, 206);
        return;
    }
    if g.war.chief {
        return;
    }
    if g.fuse > 0.0 {
        g.fuse -= dt;
    }
    if g.mission == 10 && g.phase >= 2 {
        g.war.sites[12].goal = true;
        let q = inside(&w.land, g.me.p);
        if g.phase == 2 && g.target != 112 && g.war.sites[12].on && q.is_some() {
            g.target = 112;
            g.lock = 0.0;
        }
        g.boom_t -= dt;
        if let (Some(q), true) = (q, g.phase == 3 && g.boom_t < 0.0) {
            g.boom_t = 0.22;
            let (a, b) = (g.war.both(), g.war.rnd());
            let at = w.land.tube.point(v3(50.0 * a, 10.0 + 70.0 * b, -q.z)) - g.me.v.norm() * (130.0 + 90.0 * b);
            g.war.boom(at, ZERO, 1.6, false);
            g.shake = max(g.shake, 0.5);
        }
        if q.is_some() && g.phase == 3 && g.fuse <= 0.0 {
            g.war.hurt = 1000.0;
        }
    }
}

/// Half the length of the hall in the tunnel, and a little more.
fn spots_hall() -> f32 {
    HALL - 20.0
}
/// How hard it can pull, in metres a second squared.
fn turn_g(press: f32) -> f32 {
    min(press * 0.0032, 52.0)
}
pub fn step(w: &mut World, real: f32) {
    w.net.pass(real);
    let real = min(real, 0.1);
    w.live.dt = real;
    let shared = w.game.war.shared;
    // Others do not wait.
    if w.game.paused && !shared {
        return;
    }
    behind(w);
    let g = &mut w.game;
    let slow = if shared { 1.0 } else if g.view == view::AFTER { 0.30 } else if g.view == view::SHOT && g.follow >= 0 && g.war.shots[g.follow as usize].near < 420.0 { 0.42 } else { 1.0 };
    g.pace = ease(g.pace, slow, 9.0, real);
    let dt = real * g.pace;
    w.live.time += dt;
    g.title += dt;
    // What is pressed only for a moment between two steps counts for the next one.
    for (t, k) in g.tap.iter_mut().zip([key::FIRE, key::GUN, key::FLARE]) {
        *t = max(*t, g.input[k]);
    }
    g.rest += dt;
    while w.game.rest > TICK * 0.999 {
        if shared {
            net::follow(w);
        }
        tick(w, TICK);
        if shared {
            net::gather(w);
        }
        w.game.rest = max(w.game.rest - TICK, 0.0);
    }
    if shared {
        net::follow(w);
        net::send(w, real);
    }
    ahead(w);
    crate::scene::cameras(w, real, dt);
}
fn tick(w: &mut World, dt: f32) {
    let g = &mut w.game;
    g.hand = g.input;
    for (t, k) in g.tap.iter_mut().zip([key::FIRE, key::GUN, key::FLARE]) {
        g.hand[k] = max(g.hand[k], *t);
        *t = 0.0;
    }
    if g.paused {
        // It flies on level by itself.
        let help = g.input[key::HELP];
        g.hand = [0.0; 64];
        (g.hand[key::HELP], g.hand[key::LEVEL]) = (help, 1.0);
    }
    let i = g.hand;
    let help = i[key::HELP] > 0.5;
    // Stick and lever.
    {
        let c = &mut g.me;
        c.pull = i[key::PULL];
        c.bank = i[key::BANK];
        c.pedal = i[key::PEDAL];
        c.throttle = clamp(c.throttle + i[key::POWER] * dt * 0.75, 0.0, 1.0);
        c.brake_on = i[key::BRAKE] > 0.5;
        // Power and brake at once make a high-g turn. Where it gets too slow for one, the nose comes round alone.
        let tight = if i[key::LOOSE] > 0.5 && !c.ground { 1.0 } else { 0.0 };
        c.sharp = ease(c.sharp, tight, 6.0, dt);
        c.loose = ease(c.loose, tight * smooth(180.0, 140.0, c.speed), 5.0, dt);
        if g.view == view::TITLE {
            c.throttle = 0.62;
            let t = g.title;
            c.pull = 0.03 + 0.05 * sin(t * 0.31);
            c.bank = clamp((0.30 * sin(t * 0.21) - atan2(-c.b.x.y, c.b.y.y)) * 0.6, -0.3, 0.3);
            let ahead = c.p + c.v * 7.0;
            let low = min(c.p.y, ahead.y) - max(height(&w.land, ahead.x, ahead.z), height(&w.land, c.p.x, c.p.z));
            c.pull += clamp((1300.0 - low) * 0.0012, -0.05, 0.4);
        } else if i[key::LEVEL] > 0.5 && !c.ground {
            // Back to level flight, from wherever it is. Straight up or down it first comes over.
            let bank = atan2(-c.b.x.y, c.b.y.y);
            let climb = asin(clamp(c.v.y / max(c.speed, 1.0), -1.0, 1.0));
            let up = cos(bank);
            (c.bank, c.pull) = if abs(c.b.z.y) > 0.92 {
                (0.0, 0.6)
            } else if up > 0.10 {
                (clamp(-bank * 0.85, -0.85, 0.85), clamp((1.0 / max(up, 0.21) - up) / 8.0 - climb * 1.4, -0.6, 0.8))
            } else {
                (clamp(-bank * 0.85, -0.85, 0.85), 0.0)
            };
            c.pedal = 0.0;
        } else if i[key::EASY] > 0.5 && !c.ground {
            // The stick says how far to bank instead of how fast to roll. The turn holds its height, and wings
            // come level when the stick is let go. A loop, or a nose far up or down, is left alone.
            let bank = atan2(-c.b.x.y, c.b.y.y);
            let side = c.bank;
            let looping = smooth(0.40, 0.75, abs(c.pull)) * smooth(0.40, 0.15, abs(side));
            let k = (1.0 - looping) * smooth(0.94, 0.80, abs(c.b.z.y));
            let mut miss = side * (1.95 - 0.59 * abs(side)) + c.pedal * 0.16 - bank;
            if miss > PI {
                miss -= TAU;
            } else if miss < -PI {
                miss += TAU;
            }
            c.bank = mix(side, clamp(miss * 0.85, -0.85, 0.85), k);
            let up = cos(bank);
            if up > 0.10 {
                let more = (1.0 / max(up, 0.21) - up) / 8.0;
                c.pull = clamp(c.pull + more * k * smooth(-0.45, 0.0, c.pull), -1.0, 1.0);
            }
        } else if help && !c.ground && abs(c.bank) < 0.02 && c.pull.abs() < 0.05 {
            // Wings that are nearly level come level by themselves.
            let bank = atan2(-c.b.x.y, c.b.y.y);
            if abs(bank) < 0.42 && c.b.y.y > 0.0 {
                // With a pedal down they lean a little into the turn.
                c.bank = clamp((c.pedal * 0.16 - bank) * 0.55, -0.12, 0.12);
            }
        }
        // The last moment in which it can still miss the ground, a house or a wall of rock: then the computer takes the
        // best way out. As long as there is another one, it lets the pilot have his way.
        // Down in the gorge there is no way out but the one ahead, so there it only keeps off the walls.
        // Just off the runway and slow, help keeps the nose from rising until the wings let go.
        if help && c.gear_down && !c.ground && g.view != view::TITLE && c.speed < c.slowest * 1.5 && c.b.y.y > 0.5 {
            c.pull = min(c.pull, (0.20 + c.b.z.y) * 3.0);
        }
        if help && g.mission != 6 && g.view != view::TITLE && g.alive && !c.ground && !c.gear_down {
            let bank = atan2(-c.b.x.y, c.b.y.y);
            let land = &w.land;
            let over = |p: V3| p.y - under(land, p);
            let room = clamp(over(c.p) * 0.5, 1.0, 12.0);
            // Whoever aims at a mouth of the tunnel wants to go in.
            let tube = &land.tube;
            let way = c.v.norm();
            let mut enters = inside(land, c.p).is_some();
            for (z, s) in [(0.0f32, 1.0f32), (-land.long, -1.0)] {
                let to = tube.point(v3(0.0, 0.5 * TUBE_H, z)) - c.p;
                let d = to.len();
                enters |= d < 3000.0 && (tube.z * s).dot(to) < 0.0 && way.dot(to) > d * 0.975;
            }
            // When the path as it is flown now runs into something.
            let up = c.b.y * (c.load * G) - UP * G;
            let mut far = 1e9;
            if !enters {
                far = w.town.meets(c.p, c.v, up, 5.0, 8.0);
                for k in 1..37 {
                    let t = 0.15 * k as f32;
                    if t < far && over(c.p + c.v * t + up * (0.5 * t * t)) < room {
                        far = t;
                    }
                }
            }
            let mut wall = false;
            if far < 1e8 {
                let sp = c.spec();
                let strong = min(c.press * 0.0032 * c.light() * min(sp.angle / 0.46, 1.0) * (1.0 - 0.18 * c.sweep), min(62.0, sp.load * 7.3));
                // Whoever rolls slowly has to begin sooner.
                let slow = clamp(4.1 / sp.roll, 1.0, 1.6);
                let keep = if g.saving > 0.0 { g.dodge } else { ZERO };
                let t = if g.saving > 0.0 { 0.55 } else { 0.25 };
                // It goes on rolling as it does now.
                let roll = clamp(-c.w.z * t, -1.2, 1.2);
                let lift = c.b.y * cos(roll) + c.b.x * sin(roll);
                let low = |q: V3| under(land, q) + room;
                let later = w.town.way_out(c.p + c.v * t + up * (0.5 * t * t), c.v + up * t, lift, strong, low, keep, 1.0).1;
                if far < 0.8 * slow || later < slow {
                    // Where no way is safe, as deep in a gorge, the pilot's own may be the best.
                    let q = w.town.way_out(c.p, c.v, c.b.y, strong, low, keep, 0.0);
                    if q.2 > far + 0.3 {
                        g.dodge = q.0;
                        g.force = 1.0;
                        wall = true;
                    }
                }
            }
            if let (false, Some(out)) = (enters || wall, g.war.giant(c.p, c.v, up)) {
                (g.dodge, g.force, wall) = (out, 1.0, true);
            }
            // Slower is tighter.
            g.slowed = g.saving > 0.0 && far < 1e8 && c.speed > 200.0;
            if g.slowed {
                c.brake_on = true;
            }
            g.saving = if wall { 0.55 } else { max(g.saving - dt, 0.0) };
            if g.saving > 0.0 {
                let right = (-c.b.z).cross(UP).norm();
                let off = turn(bank, atan2(g.dodge.dot(right), g.dodge.y));
                c.bank = clamp(off * 1.7, -1.0, 1.0);
                c.pull = g.force * mix(0.08, 1.0, smooth(1.0, 0.45, abs(off)));
                c.pedal = 0.0;
                // Out of the way comes before turning on the spot.
                c.loose = 0.0;
            }
        } else {
            g.saving = 0.0;
        }
    }
    if g.alive {
        g.was_b = g.me.b;
        g.was_p = g.me.p;
        let n = ((dt * 240.0).ceil() as i32).clamp(1, 30);
        let h = dt / n as f32;
        for _ in 0..n {
            let p = g.me.p;
            let floor = w.town.stand(&w.land, p);
            g.floor = floor;
            // Gusts, stronger near the ground and in clouds.
            let t = g.me.time;
            let rough = (1.0 + 0.55 * g.sky as f32) * 0.5 + 1.9 * exp_neg(max(p.y - floor, 0.0) / 500.0) + if p.y > 1700.0 && p.y < 4000.0 { 0.9 } else { 0.0 };
            let q = (p.x + p.z) * 0.004;
            let gust = v3(sin(q * 1.7 + t * 1.1), 1.3 * sin(q * 2.3 + t * 1.9 + 1.0) + 0.7 * sin(q * 7.0 + t * 5.0), cos(q * 1.3 + t * 0.9)) * rough;
            let wind = g.war.wind + if g.me.ground { ZERO } else { gust };
            let lever = g.me.throttle;
            if g.slowed && g.saving > 0.0 {
                g.me.throttle = min(lever, 0.35);
            }
            g.me.step(h, wind, floor, true);
            g.me.throttle = lever;
        }
        // The carrier's wires catch what comes down, and its catapult throws what wants to leave.
        if g.me.ground && !w.town.real && spots::deck(g.me.p).is_some() {
            let go = -spots::carrier().z;
            let (v, along) = (g.me.v.len(), -g.me.b.z.dot(go));
            if g.me.throttle > 0.9 && along > 0.94 {
                g.me.v = g.me.v + go * (34.0 * dt);
            } else if g.me.throttle < 0.85 && v > 0.5 && along > 0.5 {
                g.me.v = g.me.v * (1.0 - min(34.0 * dt / v, 1.0));
            }
        }
        if help && g.mission == 6 && !g.me.ground {
            let right = g.me.v.cross(UP).norm();
            let mut push = ZERO;
            for (t, much) in [(0.45f32, 1.0f32), (0.95, 1.0), (1.45, 0.7)] {
                let p = g.me.p + g.me.v * t;
                for side in [-1.0f32, 1.0] {
                    for d in [26.0f32, 60.0] {
                        let q = p + right * (side * d);
                        let rise = under(&w.land, q) + 6.0 - q.y;
                        push = push - right * (side * much * clamp(rise * 0.5, 0.0, 48.0));
                    }
                }
                let low = p.y - under(&w.land, p);
                push = push + UP * (much * clamp((30.0 - low) * 1.4, 0.0, 34.0));
            }
            let l = push.len();
            let speed = g.me.v.len();
            if l > 0.1 {
                let push = push * (min(l, 85.0) / l);
                g.me.v = (g.me.v + push * dt).norm() * speed;
            }
        }
        // In the tunnel the help keeps off the walls, and finds the way past what stands there.
        if let (true, Some(q)) = (help, inside(&w.land, g.me.p + g.me.v * 0.5)) {
            let (s, l) = (q.z, w.land.long);
            // The way out of the hall is no wider than the way in, so it lines up in time.
            let hall = abs(s - 0.5 * l) < spots_hall() && s < 0.5 * l + 30.0;
            let near = |t: f32| s > l * t - 420.0 && s < l * t + 60.0 || s < l * t + 420.0 && s > l * t - 60.0;
            // How near the wings may come to a wall: as far as they reach, and some more.
            let room = plan(g.me.kind).tip.0 + 9.0;
            let (mut x0, mut x1, mut y0, mut y1) = if hall { (-86.0, 86.0, 18.0, 146.0) } else { (-TUBE_W + room, TUBE_W - room, 14.0, TUBE_H - 16.0) };
            for (t, a, b, c, e) in BARS {
                if hall || !near(t) {
                    continue;
                }
                if c - a > 100.0 {
                    // Over it, or under it.
                    if b > 0.0 { y1 = min(y1, b - 12.0) } else { y0 = max(y0, e + 11.0) }
                } else if a < -20.0 {
                    x0 = max(x0, c + room);
                } else if c > 20.0 {
                    x1 = min(x1, a - room);
                } else if q.x < 0.0 {
                    x1 = min(x1, a - room);
                } else {
                    x0 = max(x0, c + room);
                }
            }
            // Around what burns in the middle.
            if hall && g.war.sites[12].on && abs(s - 0.5 * l) < 200.0 {
                (x0, x1) = if q.x < 0.0 { (-86.0, -42.0) } else { (42.0, 86.0) };
            }
            let t = &w.land.tube;
            let v = t.back(g.me.v);
            let pull = |x: f32, a: f32, b: f32, v: f32| clamp((clamp(x, a, b) - x) * 7.0 - if x < a || x > b { v * 1.6 } else { 0.0 }, -62.0, 62.0);
            let a = t.x * pull(q.x, x0, x1, v.x) + t.y * pull(q.y, y0, y1, v.y);
            let speed = g.me.v.len();
            g.me.v = (g.me.v + a * dt).norm() * speed;
        }
        let low = g.me.p.y - g.floor;
        let c = &g.me;
        // Wings, nose or belly in the ground.
        let mut touch = low < 1.0;
        let own = plan(c.kind);
        let cg = own.balance();
        let (tip, z0, z1) = (own.wing_tip(c.sweep), own.wide[0].0, own.pipe.2);
        let left = v3(-tip.x, tip.y, tip.z);
        for q in [tip, left, v3(0.0, -0.4, z0 + 0.25), v3(0.0, -0.8, z1 - 0.35)] {
            let e = c.p + c.b.dir(q - cg);
            touch |= e.y < w.town.stand(&w.land, e) - 0.4;
        }
        // A house, a bridge or a mast; or one of the giants in the air.
        let mut wall = g.war.sites.iter().any(|s| s.kind >= props::BOMBER && s.holds(c.p));
        let fin = v3(own.fx + own.fhigh * sin(own.lean), own.fy + own.fhigh * cos(own.lean) - 0.6, own.ftip.1);
        for q in [v3(0.0, 0.0, z0 - 0.75), v3(0.0, 0.0, -3.0), v3(0.0, 0.0, z1 - 2.3), tip, left, tip * 0.5, left * 0.5, fin, v3(-fin.x, fin.y, fin.z)] {
            wall |= w.town.hits(c.p + c.b.dir(q - cg), 0.2);
        }
        wall &= g.view != view::TITLE;
        // Under a bridge and out on the other side.
        let k = (c.p.x / (8.0 * town::BLOCK_M)).round();
        let line = k * 8.0 * town::BLOCK_M;
        if (g.was_p.x - line) * (c.p.x - line) < 0.0 && !w.town.real && town::bridge(k as i32 * 8) && town::shore(c.p.x, c.p.z) < 0.0 && c.p.y < town::DECK - 3.0 && !wall {
            g.war.score += 500;
            let p = c.p;
            g.war.tell(event::UNDER, p, 1.0);
        }
        if wall {
            let p = c.p;
            g.war.strike(p, 2.6);
        }
        let touch = touch || wall;
        if touch && (!c.ground || c.v.y < -9.0 || low < 0.6 || wall) || g.war.hurt >= 100.0 {
            g.alive = false;
            g.hp = 0.0;
            if !g.war.shared {
                g.clock = 0.0;
            }
            let (b, p, v) = (g.me.b, g.me.p, g.me.v);
            g.war.wreck(0, g.me.kind, &b, p, if touch { v * 0.25 } else { v });
            if touch {
                g.war.boom(p, ZERO, 2.4, true);
            }
            let own = g.war.own;
            g.war.crew[own].on = false;
            g.war.post(Word { p, v, ..War::note(word::DOWN, own as i32, 0) });
            g.view = view::LOST;
            g.after_at = p;
            g.after = 0.0;
            for t in g.trails.iter().chain(g.contrails.iter()) {
                if *t >= 0 {
                    g.war.trails[*t as usize].fed = false;
                }
            }
            say(w, 5);
        }
    }
    let g = &mut w.game;
    g.hp = clamp(100.0 - g.war.hurt, 0.0, 100.0);
    g.war.seen(g.me.p, g.me.v, g.me.b);
    if g.war.shared {
        let c = &g.me;
        let own = g.war.own;
        g.war.crew[own].look = Look { load: c.load, pull: c.pull, bank: c.bank, pedal: c.pedal, core: c.core, burn: c.burn, gear: c.gear, brake: c.brake, sweep: c.sweep, hp: g.hp, target: g.target, kills: g.war.kills + g.war.ground_kills, score: g.war.score, ground: c.ground, firing: i[key::GUN] > 0.5 && g.barrel > 0.6 && g.ammo > 0 && g.alive, out: !g.alive && g.spare <= 0 };
    }
    g.war.mark = g.target;
    if g.view != view::TITLE {
        weapons(w, dt);
    }
    let g = &mut w.game;
    // Tip vortices and trails of ice.
    if g.alive {
        let wet = smooth(6000.0, 2500.0, g.me.p.y);
        let hard = smooth(3.6, 6.8, abs(g.me.load)) * wet;
        let high = smooth(6800.0, 7600.0, g.me.p.y);
        let own = plan(g.me.kind);
        let cg = own.balance();
        let tip = own.wing_tip(g.me.sweep);
        for (n, s) in [1.0f32, -1.0].iter().enumerate() {
            if hard > 0.02 {
                if g.trails[n] < 0 {
                    g.trails[n] = g.war.trail(2, 5.0, 1.7, 0.07, 0.30, v3(0.92, 0.94, 0.97), 0.50);
                }
                let p = g.me.p + g.me.b.dir(v3(tip.x * s, tip.y, tip.z) - cg);
                let t = g.trails[n];
                g.war.feed(t, p, hard);
            } else if g.trails[n] >= 0 {
                g.war.trails[g.trails[n] as usize].fed = false;
                g.trails[n] = -1;
            }
            if high > 0.02 {
                if g.contrails[n] < 0 {
                    g.contrails[n] = g.war.trail(3, 26.0, 9.0, 0.7, 0.55, v3(0.95, 0.96, 0.98), 0.75);
                }
                let p = g.me.p + g.me.b.dir(v3(max(own.pipe.0, 0.4) * s, own.pipe.1, own.pipe.2 + 18.65) - cg);
                let t = g.contrails[n];
                g.war.feed(t, p, high);
            } else if g.contrails[n] >= 0 {
                g.war.trails[g.contrails[n] as usize].fed = false;
                g.contrails[n] = -1;
            }
        }
    }
    let n = ((dt * 90.0).ceil() as i32).clamp(1, 9);
    for _ in 0..n {
        let World { game, land, town, .. } = w;
        game.war.step(dt / n as f32, land, town);
    }
    // Is anything after us?
    let g = &mut w.game;
    let mut near = 1e9;
    let me = g.war.myself();
    for s in &g.war.shots {
        if s.on && !s.lost && s.target == me {
            near = min(near, (s.p - g.me.p).len());
        }
    }
    g.warn = near;
    world_goes_on(w, dt);
    let g = &mut w.game;
    if g.view != view::TITLE {
        if g.ngates > 0 && !teaches(g.mission) {
            fly_course(w, dt);
        }
        if (w.game.mission == 0 || w.game.mission == 5) && w.game.alive {
            explore(w);
        }
        script(w, dt);
        besides(w, dt);
        if w.game.war.chief {
            reinforce(w);
        }
    }
}
pub fn draw(w: &mut World) {
    crate::scene::place(w);
}

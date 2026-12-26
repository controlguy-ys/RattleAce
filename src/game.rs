//! The player's side of it: his aircraft and weapons, the cameras, and how a mission goes.

use crate::World;
use crate::fly::*;
use crate::gpu::*;
use crate::land::height;
use crate::math::*;
use crate::places::*;
use crate::props;
use crate::town;
use crate::war::*;

/// What the page writes: see `I` in web/v6/input.js for the order.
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
    /// Those that the player goes through, one after the other.
    pub const OWN: [u32; 10] = [CHASE, AWAY, PIT, NOSE, FIN, WING, FRONT, FOE, PASS, ORBIT];
    /// Whether the player chose it, so not that of a missile or of the end.
    pub fn own(v: u32) -> bool {
        v < 4 || v >= 8
    }
}
pub const REPORT: usize = 1024;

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
    /// Whether the mission can go on from half way.
    pub halfway: bool,
}

fn km(x: f32, z: f32, y: f32) -> V3 {
    v3(x * 1000.0, y, z * 1000.0)
}
/// A place in the frame of an airfield: `a` metres along its runway and `b` across.
fn on(q: &Place, a: f32, b: f32) -> V3 {
    let (s, c) = (sin(q.turn), cos(q.turn));
    v3(q.x * 1000.0 + a * s + b * c, q.high, q.z * 1000.0 - a * c + b * s)
}

fn site(w: &mut World, k: usize, p: V3, yaw: f32, kind: u32, hp: f32, v: V3, goal: bool) {
    let y = if kind == props::SHIP { 0.0 } else { height(&w.land, p.x, p.z) };
    w.game.war.sites[k] = Site { on: true, p: v3(p.x, y, p.z), yaw, kind, hp, full: hp, v, reload: 5.0 + k as f32 * 2.3, goal, down: 0.0, aim: yaw, ends: [ZERO; 2], drawn_p: v3(p.x, y, p.z), drawn_yaw: yaw };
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

pub fn start(w: &mut World, mission: u32, hard: u32) {
    let keep = w.game.input;
    let base = w.game.base_view;
    unsafe { std::ptr::write_bytes(&mut w.game as *mut Game as *mut u8, 0, std::mem::size_of::<Game>()) };
    let g = &mut w.game;
    g.input = keep;
    g.base_view = base;
    g.view = base;
    (g.mission, g.hard) = (mission, hard);
    g.war.seed = 0x1234567 + mission * 977;
    g.war.hard = hard as f32 * 0.5;
    g.war.wind = v3(6.0, 0.0, 3.0);
    (g.hp, g.alive, g.pace) = (100.0, true, 1.0);
    (g.missiles, g.specials, g.ammo, g.flares) = ([70, 58, 44][hard.min(2) as usize], 16, 1800, [40, 28, 24][hard.min(2) as usize]);
    (g.target, g.follow) = (NOBODY, -1);
    g.multi = [NOBODY; 4];
    g.trails = [-1, -1];
    g.contrails = [-1, -1];
    g.reset = true;
    g.cam = IDENT;
    let l = &mut w.live;
    l.wind = g.war.wind;
    l.haze = 1.0;
    l.night = 0.0;
    l.sea_w = v3(0.7, 0.0, 0.0);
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
        5 => {
            // The city at night, with nobody to fight.
            sky(-2.5, 262.0, -0.03);
            l.night = 1.0;
            g.me.place(km(-6.2, 12.9, 420.0), 1.62, 235.0);
        }
        _ => {
            // The title: over the city when its lights go on.
            sky(1.2, 262.0, -0.02);
            l.night = 1.0;
            g.me.place(km(-0.9, 13.9, 1330.0), 1.05, 205.0);
            g.view = view::TITLE;
        }
    }
    g.me.core = max(g.me.core, 0.7 * (mission != 0) as i32 as f32);
    g.night = l.night;
    (g.war.me, g.war.me_v, g.war.me_b, g.war.me_on) = (g.me.p, g.me.v, g.me.b, true);
    let (h, p) = (g.me.heading(), g.me.p);
    let b = g.me.b;
    if mission >= 1 && mission <= 4 {
        g.war.spawn(JETS - 1, p + b.x * 52.0 + b.z * 40.0, h, 0, 0, 0.3, p, false);
        g.war.spawn(JETS - 2, p - b.x * 52.0 + b.z * 46.0, h, 0, 0, 0.3, p, false);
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
    say(w, mission * 10 + 1);
}
pub fn say(w: &mut World, id: u32) {
    let g = &mut w.game;
    g.says[(g.nsays & 15) as usize] = id;
    g.nsays += 1;
}

/// Things that happen once: 1 next target, 2 next camera, 3 gear, 4 weapon, 5 pause, 6 show the flow, 7 drones,
/// 8 set the camera, 9 end the slow view, 12 go on from half way, 14 take a target by its number.
pub fn command(w: &mut World, what: u32, a: i32, _b: i32, _c: i32) -> i32 {
    match what {
        1 => next_target(w, a != 0),
        2 => {
            let g = &mut w.game;
            if view::own(g.view) {
                let mut at = 0;
                for k in 0..view::OWN.len() {
                    if view::OWN[k] == g.base_view {
                        at = k + 1;
                    }
                }
                g.base_view = view::OWN[at % view::OWN.len()];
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
        4 => w.game.weapon ^= 1,
        5 => w.game.paused = a != 0,
        6 => w.game.flow = !w.game.flow,
        7 => {
            let (p, b) = (w.game.me.p, w.game.me.b);
            let h = w.game.me.heading();
            for n in 0..2 {
                // Numbers that no mission uses.
                let k = JETS - 4 + n;
                w.game.war.spawn(k, p - b.z * 2600.0 + b.x * (240.0 * (n as f32 - 0.5)) + UP * 150.0, h, 1, 1, 0.0, p, false);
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
            g.me.p = v3(a as f32, _b as f32, _c as f32);
            g.reset = true;
        }
        11 => {
            // For tests: a heading in degrees and a speed.
            let g = &mut w.game;
            g.me.b = M34::yaw(-(a as f32) * DEG, ZERO);
            g.me.v = -g.me.b.z * _b as f32;
            g.me.w = ZERO;
            g.reset = true;
        }
        12 => return back(w) as i32,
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
                    w.game.war.harm(k, 1e6, true);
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
    (g.war.me, g.war.me_v, g.war.me_b, g.war.me_on) = (g.me.p, g.me.v, g.me.b, true);
    true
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
    far * (1.6 - c) + if c < 0.2 { 9000.0 } else { 0.0 }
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
    let i = g.input;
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
    let reach = if g.weapon == 1 { 6500.0 } else if g.target >= 100 { 4200.0 } else { 3300.0 };
    // What stands behind a house cannot be locked.
    g.hidden = there && far < 7000.0 && !w.town.clear(g.me.p, tp);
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
            if n < 4 && there && k != g.target && g.war.jets[k as usize].side == 1 && d.len() < 6500.0 && nose.dot(d) > 0.80 * d.len() {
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
    let at = |x: f32, y: f32, z: f32| g.me.p + b.dir(v3(x, y, z) - CG);
    if pressed && g.alive {
        if g.weapon == 0 {
            let side = if g.rail[0] <= g.rail[1] { 0 } else { 1 };
            if g.missiles > 0 && g.rail[side] <= 0.0 {
                let s = if side == 0 { 1.0 } else { -1.0 };
                let k = g.war.launch(PLAYER, at(3.45 * s, -0.62, 1.6), &b, g.me.v, if g.locked { g.target } else { NOBODY }, 0);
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
                let s = if n % 2 == 0 { 1.0 } else { -1.0 };
                let k = g.war.launch(PLAYER, at((4.95 - 0.2 * (n / 2) as f32) * s, -0.55, 2.4), &b, g.me.v, to, 2);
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
    while gun && g.barrel > 0.6 && g.gun_t < 0.0 && n < 4 {
        g.gun_t += 0.0125;
        g.ammo -= 1;
        n += 1;
        let muzzle = at(0.62, 0.52, -4.1);
        // It helps a little when the aim is nearly right.
        let mut aim = nose;
        if there && far < 1400.0 && g.input[key::HELP] > 0.5 {
            let (_, tv, _) = g.war.about(g.target);
            let t = far / 1060.0;
            let to = (d + (tv - g.me.v) * t + UP * (0.5 * G * t * t)).norm();
            if to.dot(nose) > 0.9985 {
                aim = mix3(nose, to, 0.75).norm();
            }
        }
        let v = g.me.v;
        g.war.fire(muzzle, v, aim, 0.0022, true);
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
        g.war.me_flare = 2.2;
        let (p, v) = (g.me.p, g.me.v);
        g.war.flare(p, v, &b);
    }
}

/// How the mission goes on.
fn script(w: &mut World, dt: f32) {
    let g = &mut w.game;
    g.clock += dt;
    g.total += dt;
    // What came through to the tower hurts, and too much of it is the end.
    if g.mission == 4 && g.war.through >= if g.hard == 0 { 3 } else { 2 } && g.alive {
        if g.waves != 9 {
            g.waves = 9;
            g.clock = 0.0;
            say(w, 47);
        } else if g.clock > 4.5 {
            g.ended = 3;
        }
        return;
    }
    let foes = g.war.jets.iter().filter(|j| j.on && j.side == 1).count();
    let goals = g.war.sites.iter().filter(|s| s.on && s.goal).count();
    let p = g.me.p;
    let hard = g.war.hard;
    let next = |g: &mut Game| {
        g.phase += 1;
        g.clock = 0.0;
    };
    let mut talk = 0;
    if g.ended != 0 {
        return;
    }
    if !g.alive {
        if g.clock > 3.6 {
            g.ended = 2;
        }
        return;
    }
    match (g.mission, g.phase) {
        (0, 0) => {
            if !g.me.ground && g.me.p.y > 120.0 {
                next(g);
                talk = 2;
            }
        }
        (1, 0) => {
            if g.clock > 7.0 {
                for k in 0..4 {
                    g.war.spawn(k, km(-6.0 + 0.45 * k as f32, 9.5 - 0.2 * k as f32, 3800.0 + 90.0 * k as f32), PI + 0.35, 1, 1, 0.0, p, true);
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
                    g.war.spawn(k, v3(p.x + d.x, 3700.0 + 200.0 * k as f32, p.z + d.z), a - 1.0 + PI, 1, 1, if k == 0 { 0.6 } else { 0.0 }, p, true);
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
                    g.war.spawn(k, km(-2.0 + 0.5 * k as f32, 7.0, 2600.0 + 120.0 * k as f32), -1.7, 1, 1, 0.0, p, false);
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
                    g.war.spawn(k, km(-3.4 + 0.3 * k as f32, -9.0, 1900.0 + 150.0 * k as f32), PI, 1, 1, if k == 4 { 0.5 } else { 0.0 }, p, false);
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
                    g.war.spawn(k, km(7.0 + 0.5 * k as f32, 9.0, 4200.0 + 150.0 * k as f32), PI - 0.4, 1, 1, 0.55 + 0.25 * hard, p, true);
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
                    g.war.spawn(k, v3(p.x + d.x, 4300.0, p.z + d.z), a + PI, 1, 1, if k == 0 { 1.4 } else { 0.7 }, p, true);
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
                    g.war.spawn(k, km(2.6 + 0.5 * k as f32, 8.0, 900.0 + 120.0 * k as f32), PI + 0.6, 1, 1, 0.0, p, false);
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
            let n = if hard < 0.25 { 3 } else if hard < 0.75 { 4 } else { 6 };
            if g.clock > 7.0 + 13.0 * g.waves as f32 && g.waves < n {
                let k = g.waves;
                g.waves += 1;
                cruise(w, 20 + k as usize, k as i32);
                if k == 0 {
                    say(w, 44);
                }
                return;
            }
            if g.waves == n && goals == 0 && g.clock > 10.0 {
                next(g);
                talk = 45;
                for k in 0..if hard < 0.75 { 2 } else { 3 } {
                    let a = 0.9 + 0.7 * k as f32;
                    g.war.spawn(k, v3(1500.0 + 6200.0 * sin(a), 900.0 + 90.0 * k as f32, 12000.0 - 6200.0 * cos(a)), a + PI, 1, 1, if k == 0 { 0.9 + 0.4 * hard } else { 0.2 }, p, true);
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
        (4, 4) | (1, 4) | (2, 3) | (3, 4) => {
            if g.clock > 7.0 {
                g.ended = 1;
            }
        }
        _ => {}
    }
    if talk != 0 {
        say(w, talk);
        if talk == 13 || talk == 23 || talk == 33 || talk == 43 {
            keep(w);
        }
    }
}

/// How hard it can pull, in metres a second squared.
fn turn_g(press: f32) -> f32 {
    min(press * 0.0032, 52.0)
}
pub fn step(w: &mut World, real: f32) {
    let real = min(real, 0.1);
    w.live.dt = real;
    if w.game.paused {
        w.live.time += 0.0;
        return;
    }
    let g = &mut w.game;
    let slow = if g.view == view::AFTER { 0.30 } else if g.view == view::SHOT && g.follow >= 0 && g.war.shots[g.follow as usize].near < 420.0 { 0.42 } else { 1.0 };
    g.pace = ease(g.pace, slow, 9.0, real);
    let dt = real * g.pace;
    w.live.time += dt;
    g.title += dt;
    let i = g.input;
    let help = i[key::HELP] > 0.5;
    // Stick and lever.
    {
        let c = &mut g.me;
        c.pull = i[key::PULL];
        c.bank = i[key::BANK];
        c.pedal = i[key::PEDAL];
        c.throttle = clamp(c.throttle + i[key::POWER] * dt * 0.75, 0.0, 1.0);
        c.brake_on = i[key::BRAKE] > 0.5;
        c.loose = ease(c.loose, if i[key::LOOSE] > 0.5 { 1.0 } else { 0.0 }, 5.0, dt);
        if g.view == view::TITLE {
            c.throttle = 0.62;
            let t = g.title;
            c.pull = 0.03 + 0.05 * sin(t * 0.31);
            c.bank = clamp((0.30 * sin(t * 0.21) - atan2(-c.b.x.y, c.b.y.y)) * 0.6, -0.3, 0.3);
            let ahead = c.p + c.v * 7.0;
            let low = min(c.p.y, ahead.y) - max(height(&w.land, ahead.x, ahead.z), height(&w.land, c.p.x, c.p.z));
            c.pull += clamp((1300.0 - low) * 0.0012, -0.05, 0.4);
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
        // The last moment in which it can still miss the ground: then the computer rolls upright and pulls.
        if help && g.view != view::TITLE && g.alive && !c.ground && !c.gear_down && c.loose < 0.5 {
            let bank = atan2(-c.b.x.y, c.b.y.y);
            let over = |p: V3| p.y - max(height(&w.land, p.x, p.z), 0.0);
            let slack = min(over(c.p) * 0.55, 32.0);
            let late = 0.35 + abs(bank) * 0.36;
            let strong = turn_g(c.press);
            let mut hit = false;
            for k in 1..15 {
                let s = 0.45 * k as f32;
                let t = max(s - late, 0.0);
                hit |= over(c.p + c.v * s) + 0.5 * strong * t * t < slack;
            }
            // A house in the way of the path as it is flown now: then whichever way out stays free for longest.
            let up = c.b.y * (c.load * G) - UP * G;
            // It takes over when the last way out is about to close, and lets go when there are others again.
            let mut wall = false;
            let far = if c.p.y < town::ROOF { w.town.meets(c.p, c.v, up, 5.0, 8.0) } else { 1e9 };
            if far < 1e8 {
                let floor = max(height(&w.land, c.p.x, c.p.z), 0.0);
                let strong = min(c.press * 0.0032, 62.0);
                let keep = if g.saving > 0.0 { g.dodge } else { ZERO };
                let t = if g.saving > 0.0 { 0.55 } else { 0.25 };
                // It goes on rolling as it does now.
                let roll = clamp(-c.w.z * t, -1.2, 1.2);
                let lift = c.b.y * cos(roll) + c.b.x * sin(roll);
                let later = w.town.way_out(c.p + c.v * t + up * (0.5 * t * t), c.v + up * t, lift, strong, floor, keep, 1.0).1;
                if far < 1.0 || later < 1.0 {
                    g.dodge = w.town.way_out(c.p, c.v, c.b.y, strong, floor, keep, 0.0).0;
                    g.force = 1.0;
                    wall = true;
                }
            }
            // Slower is tighter.
            g.slowed = g.saving > 0.0 && far < 1e8 && c.speed > 200.0;
            if g.slowed {
                c.brake_on = true;
            }
            if hit {
                g.force = 1.0;
                g.dodge = UP;
            }
            g.saving = if hit || wall { 0.55 } else { max(g.saving - dt, 0.0) };
            if g.saving > 0.0 {
                let right = (-c.b.z).cross(UP).norm();
                let off = turn(bank, atan2(g.dodge.dot(right), g.dodge.y));
                c.bank = clamp(off * 1.7, -1.0, 1.0);
                c.pull = g.force * mix(0.08, 1.0, smooth(1.0, 0.45, abs(off)));
                c.pedal = 0.0;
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
            let floor = max(height(&w.land, p.x, p.z), 0.0);
            g.floor = floor;
            // Gusts, stronger near the ground and in clouds.
            let t = g.me.time;
            let rough = 0.5 + 1.9 * exp_neg(max(p.y - floor, 0.0) / 500.0) + if p.y > 1700.0 && p.y < 4000.0 { 0.9 } else { 0.0 };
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
        let low = g.me.p.y - g.floor;
        let c = &g.me;
        // Wings, nose or belly in the ground.
        let mut touch = low < 1.0;
        for q in [v3(6.7, -0.2, 4.0), v3(-6.7, -0.2, 4.0), v3(0.0, -0.4, -9.5), v3(0.0, -0.8, 7.0)] {
            let e = c.p + c.b.dir(q - CG);
            touch |= e.y < max(height(&w.land, e.x, e.z), 0.0) - 0.4;
        }
        // A house, a bridge or a mast.
        let mut wall = false;
        for q in [v3(0.0, 0.0, -10.5), v3(0.0, 0.0, -3.0), v3(0.0, 0.0, 5.0), v3(6.7, -0.2, 4.0), v3(-6.7, -0.2, 4.0), v3(3.4, -0.1, 2.0), v3(-3.4, -0.1, 2.0), v3(2.4, 2.6, 8.0), v3(-2.4, 2.6, 8.0)] {
            wall |= w.town.hits(c.p + c.b.dir(q - CG), 0.2);
        }
        wall &= g.view != view::TITLE;
        // Under a bridge and out on the other side.
        let k = (c.p.x / (8.0 * town::BLOCK_M)).round();
        let line = k * 8.0 * town::BLOCK_M;
        if (g.was_p.x - line) * (c.p.x - line) < 0.0 && town::bridge(k as i32 * 8) && town::shore(c.p.x, c.p.z) < 0.0 && c.p.y < town::DECK - 3.0 && !wall {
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
            g.clock = 0.0;
            let (b, p, v) = (g.me.b, g.me.p, g.me.v);
            g.war.wreck(0, &b, p, if touch { v * 0.25 } else { v });
            if touch {
                g.war.boom(p, ZERO, 2.4, true);
            }
            g.war.me_on = false;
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
    (g.war.me, g.war.me_v, g.war.me_b) = (g.me.p, g.me.v, g.me.b);
    if g.view != view::TITLE {
        weapons(w, dt);
    }
    let g = &mut w.game;
    // Tip vortices and trails of ice.
    if g.alive {
        let wet = smooth(6000.0, 2500.0, g.me.p.y);
        let hard = smooth(3.6, 6.8, abs(g.me.load)) * wet;
        let high = smooth(6800.0, 7600.0, g.me.p.y);
        for (n, s) in [1.0f32, -1.0].iter().enumerate() {
            if hard > 0.02 {
                if g.trails[n] < 0 {
                    g.trails[n] = g.war.trail(2, 5.0, 1.7, 0.07, 0.30, v3(0.92, 0.94, 0.97), 0.50);
                }
                let p = g.me.p + g.me.b.dir(v3(6.80 * s, -0.20, 5.1) - CG);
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
                let p = g.me.p + g.me.b.dir(v3(1.36 * s, -0.2, 26.0) - CG);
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
    for s in &g.war.shots {
        if s.on && !s.lost && s.target == PLAYER {
            near = min(near, (s.p - g.me.p).len());
        }
    }
    g.warn = near;
    if g.view != view::TITLE {
        script(w, dt);
    }
    crate::scene::cameras(w, real, dt);
}
pub fn draw(w: &mut World) {
    crate::scene::place(w);
}

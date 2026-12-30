//! Builds the world once, and says for every picture where everything is.

use crate::World;
use crate::film::puff;
use crate::fly::{CG, induced};
use crate::hangar::{self, SPICA, MANTIS, Plan, plan};
use crate::frame::*;
use crate::game::{key, view};
use crate::jet::{self, SLOTS, part};
use crate::land::height;
use crate::math::*;
use crate::mesh::Bench;
use crate::places::*;
use crate::war::*;
use crate::*;

/// The steps of building: first what is the same on every island, then the island, then the aircraft.
pub const ISLAND: u32 = 2;
pub const CRAFT: u32 = ISLAND + 2 + town::PARTS as u32;
pub const DONE: u32 = CRAFT + jet::MOST as u32;
/// Builds what stands still, one step at a time. It can begin again with `ISLAND` or `CRAFT`, when only those change.
pub fn build(w: &mut World, step: u32) -> u32 {
    let World { bench, shapes, land, picture, tables, sea, town, kinds, .. } = w;
    const HOUSES: u32 = ISLAND + 1;
    const PLACES_: u32 = CRAFT - 1;
    match step {
        0 => {
            tables.fill(1.0);
            sea.start(11.0);
            // A mesh without a root is none, so nothing begins at the first node.
            (bench.nnodes, bench.ntris) = (1, 0);
            if kinds[1] == 0 {
                *kinds = [NONE; jet::MOST];
                (kinds[0], kinds[1], kinds[2]) = (SPICA, MANTIS, MANTIS);
            }
        }
        1 => {
            pit::build(bench, shapes);
            props::build(bench, shapes);
            bench.marks[0] = (bench.nnodes, bench.ntris);
        }
        ISLAND => {
            (bench.nnodes, bench.ntris) = bench.marks[0];
            if land.chart.real == 0 && land.chart.places[HOME].long == 0.0 {
                land.chart.first();
            }
            land.take(&picture[..]);
        }
        HOUSES..PLACES_ => town.build(bench, shapes, land, (step - HOUSES) as usize),
        PLACES_ => {
            town.out.build(bench, shapes, land);
            bench.marks[1] = (bench.nnodes, bench.ntris);
        }
        CRAFT..DONE => {
            let k = (step - CRAFT) as usize;
            if k == 0 {
                (bench.nnodes, bench.ntris) = bench.marks[1];
            }
            if kinds[k] != NONE {
                let skin = crate::mesh::mat::SKINS[k];
                jet::build(bench, shapes, plan(kinds[k]), skin, SLOTS[k]);
                jet::simple(bench, shapes, plan(kinds[k]), skin, jet::SIMPLE + k);
            }
        }
        _ => {
            game::start(w, 9, 0);
            return 0;
        }
    }
    step + 1
}
/// No type has this number.
pub const NONE: u32 = 99;
/// Which of the types that are built a friend flies.
pub fn slot(kinds: &[u32; jet::MOST], kind: u32) -> u32 {
    let mut k = 0;
    while k < jet::MOST && (kinds[k] != kind || k == 1 || k == 2) {
        k += 1;
    }
    if k < jet::MOST { k as u32 } else { 0 }
}
/// Says which types will be in the air: the player's, for each mission others of the other side, and those that friends
/// fly. Gives a bit for each that has to be built anew.
pub fn dress(w: &mut World, mine: u32, mission: u32) -> u32 {
    use hangar::*;
    let mine = mine.min(TYPES as u32 - 1);
    // All have to meet the same enemy, so the first one decides.
    let first = if w.net.here.count_ones() > 1 { let n = w.net.here.trailing_zeros() as usize & 7; if n == w.net.own { mine } else { w.net.kinds[n] } } else { mine };
    // Those that come in numbers, and those that lead them.
    let (many, lead): (&[u32], &[u32]) = if east(first) { (&[2, 3, 1], &[1, 4, 0, 5]) } else { (&[6, 11, 12, 17, 16], &[8, 13, 14, 9, 15, 7]) };
    let k = (w.land.chart.seed.wrapping_mul(2_654_435) >> 7).wrapping_add(match mission {
        2 => 2,
        4 => 1,
        10 => 3,
        _ => 0,
    }) as usize;
    // Two kinds of each, unless friends need the room.
    let foes = if mission == 3 || mission == 9 { [MANTIS, MANTIS, NONE, NONE] } else { [many[k % many.len()], lead[k % lead.len()], many[(k + 2) % many.len()], lead[(k + 3) % lead.len()]] };
    let mut want = [NONE; jet::MOST];
    (want[0], want[1], want[2]) = (mine, foes[0], foes[1]);
    if w.net.here.count_ones() <= 1 {
        (want[3], want[4]) = (foes[2], foes[3]);
    }
    let mut n = 3;
    for k in 0..CREW {
        let kind = w.net.kinds[k].min(TYPES as u32 - 1);
        if w.net.here.count_ones() > 1 && w.net.here >> k & 1 != 0 && k != w.net.own && kind != mine && !want[3..].contains(&kind) && n < jet::MOST {
            want[n] = kind;
            n += 1;
        }
    }
    let mut new = 0;
    for n in 0..jet::MOST {
        if w.kinds[n] != want[n] {
            new |= 1 << n;
        }
    }
    w.kinds = want;
    new
}
fn halton(i: u32, b: u32) -> f32 {
    let (mut f, mut r, mut i) = (1.0, 0.0, i);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}
/// The light of the sky from three sides, summed roughly.
pub fn light(w: &mut World) {
    let l = &mut w.live;
    let r = air::GROUND + max(l.cam.t.y, 2.0) * 0.001;
    let s = l.sun;
    let k = air::sunlight(&w.tables, r, s.y);
    // A clear sky lets a hard light through, thick clouds only a gray one.
    let clear = 1.0 - l.dull;
    l.sunny = k * air::SUN * (mix(0.30, 1.0, clear) + 0.24 * clear * smooth(0.02, 0.25, s.y));
    let (mut up, mut side, mut nu, mut ns) = (ZERO, ZERO, 0.0, 0.0);
    for j in 0..4 {
        for i in 0..6 {
            let (a, e) = (TAU * (i as f32 + 0.5) / 6.0, (j as f32 + 0.5) / 4.0 * 0.5 * PI);
            let d = v3(cos(a) * cos(e), sin(e), sin(a) * cos(e));
            let (c, _) = air::along(&w.tables, r, d, s, air::extent(r, d.y), 12, l.haze, 0.35, |_| 1.0);
            let (p, q) = (sin(e) * cos(e), cos(e) * cos(e));
            up = up + c * p;
            nu += p;
            side = side + c * q;
            ns += q;
        }
    }
    // Clouds take away blue and add white.
    let white = l.sunny * (0.055 * max(s.y, 0.0).sqrt());
    l.sky_up = up * (1.0 / nu) + white;
    let earth = v3(0.075, 0.080, 0.050) * (l.sunny * (max(s.y, 0.0) / PI) + l.sky_up);
    l.sky_low = earth + side * (0.10 / ns);
    l.sky_side = side * (1.0 / ns);
    // Under rain clouds all that is left of the sky is gray.
    if l.dull > 0.0 {
        let gray = |c: V3| {
            let k = c.x * 0.2126 + c.y * 0.7152 + c.z * 0.0722;
            mix3(c, v3(k * 0.94, k * 1.0, k * 1.06), 0.80 * l.dull) * (1.0 - 0.38 * l.dull)
        };
        (l.sky_up, l.sky_side, l.sky_low) = (gray(l.sky_up), gray(l.sky_side), gray(l.sky_low));
    }
    // A city at night lights whatever flies over it.
    let real = w.land.chart.real;
    let far = (l.cam.t - if real != 0 { ZERO } else { town::ORIGIN }).len();
    let k = l.night * if real != 0 { 0.6 * min(real as f32 / 9000.0, 1.0) } else { 1.0 } * smooth(8000.0, 3800.0, far) * if l.sun.y < 0.0 { 2.2 } else { 1.0 };
    if k > 0.0 {
        l.sky_up = l.sky_up + v3(0.045, 0.030, 0.070) * k;
        l.sky_low = l.sky_low + v3(0.120, 0.070, 0.115) * k;
        l.sky_side = l.sky_side + v3(0.060, 0.045, 0.080) * k;
    }
    // Inside the mountain there is only what the lamps give.
    let eye = l.cam.t;
    let dark = land::inside(&w.land, eye).is_some();
    l.indoors += (if dark { 1.0 } else { 0.0 } - l.indoors) * 0.5;
    let k = 1.0 - 0.93 * l.indoors;
    (l.sky_up, l.sky_low, l.sky_side) = (l.sky_up * k, l.sky_low * k, l.sky_side * k);
}
/// Whether the rain falls where the eye is: below its clouds, and not inside the mountain.
fn falls(l: &Live) -> f32 {
    l.wet * smooth(2500.0, 1700.0, l.cam.t.y) * (1.0 - smooth(0.1, 0.6, l.indoors))
}
pub fn stage(w: &mut World, width: u32, height: u32, ow: u32, oh: u32, mode: u32) {
    {
        let l = &mut w.live;
        l.count = l.count.wrapping_add(1);
        (l.w, l.h, l.ow, l.oh) = (width, height, ow, oh);
        l.mode = l.mode & 4 | mode;
        // When all stands still, the points may look at many more places.
        let k = if l.show[crate::flock::show::STILL] > 0.5 { l.count & 1023 } else { l.count & 31 };
        (l.jx, l.jy) = (halton(k + 1, 2) - 0.5, halton(k + 1, 3) - 0.5);
        (l.n4, l.n8, l.n16, l.n64) = (4, 8, 16, 64);
        l.nthings = 0;
        l.npuffs = 0;
        l.nballs = 0;
        l.nwakes = 0;
    }
    if mode & 1 != 0 {
        w.game.reset = true;
    }
    sea::heave(&mut w.live);
    game::draw(w);
    // Tests that only fly ask for no light.
    if mode & 32 != 0 {
        return;
    }
    if w.live.count & 7 == 0 || mode & 1 != 0 || w.live.bolt > 0.0 {
        light(w);
        // A flash lights the clouds from within, and all that lies under them.
        let l = &mut w.live;
        if l.bolt > 0.0 {
            let k = (0.35 + 0.8 * luma3(l.sky_up)) * l.bolt * 1.25 * (1.0 - l.indoors);
            let c = v3(0.80, 0.90, 1.20) * k;
            (l.sky_up, l.sky_side, l.sky_low) = (l.sky_up + c, l.sky_side + c * 0.8, l.sky_low + c * 0.4);
        }
    }
}

fn luma3(c: V3) -> f32 {
    c.x * 0.2126 + c.y * 0.7152 + c.z * 0.0722
}

// ---------------------------------------------------------------- cameras
/// Turns `a` towards `b`, evenly at any rate of pictures.
fn lean(a: &M34, b: &M34, rate: f32, dt: f32) -> M34 {
    let k = 1.0 - exp_neg(rate * dt);
    M34 { x: mix3(a.x, b.x, k), y: mix3(a.y, b.y, k), z: mix3(a.z, b.z, k), t: ZERO }.square()
}
pub fn cameras(w: &mut World, real: f32, dt: f32) {
    let g = &mut w.game;
    let i = g.input;
    let c = &g.me;
    let own = plan(c.kind);
    let (cg, big) = (own.balance(), own.size());
    // Which one it is.
    let shot = g.follow;
    if shot >= 0 {
        let s = g.war.shots[shot as usize];
        let astray = s.lost || !g.war.about(s.target).2;
        let want = (i[key::SHOTCAM] > 1.5 || i[key::SHOTCAM] > 0.5 && g.held > 0.28) && !astray;
        if g.war.ended.0 == shot && g.war.ended.1 != 9 && !s.on {
            if g.view == view::SHOT && g.war.ended.1 == 0 {
                g.view = g.base_view;
                g.reset = true;
            } else if g.view == view::SHOT {
                g.view = view::AFTER;
                g.after = 1.9;
                g.after_result = g.war.ended.1;
                g.after_at = s.p;
            }
            g.follow = -1;
            g.war.ended = (-1, 9);
        } else if !s.on {
            g.follow = -1;
        } else if want && s.age > 0.30 && g.alive && view::own(g.view) {
            g.view = view::SHOT;
            g.cam = s.b;
            g.reset = true;
        } else if !want && g.view == view::SHOT {
            g.view = g.base_view;
            g.reset = true;
        }
    } else if g.view == view::SHOT {
        g.view = g.base_view;
        g.reset = true;
    }
    if g.view == view::AFTER {
        g.after -= real;
        if g.after <= 0.0 {
            g.view = g.base_view;
            g.reset = true;
        }
    }
    let jolt = g.shake;
    g.shake = max(g.shake - real * 1.6, 0.0);
    let load = c.load;
    // Close to the ground, or between walls, the same speed seems twice as great.
    let low = max(smooth(620.0, 30.0, c.p.y - g.floor), w.live.indoors);
    let fast = if g.alive && !c.ground { sat(smooth(105.0, 370.0, c.speed) * (0.38 + 0.62 * low) + 0.14 * c.burn) } else { 0.0 };
    w.live.rush = ease(w.live.rush, fast, 2.6, dt);
    let rush = w.live.rush;
    g.kick = ease(g.kick, clamp((c.thrust - c.drag) / (c.spec().mass * 16.0), -0.7, 1.0), 3.2, dt);
    let kick = g.kick;
    let feel = rush * rush * low * 0.24 + c.buffet * 0.8 + jolt + if g.view == view::PIT && g.input[key::GUN] > 0.5 && g.barrel > 0.6 && g.ammo > 0 { 0.35 } else { 0.0 };
    let t = w.live.time * 47.0;
    let shake = v3(sin(t) + sin(t * 1.7 + 1.0), sin(t * 1.3 + 2.0) + sin(t * 2.1), sin(t * 0.8 + 4.0)) * (feel * 0.0024);
    let ease_look = 9.0;
    g.look = (ease(g.look.0, i[key::LOOK_X], ease_look, real), ease(g.look.1, i[key::LOOK_Y], ease_look, real));
    let turn = M34::yaw(-g.look.0, ZERO).then(&M34::pitch(g.look.1));
    let (tp, _, there) = g.war.about(g.target);
    let watch = (i[key::WATCH] > 0.5 || g.view == view::FOE) && there;
    // Nearer or further away, where there is a distance.
    let zoom = if i[key::ZOOM] > 0.0 { clamp(i[key::ZOOM], 0.6, 3.0) } else { 1.0 };
    g.anchor = c.p;
    g.fov = 0.46;
    match g.view {
        view::PIT => {
            // The head is pressed down and aside by the load, and leans into a turn.
            let to = v3(clamp(-c.side_load * 0.03, -0.03, 0.03), clamp(-(load - 1.0) * 0.0045, -0.035, 0.02), clamp((c.thrust - c.drag) * 1.2e-7, -0.02, 0.03));
            g.head = ease3(g.head, to, 5.0, real);
            let mut m = c.b.then(&turn);
            if watch {
                let d = (tp - c.p).norm();
                let m2 = M34::facing(d, c.b.y);
                g.cam = if g.reset { m2 } else { lean(&g.cam, &m2, 9.0, real) };
                m = g.cam;
            } else {
                g.cam = c.b;
            }
            let side = c.b.x * (g.look.0 * 0.06);
            g.off = c.b.dir(pit::EYE - cg + g.head) + side;
            g.cam.t = ZERO;
            // The eyes rest a little below the horizon, where glass and instruments are.
            w.live.cam = m.then(&M34::pitch(if watch { 0.0 } else { -0.165 * smooth(1.2, 0.2, abs(g.look.0)) }));
            g.fov = 0.64 + 0.055 * rush + 0.025 * kick;
        }
        view::NOSE => {
            w.live.cam = c.b.then(&turn);
            g.off = c.b.dir(v3(0.0, 0.25, own.wide[0].0 - 0.85) - cg);
            g.fov = 0.50 + 0.085 * rush + 0.03 * kick;
        }
        view::FIN => {
            // Between the tips of the fins, over the back of the aircraft, or on top of the only one.
            let y = own.fy + own.fhigh * cos(own.lean) + if own.fins == 2 { -0.49 } else { 0.40 };
            w.live.cam = c.b.then(&turn).then(&M34::pitch(-0.10));
            g.off = c.b.dir(v3(0.0, y, (own.ftip.0 + own.ftip.1) * 0.5 - 0.35) - cg);
            g.fov = 0.60;
        }
        view::WING => {
            // Beside the right wing, looking along the body.
            let at = v3(own.tip.0 + 2.15, own.wy + 1.53, own.tip.2 + 0.45);
            w.live.cam = c.b.then(&M34::facing(v3(-0.4, 0.55, -8.0) - at, UP)).then(&turn);
            g.off = c.b.dir(at - cg);
            g.fov = 0.52;
        }
        view::FRONT => {
            // Ahead of the nose, looking back.
            let to = c.b.then(&M34::facing(v3(0.34, -0.10, 1.0), UP));
            g.cam = if g.reset { to } else { lean(&g.cam, &to, 6.5, real) };
            let m = g.cam.then(&turn);
            w.live.cam = m;
            g.off = m.dir(v3(-1.6, 0.4, 19.5 * zoom * big));
            g.fov = 0.42;
        }
        view::ORBIT => {
            // Around the aircraft and level, as far round as the player turned it.
            let flat = v3(c.v.x, 0.0, c.v.z);
            let to = if flat.len() > 25.0 { M34::facing(flat, UP) } else { M34::facing(v3(-g.cam.z.x, 0.0, -g.cam.z.z), UP) };
            g.cam = if g.reset { to } else { lean(&g.cam, &to, 1.6, real) };
            let m = g.cam.then(&M34::yaw(-g.look.0, ZERO)).then(&M34::pitch(g.look.1));
            w.live.cam = m;
            g.off = m.dir(v3(0.0, 0.6, 21.0 * zoom * big));
            g.fov = 0.42;
        }
        view::PASS => {
            g.pass_t -= real;
            let d = c.p - g.pass_at;
            if g.pass_t <= 0.0 || d.len() > 900.0 {
                let v = c.v.norm();
                let s = v.cross(UP).norm() * if (g.total * 0.37) as i32 % 2 == 0 { 1.0 } else { -1.0 };
                let q = c.p + c.v * 1.5 + s * 26.0 - UP * 7.0;
                g.pass_at = v3(q.x, max(q.y, max(height(&w.land, q.x, q.z), 0.0) + 6.0), q.z);
                g.pass_t = 5.0;
                g.reset = true;
            }
            let d = c.p - g.pass_at;
            w.live.cam = M34::facing(d, UP);
            g.off = -d;
            g.fov = clamp(17.0 / d.len(), 0.035, 0.50);
        }
        view::SHOT => {
            let s = &g.war.shots[g.follow.max(0) as usize];
            let (p, _, there) = g.war.about(s.target);
            let mut to = s.b;
            if there {
                to = M34::facing((p - s.p).norm() * 0.75 + s.v.norm() * 0.25, UP);
            }
            g.cam = lean(&g.cam, &to, 7.0, real);
            let k = smooth(0.4, 1.7, s.age);
            g.anchor = s.p;
            g.off = s.b.dir(v3(mix(0.9, 0.0, k), mix(0.75, 0.30, k), mix(5.6, 2.35, k)));
            w.live.cam = g.cam;
            g.fov = mix(0.52, 0.40, smooth(1200.0, 250.0, s.near));
        }
        view::AFTER => {
            if g.after > 1.88 {
                // Stops some way before what it hit.
                let z = w.live.cam.z;
                g.pass_at = g.after_at + v3(z.x, z.y * 0.4, z.z).norm() * 74.0 + UP * 10.0;
            }
            let d = g.after_at - g.pass_at;
            let m = M34::facing(d, UP);
            g.cam = lean(&g.cam, &m, 8.0, real);
            w.live.cam = g.cam;
            g.anchor = g.pass_at;
            g.off = ZERO;
            g.fov = 0.46;
        }
        view::LOST => {
            g.after += real;
            let a = g.after * 0.16 + 0.6;
            let q = g.after_at + v3(sin(a), 0.0, cos(a)) * (95.0 + 14.0 * g.after) + UP * (34.0 + 5.0 * g.after);
            let q = v3(q.x, max(q.y, max(height(&w.land, q.x, q.z), 0.0) + 8.0), q.z);
            w.live.cam = M34::facing(g.after_at - q, UP);
            g.anchor = q;
            g.off = ZERO;
        }
        view::TITLE => {
            let a = g.title * 0.055 + 5.1;
            let far = (24.0 + 4.0 * sin(g.title * 0.11)) * big;
            let d = v3(sin(a), 0.13 + 0.17 * sin(g.title * 0.083 + 0.6), cos(a)).norm();
            let flat = M34 { x: v3(0.0, 0.0, 0.0), ..M34::facing(-c.b.z, UP) };
            let flat = M34 { x: flat.y.cross(flat.z), ..flat };
            let o = flat.dir(d) * far;
            // Off the middle, so that there is room for words.
            let m = M34::facing(-o, UP);
            g.off = o + m.x * i[key::FAR] * big - m.y * 0.4;
            w.live.cam = m;
            g.fov = 0.36;
        }
        _ => {
            let to = if watch { M34::facing((tp - c.p).norm(), mix3(UP, c.b.y, 0.35)) } else { c.b };
            g.cam = if g.reset { to } else { lean(&g.cam, &to, if watch { 7.0 } else { 5.5 }, real) };
            let m = g.cam.then(&turn);
            let back = zoom * if g.view == view::AWAY { 2.1 } else { 1.0 };
            let far = 15.6 * back * big + 1.7 * c.burn + clamp((c.thrust - c.drag) * 6e-6, -1.0, 1.6);
            g.off = m.dir(v3(0.0, 3.35 * mix(1.0, back, 0.8) * big, far)) + if watch { ZERO } else { c.b.dir(v3(0.0, 0.0, 1.4)) };
            w.live.cam = m;
            // The view opens with speed, and the aircraft runs away from the camera when it is pushed.
            g.off = g.off + m.z * (1.5 * kick * back);
            g.fov = 0.440 + 0.030 * c.burn + 0.100 * rush + 0.030 * kick;
        }
    }
    let l = &mut w.live;
    l.cam = l.cam.then(&M34::pitch(shake.x)).then(&M34::yaw(shake.y, ZERO)).then(&M34::roll(shake.z)).square();
    // Not into the ground.
    let e = g.anchor + g.off;
    let floor = land::under(&w.land, e) + 1.6;
    if e.y < floor {
        g.off.y += floor - e.y;
    }
    // Blood leaves the head under load, and gathers there when pushed the other way.
    let g1 = smooth(6.6, 9.6, load) * 0.62;
    g.gray = if g1 > g.gray { g.gray + (g1 - g.gray) * min(dt * 0.55, 1.0) } else { g.gray + (g1 - g.gray) * min(dt * 1.6, 1.0) };
    let inside = view::own(g.view) && g.view != view::PASS && g.view != view::ORBIT && g.view != view::FRONT;
    l.gray = if inside && g.alive { g.gray } else { 0.0 };
    l.red = ease(l.red, if inside { smooth(-1.6, -3.4, load) * 0.6 } else { 0.0 }, 2.5, real);
    l.fade = 0.0;
    l.grade = 0;
}

// ---------------------------------------------------------------- where everything is
/// A way to turn a part about the line from `p` along `d`.
fn hinge(m: &M34, p: V3, d: V3, a: f32) -> M34 {
    m.then(&M34::hinge(p, d, a))
}
/// How the surfaces of an aircraft stand.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Pose {
    pub slat: f32,
    pub flap: [f32; 2],
    pub ail: [f32; 2],
    pub tail: [f32; 2],
    pub rud: [f32; 2],
    pub brake: f32,
    pub nozzle: f32,
    pub gear: f32,
    pub burn: f32,
    pub sweep: f32,
}
struct Stage<'a> {
    live: &'a mut Live,
    bench: &'a mut Bench,
}
impl Stage<'_> {
    fn put(&mut self, mesh: usize, m: &M34, was: &M34, flags: u32, tint: u32, glow: f32) {
        self.live.add(self.bench, mesh, m, was, flags, tint, glow);
    }
    /// All parts of an aircraft. `m` and `was` lead from its own axes to the camera, now and before.
    fn craft(&mut self, p: &'static Plan, first: usize, m: &M34, was: &M34, s: &Pose, o: &Pose, flags: u32, near: bool) {
        self.put(first + part::BODY, m, was, flags, 0, s.burn);
        self.put(first + part::CANOPY, m, was, flags, 0, 0.0);
        let (w, t, f) = (jet::main_wing(p), jet::tail_wing(p), jet::fin_wing(p));
        let up = jet::fin_place(p);
        for side in 0..2 {
            let flip = |v: V3| if side == 0 { v } else { v3(-v.x, v.y, v.z) };
            // An axis that points to the right on both sides.
            let ax = |a: V3, b: V3| {
                let d = (b - a).norm();
                if side == 0 { d } else { v3(d.x, -d.y, -d.z) }
            };
            // Wings that swing carry their edges with them.
            let sweep = |b: &M34, k: f32| if p.swing > 0.0 { hinge(b, flip(p.pivot()), UP, if side == 0 { -p.swing * k } else { p.swing * k }) } else { *b };
            let (mw, ww) = (sweep(m, s.sweep), sweep(was, o.sweep));
            if p.swing > 0.0 {
                self.put(first + part::PANEL + side, &mw, &ww, flags, 0, 0.0);
            }
            let go = |me: &mut Self, k: usize, on: (&M34, &M34), a: V3, b: V3, now: f32, old: f32| {
                let (q, d) = (flip(a), ax(a, b));
                me.put(first + k + side, &hinge(on.0, q, d, now), &hinge(on.1, q, d, old), flags, 0, 0.0);
            };
            let on = (&mw, &ww);
            go(self, part::SLAT, on, w.line(p.root.0, 0.15), w.line(p.tip.0, 0.15), -s.slat, -o.slat);
            go(self, part::FLAP, on, w.line(p.root.0, 0.75), w.line(p.flap.0, 0.75), s.flap[side], o.flap[side]);
            go(self, part::AILERON, on, w.line(p.flap.0, 0.75), w.line(p.flap.1, 0.75), s.ail[side], o.ail[side]);
            let c = v3(p.troot.0, p.ty, p.taxis);
            go(self, part::TAIL, (m, was), c, c + v3(1.0, t.droop, 0.0), s.tail[side], o.tail[side]);
            let (a, b) = (up.point(f.line(0.0, 0.69)), up.point(f.line(p.fhigh, 0.69)));
            let d = (b - a).norm();
            let (q, d) = (flip(a), if side == 0 { d } else { v3(-d.x, d.y, d.z) });
            self.put(first + part::RUDDER + side, &hinge(m, q, d, -s.rud[side]), &hinge(was, q, d, -o.rud[side]), flags, 0, 0.0);
        }
        if !near {
            return;
        }
        let q = v3(0.0, jet::curve(p.top, p.brake) + jet::curve(p.mid, p.brake), p.brake);
        let x = v3(1.0, 0.0, 0.0);
        self.put(first + part::BRAKE, &hinge(m, q, x, -0.95 * s.brake), &hinge(was, q, x, -0.95 * o.brake), flags, 0, 0.0);
        for side in 0..p.pipes {
            let c = v3(if side == 0 { p.pipe.0 } else { -p.pipe.0 }, p.pipe.1, p.pipe.2 + if p.flat { 0.02 } else { 0.08 });
            let k = p.bore;
            // Some turn with the tailplanes.
            let ring = |s: &Pose| M34 { t: c, ..if p.vector { M34::pitch((s.tail[0] + s.tail[1]) * 0.30) } else { IDENT } };
            let (rs, ro) = (m.then(&ring(s)), was.then(&ring(o)));
            let n = if p.flat { 2 } else { 12 };
            for q in 0..n {
                let r = M34::about(v3(0.0, 0.0, 1.0), TAU * q as f32 / n as f32);
                let at = M34 { t: r.dir(v3(0.0, if p.flat { jet::FLAT.1 } else { 0.60 } * k, 0.0)), ..r }.scaled(v3(k, k, 1.0));
                let bend = |z: f32| M34::pitch(if p.flat { mix(0.20, -0.02, z) } else { mix(0.30, -0.03, z) });
                self.put(first + part::PETAL, &rs.then(&at).then(&bend(s.nozzle)), &ro.then(&at).then(&bend(o.nozzle)), flags, 0, s.burn * 0.8);
            }
        }
        if s.gear > 0.01 {
            let up = |g: f32| (1.0 - g) * 1.62;
            let ((nz, ny), (lx, ly, lz)) = p.legs;
            let (n, l) = (v3(0.0, ny, nz), v3(lx, ly, lz));
            self.put(first + part::NOSE_GEAR, &hinge(m, n, x, up(s.gear)).moved_by(n), &hinge(was, n, x, up(o.gear)).moved_by(n), flags, 0, 1.0);
            let open = |g: f32| smooth(0.0, 0.3, g) * 1.45;
            for side in [1.0f32, -1.0] {
                let q = v3(l.x * side, l.y, l.z);
                self.put(first + part::MAIN_GEAR, &hinge(m, q, x, up(s.gear)).moved_by(q), &hinge(was, q, x, up(o.gear)).moved_by(q), flags, 0, 0.0);
                let door = |b: &M34, at: V3, g: f32| {
                    let t = M34 { x: v3(side, 0.0, 0.0), ..IDENT };
                    let r = M34::about(v3(0.0, 0.0, 1.0), -open(g));
                    b.then(&M34 { t: v3(at.x * side, at.y, at.z), ..t }).then(&r)
                };
                let (a, b) = (v3(lx + 0.23, ly + 0.07, lz - 0.5), v3(0.26, ny + 0.11, nz - 0.4));
                self.put(first + part::MAIN_DOOR, &door(m, a, s.gear), &door(was, a, o.gear), flags, 0, 0.0);
                self.put(first + part::NOSE_DOOR, &door(m, b, s.gear), &door(was, b, o.gear), flags, 0, 0.0);
            }
        }
    }
}
trait MovedBy {
    fn moved_by(&self, p: V3) -> M34;
}
impl MovedBy for M34 {
    /// Shifts the mesh, whose own hinge lies at its origin, to its place before anything else turns it.
    fn moved_by(&self, p: V3) -> M34 {
        M34 { t: self.point(p), ..*self }
    }
}

fn pose_of(c: &fly::Craft) -> Pose {
    Pose { slat: c.slat, flap: c.flap, ail: c.ail, tail: c.tail, rud: c.rud, brake: c.brake, nozzle: c.nozzle, gear: c.gear, burn: c.burn, sweep: c.sweep }
}

/// From how far off, in metres, an aircraft is drawn as a simple one: there it is thirty points long.
const SMALL: f32 = 650.0;
/// Where the second pilot sits, counted from the first.
const REAR: V3 = V3 { x: 0.0, y: 0.02, z: 1.95 };

pub fn place(w: &mut World) {
    let World { live, bench, game: g, land, .. } = w;
    (live.bird_root, live.bird_tris, live.bird_lo, live.bird_hi) = (bench.root[jet::SIMPLE], bench.tris[jet::SIMPLE], bench.lo[jet::SIMPLE], bench.hi[jet::SIMPLE]);
    if live.show[crate::flock::show::EYE] > 0.5 {
        use crate::flock::show::*;
        // The show has an eye of its own.
        let q = &live.show;
        (g.anchor, g.off, g.fov) = (v3(q[EYE_AT], q[EYE_AT + 1], q[EYE_AT + 2]), ZERO, q[FOV]);
        live.cam = M34::facing(v3(q[EYE_TO], q[EYE_TO + 1], q[EYE_TO + 2]), UP).then(&M34::roll(q[LEAN]));
    }
    if live.show[crate::flock::show::SUN] > 0.5 {
        let q = &live.show[crate::flock::show::SUN + 1..];
        let (e, a) = (q[0] * DEG, q[1] * DEG);
        live.sun = v3(cos(e) * sin(a), sin(e), -cos(e) * cos(a));
        live.night = q[2];
        live.cover = live.cover_own + live.show[crate::flock::show::COVER];
    }
    let reset = g.reset;
    // The last camera, and this one.
    live.was = live.cam_drawn;
    let (old_anchor, old_off) = (live.anchor, live.off);
    let (anchor, off) = (g.anchor, g.off);
    (live.was_wide, live.was_tall) = (live.wide, live.tall);
    live.tall = g.fov;
    live.wide = g.fov * live.w as f32 / live.h as f32;
    live.cam.t = anchor + off;
    let (old_anchor, old_off) = if reset {
        live.mode |= 1;
        live.was = live.cam;
        (live.was_wide, live.was_tall) = (live.wide, live.tall);
        (anchor, off)
    } else {
        (old_anchor, old_off)
    };
    live.step = (anchor - old_anchor) + (off - old_off);
    (live.anchor, live.off) = (anchor, off);
    live.cam_drawn = live.cam;
    live.blur = if g.input[key::BLUR] > 0.5 { 1.0 } else { 0.0 };
    let z = -live.cam.z.dot(live.sun);
    live.sun_on = if z > 0.05 && live.sun.y > -0.02 { 1.0 } else { 0.0 };
    live.sun_at = [live.cam.x.dot(live.sun) / (max(z, 0.05) * live.wide), -live.cam.y.dot(live.sun) / (max(z, 0.05) * live.tall)];
    live.rain = falls(live);
    live.dull = live.wet * smooth(3150.0, 2450.0, live.cam.t.y);
    g.indoors = live.indoors;
    g.reset = false;
    live.mode = live.mode & !4 | if g.view == view::PIT { 4 } else { 0 };
    live.focus = 1.0;
    let rel = |p: V3| (p - anchor) - off;
    let old = |p: V3| (p - old_anchor) - old_off;
    let eye = live.cam.t;
    live.base = M34 { t: ZERO, ..g.me.b };
    let mut s = Stage { live, bench };

    // ------------------------------------------------ the player
    let c = &g.me;
    let own = plan(c.kind);
    let cg = own.balance();
    let now = pose_of(c);
    let was = if reset { now } else { g.pose };
    g.pose = now;
    let shown = g.alive;
    let m = M34 { t: rel(c.p) - c.b.dir(cg), ..c.b };
    let wb = if reset { c.b } else { g.drawn_b };
    let wp = if reset { c.p } else { g.drawn_p };
    let o = M34 { t: old(wp) - wb.dir(cg), ..wb };
    (g.drawn_b, g.drawn_p) = (c.b, c.p);
    if shown {
        s.craft(own, 0, &m, &o, &now, &was, flag::OWN | flag::SHELL, true);
        let inside = g.view == view::PIT;
        s.put(pit::TUB, &m, &o, flag::OWN, 0, 1.0);
        if inside {
            s.put(pit::GLASS, &m, &o, flag::OWN | flag::GHOST, 0, 0.0);
        }
        s.put(pit::PILOT, &m, &o, flag::OWN | if inside { flag::UNSEEN } else { 0 }, 0, 0.0);
        if own.seats == 2 {
            let q = M34::at(REAR);
            s.put(pit::PILOT, &m.then(&q), &o.then(&q), flag::OWN, 0, 0.0);
        }
        let hands = |c: (f32, f32, f32, f32)| {
            let a = M34 { t: pit::STICK_AT, ..M34::pitch(c.0 * 0.20).then(&M34::roll(-c.1 * 0.22)) };
            let b = M34 { t: pit::LEVER_AT, ..M34::pitch(0.42 - c.2 * 0.95) };
            (a, b, c.3)
        };
        let cmd = (c.pull, c.bank, c.throttle, c.pedal);
        let last = if reset { cmd } else { g.hands };
        // Hands are not as quick as a key.
        let cmd = (ease(last.0, cmd.0, 14.0, s.live.dt), ease(last.1, cmd.1, 14.0, s.live.dt), ease(last.2, cmd.2, 12.0, s.live.dt), ease(last.3, cmd.3, 12.0, s.live.dt));
        g.hands = cmd;
        let (a, b, p) = hands(cmd);
        let (a0, b0, p0) = hands(last);
        s.put(pit::STICK, &m.then(&a), &o.then(&a0), flag::OWN, 0, 0.0);
        s.put(pit::LEVER, &m.then(&b), &o.then(&b0), flag::OWN, 0, 0.0);
        s.put(pit::ARM_R, &m.then(&pit::arm(true, a.point(v3(0.022, 0.110, 0.055)))), &o.then(&pit::arm(true, a0.point(v3(0.022, 0.110, 0.055)))), flag::OWN, 0, 0.0);
        s.put(pit::ARM_L, &m.then(&pit::arm(false, b.point(v3(-0.004, 0.185, 0.062)))), &o.then(&pit::arm(false, b0.point(v3(-0.004, 0.185, 0.062)))), flag::OWN, 0, 0.0);
        for side in [1.0f32, -1.0] {
            let q = |p: f32| M34::at(v3(pit::PEDAL_AT.x * side, pit::PEDAL_AT.y, pit::PEDAL_AT.z - 0.045 * p * side));
            s.put(pit::PEDAL, &m.then(&q(p)), &o.then(&q(p0)), flag::OWN, 0, 0.0);
        }
        let mut hang = |mesh: usize, q: (f32, f32, f32)| {
            // Those inside the body are not seen.
            if q.1 < 50.0 {
                let q = M34::at(v3(q.0, q.1, q.2));
                s.put(mesh, &m.then(&q), &o.then(&q), flag::OWN, 0, 0.0);
            }
        };
        for k in 0..2 {
            if g.rail[k] < 0.4 && g.missiles > k as i32 {
                hang(props::MISSILE, own.rails[k]);
            }
        }
        for k in 0..4 {
            if g.rail2[k] < 0.5 && g.specials > k as i32 {
                let q = own.rails[k + 2];
                hang(if abs(q.0) > own.tip.0 - 0.1 { props::MISSILE } else { props::LONG_MISSILE }, q);
            }
        }
    }

    // ------------------------------------------------ others in the air
    // As large as they are in the picture, and not as far as they are away: a glass brings them nearer.
    let glass = g.fov * (1.0 / 0.46);
    for k in 0..CREW {
        let q = &mut g.war.crew[k];
        if k == g.war.own || !q.on {
            continue;
        }
        let far = (q.p - eye).len();
        let (plan, n) = (plan(q.kind), slot(&w.kinds, q.kind) as usize);
        let cg = plan.balance();
        let m = M34 { t: rel(q.p) - q.b.dir(cg), ..q.b };
        let known = !reset && (q.drawn_p - q.p).len() < 200.0;
        let o = if known { M34 { t: old(q.drawn_p) - q.drawn_b.dir(cg), ..q.drawn_b } } else { m };
        if far * glass > SMALL {
            s.put(jet::SIMPLE + n, &m, &o, 0, 0, q.look.burn);
        } else {
            let canard = if plan.taxis < 0.0 { 1.0 } else { -1.0 };
            let pose = |l: &Look| {
                let (up, r) = (clamp(l.load - 1.0, -2.0, 8.0), clamp(l.bank * 0.40, -0.40, 0.40));
                let down = 0.5 * l.gear;
                Pose { slat: 0.04 * up, flap: [0.03 * up + down - r * 0.4, 0.03 * up + down + r * 0.4], ail: [-r, r], tail: [canard * 0.20 * l.pull - r * 0.25, canard * 0.20 * l.pull + r * 0.25], rud: [-0.35 * l.pedal; 2], brake: l.brake, nozzle: max(l.burn, 0.55 * (1.0 - smooth(0.2, 0.7, l.core))), gear: l.gear, burn: l.burn, sweep: l.sweep }
            };
            let (a, b) = (pose(&q.look), pose(if known { &q.drawn } else { &q.look }));
            s.craft(plan, SLOTS[n], &m, &o, &a, &b, 0, far * glass < 420.0);
            if far * glass < 420.0 {
                let seat = |q: V3| (m.then(&M34::at(q)), o.then(&M34::at(q)));
                let (a, b) = seat(v3(0.0, -0.06, plan.bow + 5.72 + if plan.taxis < 0.0 { 0.05 } else { 0.0 }));
                s.put(pit::PILOT, &a, &b, 0, 0, 0.0);
                if plan.seats == 2 {
                    let (a, b) = seat(REAR);
                    s.put(pit::PILOT, &a, &b, 0, 0, 0.0);
                }
            }
        }
    }
    for q in g.war.crew.iter_mut() {
        (q.drawn_p, q.drawn_b) = (q.p, q.b);
        // Surfaces do not jump from one message to the next.
        let k = min(s.live.dt * 9.0, 1.0);
        let (a, b) = (&mut q.drawn, &q.look);
        *a = Look { load: mix(a.load, b.load, k), pull: mix(a.pull, b.pull, k), bank: mix(a.bank, b.bank, k), pedal: mix(a.pedal, b.pedal, k), ..*b };
    }
    for k in 0..JETS {
        let j = &g.war.jets[k];
        if !j.on {
            continue;
        }
        let far = (j.p - eye).len();
        if far > 26000.0 {
            continue;
        }
        let plan = plan(g.war.types[j.kind as usize]);
        let cg = plan.balance();
        let m = M34 { t: rel(j.p) - j.b.dir(cg), ..j.b };
        let o = if reset { m } else { M34 { t: old(j.drawn_p) - j.drawn_b.dir(cg), ..j.drawn_b } };
        if far * glass > SMALL {
            s.put(jet::SIMPLE + j.kind as usize, &m, &o, 0, 0, j.burn);
            continue;
        }
        let l = clamp(j.load - 1.0, -2.0, 8.0);
        let r = clamp(j.roll * 0.10, -0.40, 0.40);
        // Canards turn the other way.
        let canard = if plan.taxis < 0.0 { 1.0 } else { -1.0 };
        let q = Pose { slat: 0.04 * l, flap: [0.03 * l - r * 0.4, 0.03 * l + r * 0.4], ail: [-r, r], tail: [canard * 0.03 * l - r * 0.25, canard * 0.03 * l + r * 0.25], rud: [-r * 0.3, -r * 0.3], brake: 0.0, nozzle: j.burn, gear: 0.0, burn: j.burn, sweep: smooth(210.0, 330.0, j.v.len()) };
        s.craft(plan, SLOTS[j.kind as usize], &m, &o, &q, &q, 0, far * glass < 420.0);
        if far * glass < 420.0 {
            let seat = |q: V3| (m.then(&M34::at(q)), o.then(&M34::at(q)));
            let (a, b) = seat(v3(0.0, -0.06, plan.bow + 5.72 + if plan.taxis < 0.0 { 0.05 } else { 0.0 }));
            s.put(pit::PILOT, &a, &b, 0, 0, 0.0);
            if plan.seats == 2 {
                let (a, b) = seat(REAR);
                s.put(pit::PILOT, &a, &b, 0, 0, 0.0);
            }
        }
    }
    for j in g.war.jets.iter_mut() {
        (j.drawn_p, j.drawn_b) = (j.p, j.b);
    }
    for q in g.war.shots.iter_mut() {
        if q.on {
            let mesh = if q.kind == 0 { props::MISSILE } else { props::LONG_MISSILE };
            // Drawn a little larger than life, or nobody would see it.
            let k = if g.view == view::SHOT { 1.0 } else { 1.35 };
            let m = M34 { t: rel(q.p), ..q.b }.scaled(v3(k, k, k));
            let o = if reset || q.age < 0.05 { m } else { M34 { t: old(q.drawn_p), ..q.drawn_b }.scaled(v3(k, k, k)) };
            s.put(mesh, &m, &o, 0, 0, if q.age > 0.22 && q.age < 3.4 { 1.2 } else { 0.0 });
        }
        (q.drawn_p, q.drawn_b) = (q.p, q.b);
    }
    for q in g.war.chunks.iter_mut() {
        if q.on {
            let back = |b: &M34, t: V3| M34 { t: t - b.dir(q.mid), ..*b };
            let m = back(&q.b, rel(q.p));
            let o = if reset || q.age < 0.05 { m } else { back(&q.drawn_b, old(q.drawn_p)) };
            s.put(q.mesh as usize, &m, &o, flag::BURNT, 0, max(q.fire, 0.0));
        }
        (q.drawn_p, q.drawn_b) = (q.p, q.b);
    }

    // ------------------------------------------------ on the ground
    let still = |p: V3, yaw: f32| (M34::yaw(-yaw, rel(p)), M34::yaw(-yaw, old(p)));
    let time = s.live.time;
    let gone = g.war.sites.iter().filter(|q| q.kind == props::BATTLE).map(|q| q.down).fold(0.0, max);
    // How each car of the train lies on its way.
    let mut cars = [IDENT; SITES];
    for (k, m) in cars.iter_mut().enumerate() {
        if g.war.sites[k].kind == props::TRAIN && g.war.nrail > 0 {
            *m = g.war.car(&g.war.sites[k]);
        }
    }
    for (k, q) in g.war.sites.iter_mut().enumerate() {
        if !q.on && q.down <= 0.0 {
            continue;
        }
        if (q.p - eye).len() > 32000.0 {
            continue;
        }
        let burnt = if q.down > 0.0 { flag::BURNT } else { 0 };
        // The guns of the battleship go down with it.
        let lost = if q.kind == props::GUN { gone } else { q.down };
        let sink = if q.kind == props::SHIP { min(q.down * 0.55, 13.0) } else if q.kind == props::BATTLE || q.kind == props::GUN { min(max(lost - 3.0, 0.0) * 2.2, 90.0) } else if q.kind == props::CORE { HEART } else { 0.0 };
        let ride = if q.kind == props::SHIP { sea::swell(&s.live, q.p.x, q.p.z, 60.0).0 * 0.8 } else { 0.0 };
        let p = q.p + UP * (ride - sink);
        let (mut m, mut o) = still(p, q.yaw);
        if q.kind == props::SHIP {
            // It rides the swell.
            let (_, sx, sz) = sea::swell(&s.live, p.x, p.z, 60.0);
            let (fx, fz) = (sin(q.yaw), -cos(q.yaw));
            let sway = M34::roll(0.018 * sin(time * 0.6) + min(q.down * 0.02, 0.35) - 0.6 * (sz * fx - sx * fz)).then(&M34::pitch(0.007 * sin(time * 0.43) + 0.7 * (sx * fx + sz * fz)));
            m = m.then(&sway);
            o = M34 { t: old(q.drawn_p), ..m };
        }
        if q.flies() || q.kind == props::LAUNCHER {
            o = M34::yaw(-q.drawn_yaw, old(q.drawn_p));
        }
        if q.kind == props::FORT || q.kind == props::TURRET {
            let lean = M34::roll(-0.10);
            (m, o) = (m.then(&lean), o.then(&lean));
        }
        if q.kind == props::GUN {
            o = M34::yaw(-q.drawn_yaw, old(q.drawn_p));
        }
        if q.kind == props::BATTLE {
            // It leans as it goes down.
            o = M34 { t: old(q.drawn_p), ..m };
            let lean = M34::roll(min(max(q.down - 2.0, 0.0) * 0.022, 0.6)).then(&M34::pitch(min(max(q.down - 4.0, 0.0) * 0.006, 0.12)));
            (m, o) = (m.then(&lean), o.then(&lean));
        }
        if q.kind == props::TRAIN {
            let c = cars[k];
            // The engine at the end looks back.
            let c = if q.ends[1].x == 0.0 && q.ends[0].x > 100.0 { M34 { x: -c.x, y: c.y, z: -c.z, t: c.t } } else { c };
            (m, o) = (M34 { t: rel(c.t), ..c }, M34 { t: old(q.drawn_p), ..c });
        }
        if q.kind == props::TURRET || q.kind == props::GUN {
            let r = M34::yaw(-(q.aim - q.yaw), ZERO);
            (m, o) = (m.then(&r), o.then(&r));
        }
        if q.kind == props::HELI {
            // The nose goes down when it hurries.
            let lean = M34::pitch(-0.10 - 0.05 * sin(time * 0.7 + q.reload)).then(&M34::roll(0.05 * sin(time * 0.9)));
            m = m.then(&lean);
            o = o.then(&lean);
            for (mesh, hub, turn, side) in [(props::ROTOR, v3(0.0, 2.85, 0.0), 31.0f32, false), (props::TAIL_ROTOR, v3(0.32, 2.5, 10.2), 90.0, true)] {
                let at = |t: f32| {
                    let r = M34::yaw(t * turn, ZERO);
                    M34 { t: hub, ..if side { M34::roll(0.5 * PI).then(&r) } else { r } }
                };
                s.put(mesh, &m.then(&at(time)), &o.then(&at(time - s.live.dt)), flag::GROUND, 0, 0.0);
            }
        }
        let fast = v3(q.v.x, 0.0, q.v.z).len();
        if (q.kind == props::SHIP || q.kind == props::BATTLE) && q.down <= 0.0 && fast > 1.0 && (s.live.nwakes as usize) < WAKES {
            let n = s.live.nwakes as usize * 2;
            let (half, wide) = if q.kind == props::SHIP { (75.0, 9.2) } else { (0.5 * props::KEEL, 27.0) };
            s.live.wakes[n] = [q.p.x, q.p.z, q.v.x / fast, q.v.z / fast];
            s.live.wakes[n + 1] = [half, wide, fast, min(fast * 0.12, 1.0)];
            s.live.nwakes += 1;
        }
        q.drawn_yaw = q.yaw;
        q.drawn_p = p;
        let glow = max(1.0 - q.down * 0.02, 0.2);
        let mesh = match q.kind {
            props::LAUNCHER => props::TRUCK,
            props::RADAR => props::RADOME,
            props::HANGAR => props::SHED,
            props::DEPOT => props::TANKS,
            props::SHIP => props::FRIGATE,
            props::HELI => props::HELI_M,
            props::CRUISE => props::CRUISE_M,
            props::CORE => spots::CORE,
            props::BOMBER => props::BOMBER_M,
            props::FORT => props::FORT_M,
            props::TURRET => props::TURRET_M,
            props::BATTLE => props::BATTLE_M,
            props::GUN => props::GUN_M,
            props::TRAIN => props::CARS + (q.ends[1].x as usize).min(3),
            _ => props::TOWER_M,
        };
        // Those that fly have shadows and mirrors on them like aircraft.
        s.put(mesh, &m, &o, burnt | if q.kind >= props::BOMBER { 0 } else { flag::GROUND }, 0, glow);
        if q.kind == props::LAUNCHER {
            let r = M34::at(v3(0.0, 1.95, 1.4)).then(&M34::yaw(-(q.aim - q.yaw), ZERO));
            s.put(props::TUBES, &m.then(&r), &o.then(&r), burnt | flag::GROUND, 0, glow);
        }
        if q.kind == props::RADAR && q.down <= 0.0 {
            let r = |t: f32| M34 { t: v3(-4.0, 8.0, 0.0), ..M34::yaw(t * 1.1, ZERO) };
            s.put(props::DISH, &m.then(&r(time)), &o.then(&r(time - s.live.dt)), flag::GROUND, 0, 0.0);
        }
    }
    // The way of the train: near the eye piece by piece, and in longer pieces far away.
    if g.war.nrail > 1 {
        let mut k = 0;
        while k + 1 < g.war.nrail {
            let a = g.war.rail[k];
            let far = (a - eye).len();
            let long = if far > 1900.0 && k & 3 == 0 && k + 4 < g.war.nrail { 4 } else { 1 };
            let b = g.war.rail[k + long];
            k += long;
            if far > 11_000.0 {
                continue;
            }
            let mid = (a + b) * 0.5;
            let ground = height(land, mid.x, mid.z);
            let turn = M34::facing(b - a, UP);
            let sunk = UP * if far > 2500.0 { let d = mid - eye; (d.x * d.x + d.z * d.z) * land::ROUND } else { 0.0 };
            let mesh = if long == 4 { props::FAR_M } else if mid.y - ground > 6.5 { props::DECK_M } else { props::BANK_M };
            s.put(mesh, &M34 { t: rel(mid) - sunk, ..turn }, &M34 { t: old(mid) - sunk, ..turn }, flag::GROUND, 0, 0.0);
            if mid.y - ground > if long == 1 { 6.5 } else { 11.0 } {
                let p = M34 { t: ZERO, ..M34::facing(v3(b.x - a.x, 0.0, b.z - a.z), UP) }.scaled(v3(1.0, mid.y - ground + 6.0, 1.0));
                let top = mid - UP * if long == 1 { 2.8 } else { 11.0 };
                s.put(props::PIER_M, &M34 { t: rel(top) - sunk, ..p }, &M34 { t: old(top) - sunk, ..p }, flag::GROUND, 0, 0.0);
            }
        }
    }
    for k in 0..town::PARTS {
        // The earth is round, and each part of the city sinks as much as the ground under it.
        let mid = w.town.mids[k];
        let d = mid - eye;
        let at = town::ORIGIN - UP * ((d.x * d.x + d.z * d.z) * land::ROUND);
        let (a, b) = still(at, 0.0);
        s.put(town::MESH + k, &a, &b, if w.town.real { flag::GROUND } else { flag::GROUND | flag::TOWN }, 0, 0.0);
    }
    // Everything that stands or moves outside the city.
    for k in 0..w.town.out.n {
        let q = &w.town.out.list[k];
        let d = q.m.t - eye;
        let far = d.len();
        if far > q.far {
            continue;
        }
        let sink = if far > 2500.0 { UP * ((d.x * d.x + d.z * d.z) * land::ROUND) } else { ZERO };
        let (mut m, mut o) = (M34 { t: rel(q.m.t) - sink, ..q.m }, M34 { t: old(q.m.t) - sink, ..q.m });
        if q.kind == 1 {
            let at = |t: f32| M34::roll(t * 1.15 + k as f32 * 1.7);
            m = m.then(&at(time));
            o = o.then(&at(time - s.live.dt));
        } else if q.kind == 2 {
            let at = |t: f32| UP * (6.0 * sin(t * 0.21 + k as f32)) + v3(sin(t * 0.09 + k as f32 * 2.0), 0.0, cos(t * 0.07 + k as f32)) * 9.0;
            m.t = m.t + at(time);
            o.t = o.t + at(time - s.live.dt);
        } else if q.kind == 3 {
            let a = 0.6 + time * 0.012;
            let look = M34::facing(v3(cos(0.9) * sin(a), sin(0.9), -cos(0.9) * cos(a)), UP);
            (m, o) = (M34 { t: m.t, ..look }, M34 { t: o.t, ..look });
        }
        s.put(q.mesh as usize, &m, &o, flag::GROUND, 0, 0.0);
    }
    let mut moves = |s: &mut Stage, mesh: usize, reach: f32, now: (V3, f32), was: (V3, f32)| {
        if (now.0 - eye).len() < reach {
            s.put(mesh, &M34::yaw(-now.1, rel(now.0)), &M34::yaw(-was.1, old(was.0)), flag::GROUND, 0, 0.0);
        }
    };
    let last = time - s.live.dt;
    let island = !w.town.real;
    for k in 0..if island { 5 } else { 0 } {
        let (p, yaw) = spots::freighter(k, time);
        moves(&mut s, spots::CARGO, 24_000.0, (p, yaw), spots::freighter(k, last));
        if (p - eye).len() < 7000.0 && (s.live.nwakes as usize) < WAKES {
            let n = s.live.nwakes as usize * 2;
            s.live.wakes[n] = [p.x, p.z, sin(yaw), -cos(yaw)];
            s.live.wakes[n + 1] = [100.0, 14.0, 9.0, 0.9];
            s.live.nwakes += 1;
        }
    }
    for k in 0..3 {
        moves(&mut s, spots::LINER, 30_000.0, spots::liner(k, time), spots::liner(k, last));
    }
    if island {
        moves(&mut s, spots::BLIMP, 20_000.0, spots::blimp(time), spots::blimp(last));
    }
    // Aircraft that wait on the carrier's deck.
    let m = spots::carrier();
    if island && (m.t - eye).len() < 7000.0 {
        for (x, z, a) in [(-27.0f32, 62.0f32, 0.9f32), (-28.0, 40.0, 0.9), (-28.0, 18.0, 0.9), (26.0, 66.0, -0.9), (25.0, -24.0, -0.9), (24.0, -46.0, -0.9)] {
            let q = m.then(&M34::yaw(a, v3(x, spots::DECK.0 + 2.35, z)));
            let rest = Pose { slat: 0.0, flap: [0.3; 2], ail: [0.0; 2], tail: [0.12; 2], rud: [0.0; 2], brake: 0.0, nozzle: 0.5, gear: 1.0, burn: 0.0, sweep: 1.0 };
            s.craft(own, 0, &M34 { t: rel(q.t), ..q }, &M34 { t: old(q.t), ..q }, &rest, &rest, flag::GROUND, false);
        }
    }
    // The next gates of a course.
    for k in g.gate..(g.gate + 4).min(g.ngates) {
        let (p, d) = (g.gates[k as usize], game::gate_way(g, k as usize));
        let q = M34::facing(d, UP);
        if land::inside(land, p).is_none() {
            s.put(if k == g.gate { spots::RING } else { spots::RING_FAR }, &M34 { t: rel(p), ..q }, &M34 { t: old(p), ..q }, flag::GROUND, 0, 0.0);
        }
    }
    for (k, q) in g.war.scars.iter().enumerate() {
        s.live.scars[k] = [q.0.x, q.0.y, q.0.z, q.1];
    }
    if island {
        traffic(&mut s, eye, time, land);
    }
    scatter(&mut s, eye, land);
    let c = &PLACES[PORT];
    let (a, b) = still(v3(c.x * 1000.0, c.high, c.z * 1000.0), c.turn);
    if island {
        s.put(props::PORT_M, &a, &b, flag::GROUND, 0, 0.0);
    }
    for (k, n) in if island { [(HOME, 5), (BASE, 0)] } else { [(HOME, 0); 2] } {
        if !island {
            break;
        }
        let q = &PLACES[k];
        let (sn, cs) = (sin(q.turn), cos(q.turn));
        let at = |a: f32, b: f32| {
            let (x, z) = (q.x * 1000.0 + a * sn + b * cs, q.z * 1000.0 - a * cs + b * sn);
            v3(x, max(height(land, x, z), q.high), z)
        };
        let (a, b) = still(at(120.0, 520.0), q.turn);
        s.put(props::TOWER_M, &a, &b, flag::GROUND, 0, 0.0);
        for i in 0..n {
            let (a, b) = still(at(-560.0 + 105.0 * i as f32, 490.0), q.turn + 0.5 * PI);
            s.put(props::SHED, &a, &b, flag::GROUND, 0, 0.0);
            let p = at(-560.0 + 34.0 * i as f32, 375.0);
            if (p - eye).len() < 6000.0 {
                let (a, b) = still(p + UP * 1.05, q.turn - 0.5 * PI);
                let rest = Pose { slat: 0.0, flap: [0.3; 2], ail: [0.0; 2], tail: [0.12; 2], rud: [0.0; 2], brake: 0.0, nozzle: 0.5, gear: 1.0, burn: 0.0, sweep: 1.0 };
                let up = M34::at(v3(0.0, 1.30, 0.0));
                s.craft(own, 0, &a.then(&up), &b.then(&up), &rest, &rest, flag::GROUND, true);
            }
        }
    }
    s.live.close(s.bench);
    smoke(w);
    report(w);
}

/// Calls `f` for every flying car within `reach`, with its place, its way and a number of its own.
fn flyers(eye: V3, time: f32, reach: f32, mut f: impl FnMut(V3, f32, u32)) {
    let c = town::ORIGIN;
    for along in 0..2 {
        let (across, down, mid, wide) = if along == 0 { (eye.x, eye.z, c.x, 3600.0) } else { (eye.z, eye.x, c.z, 3300.0) };
        let step = 8.0 * BLOCK;
        for k in ((across - reach) / step).ceil() as i32..=((across + reach) / step).floor() as i32 {
            let middle = k as f32 * step;
            if abs(middle - mid) > wide {
                continue;
            }
            for (n, y) in town::LANES.iter().enumerate() {
                for way in [-1.0f32, 1.0] {
                    let side = middle + way * (33.0 + 3.0 * (n & 1) as f32) * if along == 0 { -1.0 } else { 1.0 };
                    // Where they cross, one direction flies above the other.
                    let y = town::LEVEL + y + along as f32 * 26.0;
                    let run = time * way * (30.0 + 9.0 * n as f32);
                    let gap = 38.0;
                    for i in ((down - reach - run) / gap).ceil() as i32..=((down + reach - run) / gap).floor() as i32 {
                        let h = hash2(i * 17 + n as i32 * 101, k * 13 + along * 7000 + way as i32);
                        if h & 255 > 150 {
                            continue;
                        }
                        let go = i as f32 * gap + run + (h >> 8 & 15) as f32;
                        let (x, z) = if along == 0 { (side, go) } else { (go, side) };
                        if abs(x - c.x) > 3900.0 || abs(z - c.z) > 3500.0 {
                            continue;
                        }
                        let p = v3(x + (h >> 12 & 7) as f32 * 0.4, y + (h >> 16 & 15) as f32 * 0.5, z);
                        f(p, if along == 0 { if way > 0.0 { PI } else { 0.0 } } else if way > 0.0 { 0.5 * PI } else { -0.5 * PI }, h >> 20);
                    }
                }
            }
        }
    }
}
/// Cars on the streets around the eye. Each lane is a row of places that moves along; some places hold a car.
fn traffic(s: &mut Stage, eye: V3, time: f32, land: &land::Land) {
    let reach = 620.0;
    if eye.y > 700.0 || town::shore(eye.x, eye.z) > 4500.0 {
        return;
    }
    let most = if s.live.mode & 2 != 0 { 46 } else { 150 };
    let mut n = 0;
    let (anchor, off, old) = (s.live.anchor, s.live.off, s.live.step);
    let mut found: [(f32, V3, f32, f32, u32); 400] = [(0.0, ZERO, 0.0, 0.0, 0); 400];
    for along in 0..2 {
        // Streets that run north to south, then those that run west to east.
        let (across, down) = if along == 0 { (eye.x, eye.z) } else { (eye.z, eye.x) };
        let (a, b) = (((across - reach) / BLOCK).ceil() as i32, ((across + reach) / BLOCK).floor() as i32);
        for k in a..=b {
            let road = town::road(k);
            let lanes = if road > 20.0 { 5 } else if road > 10.0 { 3 } else { 1 };
            let middle = k as f32 * BLOCK;
            let half = (reach * reach - (across - middle) * (across - middle)).sqrt();
            for lane in 0..lanes * 2 {
                let way = if lane % 2 == 0 { 1.0 } else { -1.0 };
                let (place, gap) = (((lane / 2) as f32 + 0.5) * 3.5 + if road > 20.0 { 3.0 } else { 0.0 }, 34.0);
                // They drive on the right.
                let side = middle + place * way * if along == 0 { -1.0 } else { 1.0 };
                let run = time * way * (11.0 + 2.0 * (lane / 2) as f32);
                let (i0, i1) = (((down - half - run) / gap).ceil() as i32, ((down + half - run) / gap).floor() as i32);
                for i in i0..=i1 {
                    let h = hash2(i * 31 + lane, k * 7 + along * 5000);
                    if h & 255 > if lanes > 1 { 105 } else { 60 } || n >= 400 {
                        continue;
                    }
                    let go = i as f32 * gap + run + (h >> 8 & 15) as f32;
                    let (x, z) = if along == 0 { (side, go) } else { (go, side) };
                    let bridge = along == 0 && town::bridge(k) && k & 7 == 0;
                    let shore = town::shore(x, z);
                    if shore < 44.0 && !bridge {
                        continue;
                    }
                    let y = if bridge { max(town::deck(x, z), town::LEVEL) } else { height(land, x, z) };
                    if !bridge && abs(y - town::LEVEL) > 1.0 {
                        continue;
                    }
                    let p = v3(x, y + 0.02, z);
                    let yaw = if along == 0 { if way > 0.0 { PI } else { 0.0 } } else if way > 0.0 { 0.5 * PI } else { -0.5 * PI };
                    // On a ramp it leans with the road.
                    let tip = if bridge { atan2(town::deck(x, z + way * 3.0) - town::deck(x, z - way * 3.0), 6.0) } else { 0.0 };
                    let mesh = if h >> 16 & 15 == 0 { props::BUS } else { props::CAR + if h >> 20 & 15 < 7 { 0 } else if h >> 20 & 15 < 13 { 1 } else if h >> 20 & 1 == 0 { 2 } else { 3 } };
                    found[n] = ((p - eye).len(), p, yaw, tip, mesh as u32);
                    n += 1;
                }
            }
        }
    }
    // Those that fly keep to lanes along the boulevards, near the houses, so that the middle is free.
    if eye.y < 1300.0 {
        let reach = if s.live.mode & 2 != 0 { 300.0 } else { 460.0 };
        flyers(eye, time, reach, |p, yaw, h| {
            if n < 400 {
                let far = (p - eye).len();
                if far < reach {
                    found[n] = (far, p, yaw, 0.0, (props::CAR + (h % 4) as usize) as u32);
                    n += 1;
                }
            }
        });
    }
    // The nearest ones, when there are too many.
    let mut far = reach;
    while n > most && far > 60.0 {
        far *= 0.93;
        if found[..n].iter().filter(|q| q.0 < far).count() <= most {
            break;
        }
    }
    for q in &found[..n] {
        if q.0 > far {
            continue;
        }
        let m = M34 { t: (q.1 - anchor) - off, ..M34::yaw(-q.2, ZERO).then(&M34::pitch(q.3)) };
        let speed = -m.z * (13.0 * s.live.dt);
        s.put(q.4 as usize, &m, &M34 { t: m.t + old - speed, ..m }, flag::GROUND, 0, 0.0);
    }
}

/// Trees, bushes and stones around the eye when it is low. They stand on a grid that is shaken up, always in the same
/// place. Those farther away are simpler, and the farthest grow out of the ground, so that none springs up.
fn scatter(s: &mut Stage, eye: V3, land: &land::Land) {
    let base = max(height(land, eye.x, eye.z), 0.0);
    let small = s.live.mode & 2 != 0;
    let reach = if small { 200.0 } else { 390.0 };
    if eye.y - base > 520.0 || s.live.indoors > 0.5 {
        return;
    }
    // More of them ahead than behind.
    let ahead = -s.live.cam.z;
    let mid = eye + v3(ahead.x, 0.0, ahead.z).norm() * (reach * 0.55);
    const STEP: f32 = 17.0;
    let n = (reach / STEP) as i32;
    let (ci, cj) = ((mid.x / STEP).floor() as i32, (mid.z / STEP).floor() as i32);
    let c = &land.chart;
    let (anchor, off, old) = (s.live.anchor, s.live.off, s.live.step);
    let most = if small { 110 } else { 420 };
    let mut count = 0;
    for ring in 0..=n {
        // From the middle outwards, so that the nearest are there when there are too many.
        for k in 0..max(8.0 * ring as f32, 1.0) as i32 {
            let side = 2 * ring;
            let (i, j) = if ring == 0 { (0, 0) } else if k < side { (k - ring, -ring) } else if k < 2 * side { (ring, k - side - ring) } else if k < 3 * side { (3 * side - k - ring, ring) } else { (-ring, 4 * side - k - ring) };
            let (i, j) = (ci + i, cj + j);
            let h = hash2(i, j);
            let (x, z) = ((i as f32 + unit(h)) * STEP, (j as f32 + unit(h.wrapping_mul(0x9E37_79B1))) * STEP);
            // Woods and clearings, and now and then a tree by itself.
            let thick = land::growth(land, x, z);
            // Where there are fields only a few are left, as the card paints it.
            let n = land::upward(land, x, z, 20.0);
            let g = height(land, x, z);
            let thick = thick - 0.13 * smooth(0.030, 0.010, 1.0 - n.y) * smooth(190.0, 130.0, g) * smooth(3.0, 9.0, g);
            let dice = (h >> 4 & 255) as f32 * (1.0 / 255.0);
            if dice > smooth(0.500, 0.560, thick) * mix(0.94, 0.10, c.dry) + 0.055 || count >= most {
                continue;
            }
            let y = height(land, x, z);
            let (a, b) = (height(land, x + 9.0, z) - y, height(land, x, z + 9.0) - y);
            if y < 5.0 || y > 1500.0 - 0.4 * c.cold || a * a + b * b > 40.0 || c.real == 0 && town::shore(x, z) < 60.0 || c.real != 0 && (if max(abs(x), abs(z)) < land::TOWN - 8.0 { land::paved(land, x, z).0 > 0.2 || land::wetness(land, x, z) > 0.07 && thick < 0.5 } else { land::wetness(land, x, z) > 0.07 }) {
                continue;
            }
            let free = |q: &Place, wide: f32| {
                let (sn, cs) = (sin(q.turn), cos(q.turn));
                let (dx, dz) = (x - q.x * 1000.0, z - q.z * 1000.0);
                abs(dx * sn - dz * cs) > q.long * 1000.0 * wide || abs(dx * cs + dz * sn) > q.wide * 1000.0 * wide
            };
            if c.real != 0 && y + c.cold > 850.0 {
                continue;
            }
            if c.real != 0 && c.places.iter().any(|q| q.long > 0.0 && !free(q, 1.1)) {
                continue;
            }
            if c.real == 0 && (!free(&PLACES[HOME], 1.0) || !free(&PLACES[CITY], 1.0) || !free(&PLACES[BASE], 1.0) || !free(&PLACES[PORT], 1.0) || c.places[5..].iter().any(|q| !free(q, 1.05))) {
                continue;
            }
            let p = v3(x, y, z);
            let far = (p - eye).len();
            let grow = smooth(reach * 1.5, reach * 1.05, far);
            if grow <= 0.02 {
                continue;
            }
            let near = far < if small { 60.0 } else { 130.0 };
            let kind = h >> 12 & 15;
            let firs = c.cold > 500.0 || y > 380.0 - 0.2 * c.cold + 200.0 * (thick - 0.5);
            let mesh = if c.dry > 0.5 { if kind < 7 { props::ROCK } else { props::BUSH } } else if kind == 0 { props::ROCK } else if firs { (if c.cold > 1500.0 { props::FIR_SNOW } else { props::FIR }) + !near as usize } else if kind == 1 { props::BUSH } else { props::OAK + !near as usize };
            let size = grow * (0.72 + 0.62 * unit(h.wrapping_mul(0x85EB_CA77)));
            let m = M34::yaw(unit(h >> 3) * TAU, (p - anchor) - off).scaled(v3(size, size, size));
            s.put(mesh, &m, &M34 { t: m.t + old, ..m }, flag::GROUND, 0, 0.0);
            count += 1;
        }
    }
}

// ---------------------------------------------------------------- smoke and flames
fn rel_to(p: V3, anchor: V3, off: V3) -> V3 {
    (p - anchor) - off
}
fn smoke(w: &mut World) {
    let World { live: l, bench, game: g, .. } = w;
    let (anchor, off) = (g.anchor, g.off);
    let rel = |p: V3| (p - anchor) - off;
    let ahead = -l.cam.z;
    let own = plan(g.me.kind);
    let cg = own.balance();
    let mut n = 0usize;
    let light = l.sunny * 0.155 + l.sky_up * 0.75;
    let hazy = l.sky_side * 0.85;
    // Smoke against the sun shines.
    let sun = l.sun;
    let lit = |d: V3, far: f32, c: V3| {
        let k = max(d.dot(sun), 0.0);
        let t = exp_neg(far * (1.0 / 26000.0));
        c * (light + l.sunny * (0.24 * k * k * k * k)) * t + hazy * (1.0 - t)
    };
    // Those farthest away come first; so they are gathered with their distances.
    let sort = &mut bench.sort;
    let mut add = |l: &mut [Puff; MAX_PUFFS], q: Puff, far: f32| {
        if n < MAX_PUFFS {
            l[n] = q;
            sort.lo[n].x = far;
            n += 1;
        }
    };
    let blank = Puff { p: ZERO, size: 1.0, to: ZERO, kind: 0, color: ONE, alpha: 1.0, seed: 0.0, heat: 0.0, spin: 0.0, pad: 0.0 };
    let puffs = &mut w.spare;
    // Flames of the burners.
    let mut flame = |puffs: &mut [Puff; MAX_PUFFS], m: &M34, plan: &Plan, burn: f32, seed: f32| {
        if burn < 0.03 {
            return;
        }
        for s in [1.0f32, -1.0] {
            if plan.pipes == 1 && s < 0.0 {
                continue;
            }
            let a = m.point(v3(plan.pipe.0 * s, plan.pipe.1, plan.pipe.2 + 0.55));
            let long = 2.4 + 5.6 * burn;
            let b = a + m.z * long;
            if ahead.dot(a) > 0.3 || ahead.dot(b) > 0.3 {
                add(puffs, Puff { p: a, to: b, size: 0.95 * plan.bore, kind: puff::FLAME, color: v3(1.0, 0.40, 0.14), alpha: 1.0, heat: 1.6 + 2.2 * burn, seed: seed + s * 0.21 + 0.3, ..blank }, a.len());
                add(puffs, Puff { p: a - m.z * 0.3, size: 1.9 * burn, kind: puff::GLOW, color: v3(5.0, 2.2, 0.9), alpha: burn, ..blank }, a.len() + 0.1);
            }
        }
    };
    if g.alive {
        let m = M34 { t: rel(g.me.p) - g.me.b.dir(cg), ..g.me.b };
        flame(puffs, &m, own, g.me.burn, 0.0);
        let q = own.pipe;
        l.hot_at = [m.point(v3(q.0, q.1, q.2 + 0.4)), m.point(v3(-q.0, q.1, q.2 + 0.4))];
        l.hot_to = m.z;
    }
    l.hot = if g.alive && g.view != view::PIT && g.view != view::NOSE && g.view != view::SHOT { g.me.core * 0.65 + g.me.burn * 0.55 } else { 0.0 };
    for (k, j) in g.war.jets.iter().enumerate() {
        if j.on && (j.p - g.me.p).len() < 9000.0 {
            let p = plan(g.war.types[j.kind as usize]);
            let m = M34 { t: rel(j.p) - j.b.dir(p.balance()), ..j.b };
            flame(puffs, &m, p, j.burn, 0.17 * k as f32);
        }
    }
    for (k, q) in g.war.crew.iter().enumerate() {
        if q.on && k != g.war.own && (q.p - g.me.p).len() < 9000.0 {
            let p = plan(q.kind);
            let m = M34 { t: rel(q.p) - q.b.dir(p.balance()), ..q.b };
            flame(puffs, &m, p, q.look.burn, 0.11 * k as f32 + 0.05);
        }
    }
    for (k, s) in g.war.shots.iter().enumerate() {
        // The one that carries the camera would only blind it.
        if g.view == view::SHOT && k as i32 == g.follow {
            continue;
        }
        if s.on && s.age > 0.22 && s.age < 3.4 {
            let a = rel(s.p) + s.b.z * 1.6;
            if ahead.dot(a) > 0.4 {
                add(puffs, Puff { p: a, to: a + s.b.z * 2.6, size: 0.30, kind: puff::FLAME, color: v3(1.0, 0.62, 0.30), alpha: 1.0, heat: 9.0, seed: 0.4, ..blank }, a.len());
                add(puffs, Puff { p: a, size: 2.6, kind: puff::GLOW, color: v3(16.0, 9.0, 4.2), alpha: 1.0, ..blank }, a.len() - 0.1);
            }
        }
    }
    // Lamps along the runways of a real airport, green where they begin and red where they end.
    if l.night > 0.1 && w.town.real {
        for q in w.land.chart.places.iter() {
            let (mid, half) = (v3(q.x * 1000.0, q.high + 0.8, q.z * 1000.0), q.long * 1000.0);
            if half <= 0.0 || (mid - g.me.p).len() > 11_000.0 {
                continue;
            }
            let (go, side) = (v3(sin(q.turn), 0.0, -cos(q.turn)), v3(cos(q.turn), 0.0, sin(q.turn)));
            let n = (half / 45.0) as i32;
            for k in -n..=n {
                for s in [-1.0f32, 1.0] {
                    let a = rel(mid + go * (half * k as f32 / n as f32) + side * (25.0 * s));
                    if ahead.dot(a) > 1.0 {
                        let end = k == n || k == -n;
                        let color = if !end { v3(5.0, 4.2, 2.8) } else if (k > 0) == (ahead.dot(go) > 0.0) { v3(8.0, 0.6, 0.3) } else { v3(0.6, 7.0, 1.5) };
                        add(puffs, Puff { p: a, size: 0.8 + a.len() * 0.0013, kind: puff::GLOW, color: color * l.night, alpha: 1.0, ..blank }, a.len() - 2.0);
                    }
                }
            }
        }
    }
    // Red lights on the highest roofs, one after the other.
    if l.night > 0.1 && (if w.town.real { ZERO } else { town::ORIGIN } - g.me.p).len() < 14000.0 {
        for (k, q) in w.town.tips[..w.town.ntips].iter().enumerate() {
            let a = rel(*q);
            let on = smooth(0.55, 0.75, sin(l.time * 2.6 + k as f32 * 1.7));
            if on > 0.02 && ahead.dot(a) > 1.0 {
                add(puffs, Puff { p: a, size: 2.2 + a.len() * 0.0016, kind: puff::GLOW, color: v3(9.0, 0.7, 0.3) * (l.night * on), alpha: 1.0, ..blank }, a.len() - 2.0);
            }
        }
    }
    // Chains of light along the cables of great bridges.
    if l.night > 0.1 && w.town.real {
        for q in &w.town.works[..(w.town.nworks as usize).min(works::WORKS)] {
            let mut k = 0;
            while let Some(p) = works::light(q, k) {
                k += 1;
                let a = rel(p);
                if ahead.dot(a) > 1.0 && a.len() < 11_000.0 {
                    add(puffs, Puff { p: a, size: 0.55 + a.len() * 0.0010, kind: puff::GLOW, color: v3(6.0, 4.6, 2.6) * l.night, alpha: 1.0, ..blank }, a.len() - 2.0);
                }
            }
        }
    }
    // Flames over the oil field, and the light on the cape.
    for k in 0..w.town.out.n {
        let q = &w.town.out.list[k];
        let mesh = q.mesh as usize;
        if mesh != spots::RIG && mesh != spots::LIGHT || (q.m.t - g.me.p).len() > 24_000.0 {
            continue;
        }
        let a = rel(q.m.point(if mesh == spots::RIG { v3(-92.0, 76.0, -52.0) } else { v3(0.0, 47.0, 0.0) }));
        if ahead.dot(a) < 1.0 {
            continue;
        }
        if mesh == spots::RIG {
            let f = 0.85 + 0.15 * sin(l.time * 13.0 + k as f32) * sin(l.time * 7.7);
            add(puffs, Puff { p: a, to: a + v3(5.0, 15.0 * f, 2.0), size: 2.8, kind: puff::FLAME, color: v3(1.0, 0.42, 0.12), alpha: 1.0, heat: 2.6 * f, seed: 0.3 + 0.1 * k as f32, ..blank }, a.len());
            add(puffs, Puff { p: a + UP * 7.0, size: 15.0 * f, kind: puff::GLOW, color: v3(4.0, 1.7, 0.5), alpha: 1.0, ..blank }, a.len() - 1.0);
        } else {
            let on = smooth(0.90, 1.0, sin(l.time * 1.1));
            add(puffs, Puff { p: a, size: 6.0 + a.len() * 0.002, kind: puff::GLOW, color: v3(14.0, 12.0, 8.0) * on, alpha: 1.0, ..blank }, a.len() - 4.0);
        }
    }
    // Lamps of the flying cars, as far as one can tell them apart.
    let eye = l.cam.t;
    if l.night > 0.1 && eye.y < 2600.0 && !w.town.real {
        let time = l.time;
        flyers(eye, time, if l.mode & 2 != 0 { 1300.0 } else { 2300.0 }, |p, yaw, h| {
            let a = rel(p);
            let far = a.len();
            if ahead.dot(a) < 2.0 || far < 5.0 {
                return;
            }
            let go = v3(sin(yaw), 0.0, -cos(yaw));
            let size = 0.55 + far * 0.0011;
            let on = l.night * smooth(2300.0, 1500.0, far);
            // From ahead one sees white, from behind red.
            let to = go.dot(a) / far;
            let c = if to < 0.0 { v3(3.2, 3.0, 2.6) } else { v3(3.4, 0.25, 0.12) };
            add(puffs, Puff { p: a + go * if to < 0.0 { 2.4 } else { -2.4 }, size, kind: puff::GLOW, color: c * (on * (0.35 + 0.65 * abs(to))), alpha: 1.0, ..blank }, far - 2.5);
            if h & 3 == 0 {
                let c = [v3(0.1, 1.6, 2.2), v3(2.2, 0.2, 1.0)][(h >> 2 & 1) as usize];
                add(puffs, Puff { p: a - UP * 0.4, size: size * 1.5, kind: puff::GLOW, color: c * (on * 0.5), alpha: 1.0, ..blank }, far - 2.0);
            }
        });
    }
    // Mist over the wings where the air is thin and cold: under load, and around the speed of sound.
    if g.alive {
        let c = &g.me;
        let wet = smooth(5200.0, 1500.0, c.p.y);
        let pulled = smooth(4.6, 8.2, abs(c.load)) * wet;
        let cone = smooth(0.945, 0.985, c.mach) * smooth(1.045, 1.0, c.mach) * wet * smooth(5000.0, 1200.0, c.p.y);
        let m = M34 { t: rel(c.p) - c.b.dir(cg), ..c.b };
        if pulled > 0.02 {
            for k in 0..46 {
                let h = hash2(k, 3);
                let (a, b, e) = (unit(h), unit(h.wrapping_mul(0x9E3779B1)), unit(h.wrapping_mul(0x85EBCA77)));
                let s = if k & 1 == 0 { 1.0 } else { -1.0 };
                let t = fract(b + l.time * (5.0 + 3.0 * e));
                let x = mix(own.root.0 - 0.8, own.tip.0 - 0.55, a);
                let z = mix(own.root.1 - 0.2, own.tip.1 - 0.35, a) + 0.3 + t * mix(own.root.2 - own.root.1 - 0.4, own.tip.2 - own.tip.1 + 0.4, a);
                let q = m.point(v3(x * s, own.wy + 0.28 + 0.34 * e + 0.25 * t, z));
                let far = q.len();
                let size = 0.55 + 0.75 * t + 0.35 * e;
                let v = pulled * smooth(0.0, 0.15, t) * smooth(1.0, 0.5, t) * (0.16 + 0.22 * e);
                add(puffs, Puff { p: q - c.b.z * (1.6 * size), to: q + c.b.z * (2.4 * size), size: size * 0.95, kind: puff::MIST, color: lit(q * (1.0 / far), far, v3(0.95, 0.96, 0.98)), alpha: v, seed: a * 7.0 + t * 0.3, ..blank }, far);
            }
        }
        if cone > 0.02 {
            for k in 0..44 {
                let a = TAU * k as f32 / 22.0;
                let h = unit(hash2(k, 11));
                let r = if k < 22 { 3.1 } else { 5.0 };
                let q = m.point(v3(cos(a) * r, sin(a) * r * 0.72, if k < 22 { 1.6 } else { 3.6 } + 0.8 * h));
                let far = q.len();
                add(puffs, Puff { p: q, size: 1.9, kind: puff::VAPOR, color: lit(q * (1.0 / far), far, v3(0.95, 0.96, 0.98)), alpha: 0.42 * cone, seed: h * 5.0 + l.time * 0.7, spin: a, ..blank }, far);
            }
        }
        if g.flow {
            // The threads are counted from where the strips are.
            let m = M34 { t: rel(c.p) - c.b.dir(CG), ..c.b };
            stream(l, c, &m, &blank, puffs, &mut add);
        }
    }
    // Drops around the eye. They hang in a box that goes along with it and repeats, and are drawn as long as they move
    // while a picture is taken. Without rain there are motes, which only show at speed.
    let falling = l.rain;
    let motes = l.rush * smooth(0.25, 0.8, l.rush) * (1.0 - falling) * (1.0 - l.night * 0.5);
    if falling > 0.02 || motes > 0.02 {
        let small = l.mode & 2 != 0;
        let (count, side) = if falling > 0.02 { (if small { 400 } else { 1500 }, if l.snow > 0.5 { 30.0f32 } else { 25.0 }) } else { (if small { 40 } else { 110 }, 56.0) };
        let drop = if falling > 0.02 { g.war.wind * 0.8 - UP * if l.snow > 0.5 { 2.6 } else { 10.5 } } else { ZERO };
        let eye = l.cam.t;
        let mid = ahead * (side * 0.38);
        let moved = if g.alive && view::own(g.view) && g.view != view::PASS { g.me.v } else { l.step * (1.0 / max(l.dt, 0.004)) };
        let rel = drop - moved;
        let speed = max(rel.len(), 0.1);
        // Longer than a real shutter would make them, or they would be dots between two pictures.
        let long = clamp(speed * if falling > 0.02 { 0.0110 } else { 0.0120 }, 0.10, 3.4);
        let way = rel * (1.0 / speed);
        let gray = l.sky_side * 0.42 + l.sky_up * 0.20 + l.sunny * 0.012;
        let gray = gray + v3(0.030, 0.022, 0.034) * (l.night * 1.4);
        let own = M34 { t: rel_to(g.me.p, anchor, off) - g.me.b.dir(cg), ..g.me.b };
        for k in 0..count {
            let h = hash2(k, 77);
            let (a, b, c) = (unit(h), unit(h.wrapping_mul(0x9E37_79B1)), unit(h.wrapping_mul(0x85EB_CA77)));
            let wrap = |a: f32, eye: f32, v: f32, mid: f32| {
                let q = a + (v * l.time - eye - mid) / side;
                (q - q.floor() - 0.5) * side + mid
            };
            let p = v3(wrap(a, eye.x, drop.x, mid.x), wrap(b, eye.y, drop.y, mid.y), wrap(c, eye.z, drop.z, mid.z));
            let far = p.len();
            if ahead.dot(p) < 0.5 || far < 3.0 {
                continue;
            }
            // Not in the cockpit.
            let q = own.back(p - own.t);
            if abs(q.x) < 1.1 && q.y > -0.6 && q.y < 1.9 && q.z > -7.6 && q.z < -1.4 {
                continue;
            }
            let edge = smooth(side * 0.72, side * 0.45, (p - mid).len());
            let (size, alpha) = if falling > 0.02 { if l.snow > 0.5 { (0.030, 0.95 * falling) } else { (0.0110, 1.0 * falling) } } else { (0.009, 0.34 * motes) };
            add(puffs, Puff { p: p - way * (long * 0.5), to: p + way * (long * 0.5), size, kind: puff::SPARK, color: gray * if l.snow > 0.5 { 2.2 } else { 2.6 }, alpha: alpha * edge, ..blank }, far);
        }
    }
    if g.sky == 2 && g.bolt_age < 0.6 && l.indoors < 0.5 {
        // The channel glows on a little longer than its light lasts.
        let glow = max(l.bolt, exp_neg(g.bolt_age * 5.0));
        // From the cloud to the ground, bent at every step, with a branch or two that die away.
        let top = v3(g.bolt_at.x, 1750.0, g.bolt_at.z);
        let mut from = top;
        let salt = (g.bolt_at.x as i32) ^ (g.bolt_at.z as i32);
        for k in 0..22 {
            let h = hash2(k, salt);
            let t = (k + 1) as f32 / 22.0;
            let bend = v3(unit(h) - 0.5, 0.0, unit(h.wrapping_mul(0x9E37_79B1)) - 0.5) * (150.0 * (1.0 - t * 0.6));
            let to = mix3(top, g.bolt_at, t) + bend;
            let mut put = |a: V3, b: V3, k: f32| {
                let (p, q) = (rel(a), rel(b));
                if ahead.dot(p) > 1.0 && ahead.dot(q) > 1.0 {
                    add(puffs, Puff { p, to: q, size: 16.0 * k, kind: puff::SPARK, color: v3(900.0, 980.0, 1250.0) * glow, alpha: 1.0, ..blank }, p.len());
                }
            };
            put(from, to, 1.0);
            if h >> 20 & 7 == 0 {
                let mut a = to;
                for i in 0..5 {
                    let e = hash2(i + 50, h as i32);
                    let b = a + v3((unit(h) - 0.5) * 260.0 + (unit(e) - 0.5) * 120.0, -70.0, (unit(e.wrapping_mul(0x9E37_79B1)) - 0.5) * 220.0);
                    put(a, b, 0.55 - 0.08 * i as f32);
                    a = b;
                }
            }
            from = to;
        }
    }
    // Trails, each stretch between two knots by itself.
    let now = g.war.time;
    for t in &g.war.trails {
        if !t.on || t.n < 2 {
            continue;
        }
        let mut k = 1;
        while k < t.n {
            let at = |k: u32| t.knots[((t.head + KNOTS as u32 - 1 - k) % KNOTS as u32) as usize];
            let (a, b) = (at(k), at(k - 1));
            k += 1;
            let age = now - a.1;
            if age > t.life {
                break;
            }
            let (p, q) = (rel(a.0 + g.war.wind * (age * 0.4)), rel(b.0 + g.war.wind * ((now - b.1) * 0.4)));
            let mid = (p + q) * 0.5;
            let far = mid.len();
            if ahead.dot(p) < 0.5 && ahead.dot(q) < 0.5 || (p - q).len() > 220.0 {
                continue;
            }
            let u = age / t.life;
            let size = t.wide * (0.35 + 0.65 * smooth(0.0, 0.05, u)) + t.grow * age.sqrt() * (1.0 + 0.5 * u);
            let fade = (1.0 - u) * (1.0 - u * 0.35) * a.2 * t.alpha;
            // Ends that lie behind the eye are cut off before it.
            let cut = |p: V3, q: V3| {
                let (a, b) = (ahead.dot(p), ahead.dot(q));
                if a < 0.5 { p + (q - p) * ((0.5 - a) / max(b - a, 1e-3)) } else { p }
            };
            add(puffs, Puff { p: cut(p, q), to: cut(q, p), size, kind: puff::TRAIL, color: lit(mid * (1.0 / max(far, 0.1)), far, t.color), alpha: fade * 1.5, seed: t.seed * 9.0 + a.1 * 0.61, ..blank }, far);
        }
    }
    for b in &g.war.bits {
        if b.life <= 0.0 || b.age < 0.0 {
            continue;
        }
        let p = rel(b.p + b.v * g.rest);
        if ahead.dot(p) < 0.3 {
            continue;
        }
        let u = b.age / b.life;
        let far = p.len();
        let size = mix(b.s0, b.s1, (u * (2.0 - u)).sqrt());
        let (mut fade, mut heat) = (1.0, b.heat);
        if b.kind == puff::SMOKE {
            fade = smooth(0.0, 0.08, u) * (1.0 - u) * (1.0 - 0.3 * u) * 1.25;
        } else if b.kind == puff::FIRE && b.life > 3.0 {
            // The fire of a blast burns out soon, and what is left of it is smoke.
            heat = b.heat * exp_neg(b.age * 5.2 / b.life) - 0.10;
            fade = min((1.0 - u) * (1.0 - 0.3 * u) * 1.35, 1.0);
        } else if b.kind == puff::FIRE {
            heat = b.heat * (1.0 - u) * (1.0 - 0.4 * u);
            fade = smooth(1.0, 0.45, u);
        } else if b.kind == puff::RING {
            fade = (1.0 - u) * (1.0 - u);
        } else if b.kind == puff::SPARK {
            fade = 1.0 - u * u;
        } else if b.seed > 0.5 {
            // Flares flicker, and burn out quickly at the end.
            fade = smooth(1.0, 0.8, u) * (0.75 + 0.25 * sin(l.time * 70.0 + b.p.x));
        } else {
            fade = 1.0 - u;
        }
        // Soot is never quite black in the sun.
        let color = if b.kind == puff::SMOKE || b.kind == puff::FIRE { b.color * 0.75 + v3(0.085, 0.082, 0.080) } else { b.color };
        add(puffs, Puff { p, to: p + b.v * 0.030, size, kind: b.kind, color, alpha: b.alpha * fade, seed: b.seed * 7.0, heat, spin: b.spin, ..blank }, far);
    }
    for r in &g.war.rounds {
        if !r.on || !r.bright {
            continue;
        }
        let p = rel(r.p + r.v * g.rest);
        if ahead.dot(p) < 1.0 {
            continue;
        }
        let v = r.v - if r.mine { g.me.v } else { ZERO };
        add(puffs, Puff { p: p - v * 0.012, to: p + v * 0.004, size: 0.09, kind: puff::TRACER, color: if r.mine { v3(46.0, 24.0, 8.0) } else { v3(12.0, 40.0, 14.0) }, alpha: 1.0, ..blank }, p.len());
    }
    w.murk.shade(&mut puffs[..n], l.cam.t, l.sun);
    // From far to near.
    let most = 30000.0;
    let mut count = [0u32; 2049];
    let mut balls = 0;
    // Near ones need finer slots than far ones.
    let slot = |far: f32| ((1.0 - (clamp(far, 0.0, most) / most).sqrt()) * 1023.0) as i32 as usize;
    for k in 0..n {
        let ball = puffs[k].kind == puff::SMOKE || puffs[k].kind == puff::FIRE;
        balls += ball as usize;
        let s = slot(sort.lo[k].x) + if ball { 0 } else { 1024 };
        sort.other[k] = s as u32;
        count[s + 1] += 1;
    }
    for k in 0..2048 {
        count[k + 1] += count[k];
    }
    for k in 0..n {
        let s = sort.other[k] as usize;
        sort.order[count[s] as usize] = k as u32;
        count[s] += 1;
    }
    for k in 0..n {
        l.puffs[k] = puffs[sort.order[k] as usize];
    }
    l.npuffs = n;
    l.nballs = balls;
    // Flashes light what is near them.
    for k in 0..2 {
        let f = g.war.flash[k];
        let c = f.1 * (f.2 * f.2);
        if k == 0 {
            (l.flash, l.flash_c) = (rel(f.0), c);
        } else {
            (l.flash2, l.flash2_c) = (rel(f.0), c);
        }
    }
    l.burn = [g.me.burn; 2];
}

/// Threads of air around the aircraft, bent by the swirls of its wings, and an arrow of force for every strip.
fn stream(l: &Live, c: &fly::Craft, m: &M34, blank: &Puff, puffs: &mut [Puff; MAX_PUFFS], add: &mut impl FnMut(&mut [Puff; MAX_PUFFS], Puff, f32)) {
    let flow = -c.b.back(c.v);
    let speed = max(flow.len(), 1.0);
    let ahead = -l.cam.z;
    for k in 0..34 {
        let x = (k % 17) as f32 - 8.0;
        let y = if k < 17 { 0.45 } else { -0.55 };
        let mut p = v3(x * 0.92, y, 0.0) - flow * (8.5 / speed) + v3(0.0, 0.0, 0.5);
        for n in 0..30 {
            // Threads end behind the tail, before they reach the eye.
            if p.z > 11.5 {
                break;
            }
            let e = induced(c, p);
            let v = flow + e;
            let q = p + v * (0.85 / speed);
            let (a, b) = (m.point(p), m.point(q));
            p = q;
            if ahead.dot(a) < 0.4 || ahead.dot(b) < 0.4 {
                continue;
            }
            let lift = clamp(e.y / speed * 9.0, -1.0, 1.0);
            let color = if lift > 0.0 { mix3(v3(0.7, 0.9, 1.0), v3(3.2, 0.75, 0.12), lift) } else { mix3(v3(0.7, 0.9, 1.0), v3(0.06, 0.55, 3.4), -lift) };
            // Beads run along with the air.
            let bead = fract(n as f32 * 0.125 - l.time * 2.2 + k as f32 * 0.37);
            add(puffs, Puff { p: a, to: b, size: 0.020, kind: puff::TRACER, color: color * (0.9 + 3.2 * smooth(0.75, 1.0, bead)), alpha: 1.0, ..*blank }, a.len());
        }
    }
    for s in &c.strips {
        let a = m.point(s.at);
        let b = a + c.b.dir(s.force) * 2.6e-5;
        if ahead.dot(a) > 0.4 && ahead.dot(b) > 0.4 {
            add(puffs, Puff { p: a, to: b, size: 0.035, kind: puff::TRACER, color: mix3(v3(0.8, 5.0, 1.4), v3(7.0, 0.7, 0.3), s.torn), alpha: 1.0, ..*blank }, a.len() - 1.0);
        }
    }
}

// ---------------------------------------------------------------- what the page needs to know
fn report(w: &mut World) {
    let World { live: l, game: g, land, .. } = w;
    let c = &g.me;
    let low = c.p.y - g.floor;
    let deg = 1.0 / DEG;
    let head = [
        c.speed, c.p.y, low, c.mach, c.load, c.alpha * deg, c.heading() * deg, c.throttle, c.burn, g.hp, g.missiles as f32, g.specials as f32, g.ammo as f32, g.flares as f32, g.weapon as f32,
        g.rail[0], g.rail[1], g.rail2[0], g.rail2[1], g.rail2[2], g.rail2[3], g.locked as i32 as f32, g.lock, g.target as f32, g.warn, g.view as f32, g.mission as f32, g.phase as f32, g.total, g.war.score as f32, g.war.kills as f32, g.ended as f32, g.nsays as f32,
    ];
    let kinds = g.war.types;
    // How much the tower still stands, when it has to be guarded.
    let most = game::stands(g) as f32;
    let r = &mut g.report;
    for k in 0..3 {
        r[972 + k] = kinds[k] as f32;
    }
    for k in 0..5 {
        r[1014 + k] = kinds[k] as f32;
    }
    (r[975], r[1008]) = (c.stall, c.slowest);
    (r[1009], r[1010], r[1011], r[1012], r[1013]) = (l.rain * if l.snow > 0.5 { 0.0 } else { 1.0 }, l.bolt, l.rush, l.indoors, g.sky as f32);
    r[..33].copy_from_slice(&head);
    // What there is besides the mission, whether somebody with a name has come, and how far a lesson is.
    (r[1019], r[1020], r[1021], r[1022]) = (g.done, g.asked, g.side as f32, g.named as f32);
    for k in 0..16 {
        r[33 + k] = g.says[k] as f32;
    }
    let more = [g.war.nevents as f32, l.gray, c.buffet, c.core, c.gear, c.brake, g.pace, c.v.y, g.halfway as i32 as f32, g.flow as i32 as f32, g.war.ground_kills as f32, g.after_result as f32, if g.follow >= 0 { g.war.shots[g.follow as usize].near } else { 0.0 }, if g.follow >= 0 { g.war.shots[g.follow as usize].v.len() } else { 0.0 }, g.alive as i32 as f32];
    r[49..64].copy_from_slice(&more);
    let v3s = [l.cam.x, l.cam.y, l.cam.z, v3(l.wide, l.tall, 0.0), c.b.x, c.b.y, c.b.z, c.v, g.off - (c.p - g.anchor), l.cam.t, c.p];
    for (k, q) in v3s.iter().enumerate() {
        (r[64 + k * 3], r[65 + k * 3], r[66 + k * 3]) = (q.x, q.y, q.z);
    }
    let s = [c.tail[0], c.tail[1], c.ail[0], c.ail[1], c.flap[0], c.flap[1], c.rud[0], c.slat, c.brake, c.beta, c.pull, c.bank, c.pedal];
    for (k, q) in s.iter().enumerate() {
        r[98 + k] = *q;
    }
    let (tp, tv, there) = g.war.about(g.target);
    let d = tp - c.p;
    let t = d.len() / 1060.0;
    let aim = (d + (tv - c.v) * t + UP * (4.9 * t * t)).norm();
    (r[111], r[112], r[113], r[114]) = (aim.x, aim.y, aim.z, (there && d.len() < 1500.0) as i32 as f32);
    r[115] = (tv - c.v).dot(d) / max(d.len(), 1.0);
    r[116] = g.saving;
    r[117] = if g.mission == 4 || g.mission == 23 || g.mission == 13 || g.mission == 15 || g.mission == 16 { max(most - g.war.through as f32, 0.0) } else { -1.0 };
    r[118] = most;
    if g.mission == 16 {
        // Here it is kilometres.
        r[117] = game::left(&g.war) * 0.001;
    }
    r[960] = g.hidden as i32 as f32;
    // The course, or the time that is left.
    (r[961], r[962], r[963]) = (g.gate as f32, g.ngates as f32, if g.ngates > 0 { g.race } else { g.fuse });
    r[964] = g.fine;
    if g.gate < g.ngates {
        let q = (g.gates[g.gate as usize] - g.anchor) - g.off;
        (r[965], r[966], r[967]) = (q.x, q.y, q.z);
    }
    if g.gate + 1 < g.ngates {
        let q = (g.gates[g.gate as usize + 1] - g.anchor) - g.off;
        (r[969], r[970], r[971]) = (q.x, q.y, q.z);
    }
    r[968] = if game::teaches(g.mission) { if g.ngates > 0 && g.gate < g.ngates { 4.0 } else { 0.0 } } else if g.ngates > 0 { 1.0 } else if g.fuse > 0.0 { 2.0 } else { 0.0 };
    if game::sortie(g.mission) && g.fuse > 0.0 {
        // The way home: to the nearer end of the runway.
        let q = &land.chart.places[HOME];
        let end = v3(sin(q.turn), 0.0, -cos(q.turn)) * (q.long * 1000.0 - 250.0);
        let mid = v3(q.x * 1000.0, q.high, q.z * 1000.0);
        let to = if (mid + end - g.me.p).len() < (mid - end - g.me.p).len() { mid + end } else { mid - end };
        let to = (to - g.anchor) - g.off;
        (r[965], r[966], r[967], r[968]) = (to.x, to.y, to.z, 3.0);
    }
    for (k, q) in land.chart.famous.iter().enumerate() {
        (r[976 + k * 2], r[977 + k * 2]) = (q.0, q.1);
    }
    let mut n = 0;
    let me = g.war.myself();
    for k in -(CREW as i32)..JETS as i32 + SITES as i32 {
        // Friends first, then aircraft, then what is on the ground.
        let k = if k < 0 { PLAYER - 1 - k } else if k < JETS as i32 { k } else { 100 + k - JETS as i32 };
        if k == me {
            continue;
        }
        let (p, v, there) = g.war.about(k);
        if !there || n >= 44 {
            continue;
        }
        let q = (p - g.anchor) - g.off;
        let (kind, side, hp, goal) = if k >= PLAYER {
            (0.0, 0.0, g.war.crew[(k - PLAYER) as usize].look.hp * 0.01, false)
        } else if k < 100 {
            let j = &g.war.jets[k as usize];
            (j.kind as f32, j.side as f32, j.hp / j.full, j.goal)
        } else {
            let s = &g.war.sites[(k - 100) as usize];
            (10.0 + s.kind as f32, 1.0, s.hp / s.full, s.goal)
        };
        let marks = (k == g.target) as i32 + 2 * g.multi.contains(&k) as i32 + 4 * goal as i32 + 8 * (k < 100 && g.war.jets[k as usize].ace > 0.5) as i32 + 16 * (k < 100 && g.war.jets[k as usize].named) as i32 + 32 * (k == 100 + game::EXTRA as i32) as i32;
        let row = [q.x, q.y, q.z, (p - c.p).len(), kind, side, hp, k as f32, marks as f32, atan2(v.x, -v.z)];
        r[120 + n * 10..130 + n * 10].copy_from_slice(&row);
        n += 1;
    }
    r[119] = n as f32;
    let mut n = 0;
    for s in &g.war.shots {
        if s.on && n < 24 {
            let q = s.p - c.p;
            let row = [q.x, q.z, if s.by == me { 1.0 } else { 0.0 }, if s.target == me && !s.lost { 1.0 } else { 0.0 }, q.y];
            r[600 + n * 5..605 + n * 5].copy_from_slice(&row);
            n += 1;
        }
    }
    r[599] = n as f32;
    for k in 0..32 {
        let e = &g.war.events[k];
        let q = e.p - l.cam.t;
        let row = [e.kind, q.len(), l.cam.x.dot(q.norm()), e.size, 0.0];
        r[740 + k * 5..745 + k * 5].copy_from_slice(&row);
    }
    for k in 0..fly::STRIPS {
        r[900 + k * 3] = c.strips[k].angle * deg;
        r[901 + k * 3] = c.strips[k].lift;
        r[902 + k * 3] = c.strips[k].torn;
    }
}

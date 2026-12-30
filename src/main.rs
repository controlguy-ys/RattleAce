//! An air combat game whose picture is made by following rays: the flight, the fights and every ray, in Rattle.
//!
//! Functions named `api_` are what the page calls. Those named `api_k_` run on the graphics card, `api_v_` for the
//! corners of smoke and `api_s_` for points of the screen. Everything lives in one block of memory, `World`.

mod air;
mod cloud;
mod deep;
mod film;
mod flock;
mod frame;
mod gpu;
mod hangar;
mod isle;
mod jet;
mod kern;
mod land;
mod leaves;
mod math;
mod mesh;
mod net;
mod places;
mod rail;
mod rays;
mod sea;
mod shade;
mod smoke;
mod game;
mod fly;
mod props;
mod pit;
mod war;
mod scene;
mod spots;
mod town;
mod works;

use kern::Pix;
use math::*;
use shade::*;

#[repr(C, align(16))]
pub struct World {
    // Goes to the card for every picture.
    pub live: frame::Live,
    pub screens: [u32; SCREEN_W * SCREEN_H],
    // Goes there once.
    pub tables: air::Tables,
    pub sea: sea::Sea,
    pub paint: Paint,
    pub shapes: mesh::Shapes,
    pub land: land::Land,
    /// The flock of the show, which only the card fills in.
    pub swarm: flock::Swarm,
    // The card carves this itself.
    pub sky: cloud::Sky,
    // Stays with the processor.
    pub bench: mesh::Bench,
    pub town: town::Town,
    pub maker: isle::Maker,
    /// The types that are built: the player's, the enemy's, that of the enemy's leaders, and those of friends that differ.
    /// Where there is none, there is a number that no type has.
    pub kinds: [u32; jet::MOST],
    /// The weather that the page asks for: 0 as the flight has it, 1 dry, 2 rain, 3 a storm.
    pub weather: u32,
    /// A mission for a real place, laid out by web/v24/sortie.js: its number, how many posts, fighters at first and
    /// later, where it is about (5..8), where one begins in the air and which way (8..12), how many cruise missiles,
    /// the sun and clouds and night (13..17), whence the missiles come; from 24 on six numbers for each post. With 99 as
    /// its number a free flight begins in the air at that place and in that light, as web/v24/cities.js has it.
    pub plan: [f32; 260],
    pub game: game::Game,
    /// How things stood half way through the mission.
    pub half: game::Game,
    /// The line to the others when several fly together.
    pub net: net::Net,
    pub picture: [u32; land::N * land::N],
    pub spare: [frame::Puff; frame::MAX_PUFFS],
    pub murk: smoke::Murk,
}

#[inline(never)]
pub fn api_size() -> usize {
    std::mem::size_of::<World>()
}
macro_rules! place {
    ($w:ident, $f:expr) => {
        &raw const $f as usize - &raw const *$w as usize
    };
}
/// Places and sizes that the page has to know.
#[inline(never)]
pub fn api_span(w: &mut World, what: u32) -> usize {
    match what {
        0 => place!(w, w.tables),
        1 => place!(w, w.sky) + std::mem::size_of::<cloud::Sky>(),
        2 => place!(w, w.sky),
        3 => std::mem::size_of::<Pix>(),
        4 => std::mem::size_of::<cloud::Bake>(),
        5 => place!(w, w.picture),
        6 => place!(w, w.paint.skin),
        7 => place!(w, w.paint.pit),
        8 => place!(w, w.screens),
        9 => place!(w, w.game.input),
        10 => place!(w, w.game.report),
        11 => w.live.npuffs,
        52 => w.live.nballs,
        // The numbers of the show, and where in the picture's memory the places of the flock are.
        63 => place!(w, w.live.show),
        64 => std::mem::offset_of!(Pix, flock),
        68 => place!(w, w.swarm),
        72 => w.live.count as usize,
        69 => std::mem::offset_of!(flock::Swarm, boxes),
        70 => std::mem::offset_of!(flock::Swarm, lead),
        71 => std::mem::offset_of!(flock::Swarm, goal),
        65 => flock::BIRDS,
        66 => w.live.bird_tris as usize,
        67 => w.bench.first[jet::SIMPLE] as usize,
        12 => place!(w, w.sea),
        13 => kern::IN,
        14 => kern::OUT,
        15 => {
            let b = std::mem::size_of::<cloud::Bake>();
            b - (std::mem::size_of::<cloud::Sky>())
        }
        16 => std::mem::size_of::<sea::Sea>(),
        17 => place!(w, w.live.puffs),
        18 => w.live.nthings,
        19 => w.bench.ntris,
        20 => w.bench.nnodes,
        21 => (w.live.mode & 4) as usize,
        22 => isle::STEPS as usize,
        23 => place!(w, w.land.chart),
        24 => place!(w, w.shapes.nodes),
        25 => place!(w, w.shapes.tris),
        26 => place!(w, w.shapes.faces),
        27..=28 => w.bench.marks[what as usize - 27].0,
        29..=30 => w.bench.marks[what as usize - 29].1,
        31 => place!(w, w.land),
        32 => std::mem::size_of::<land::Land>(),
        33 => place!(w, w.paint.fit),
        34 => scene::ISLAND as usize,
        35 => scene::CRAFT as usize,
        36 => scene::DONE as usize,
        37 => place!(w, w.kinds),
        38 => place!(w, w.town.plots),
        39 => town::PLOTS,
        53 => place!(w, w.town.rings),
        54 => town::CORNERS,
        55 => place!(w, w.town.decks),
        56 => town::DECKS,
        57 => place!(w, w.land.streets),
        58 => place!(w, w.land.grove),
        59 => place!(w, w.town.ndecks),
        60 => place!(w, w.town.works),
        61 => works::WORKS,
        62 => place!(w, w.town.nworks),
        42 => place!(w, w.plan),
        43 => place!(w, w.net.inbox),
        44 => place!(w, w.net.out),
        // How long the message is that has to go to the others after this step, or none.
        45 => w.net.nout,
        46 => jet::MOST,
        47 => place!(w, w.paint.more),
        48 => place!(w, w.net.sum),
        // How many of the types that are built, after the first, belong to the enemy.
        50 => place!(w, w.game.war.rail),
        51 => w.game.war.nrail,
        49 => if w.net.here.count_ones() > 1 { 2 } else { 4 },
        40 => w.bench.marks[0].1,
        41 => w.bench.marks[1].1,
        _ => 0,
    }
}
/// Builds what stands still, one step at a time. Gives 0 when done.
#[inline(never)]
pub fn api_build(w: &mut World, step: u32) -> u32 {
    scene::build(w, step)
}
/// Makes the island with this number out of the picture of the first one, one step at a time. Gives 0 when done.
#[inline(never)]
pub fn api_make(w: &mut World, seed: u32, step: u32) -> u32 {
    let World { land, picture, maker, .. } = w;
    // The land is filled in from the picture afterwards, so until then there is room in it to work.
    let land::Land { quad, flow, chart, .. } = land;
    let half = unsafe { std::slice::from_raw_parts_mut(flow.as_mut_ptr() as *mut [f32; 2], land::N * land::N / 4) };
    let full = unsafe { std::slice::from_raw_parts_mut(quad.as_mut_ptr() as *mut [f32; 2], land::N * land::N) };
    isle::make(chart, &mut picture[..], half, full, maker, seed, step)
}
/// Takes a piece of the earth that the page has laid into the picture, with `n` houses in the list of the town.
/// Colder and drier are told in metres and thousandths. What stands still has to be built afterwards.
#[inline(never)]
pub fn api_real(w: &mut World, n: u32, cold: i32, dry: i32, seed: u32) {
    let c = &mut w.land.chart;
    c.first();
    (c.real, c.seed, c.nroads) = (1 + n, seed, 0);
    (c.cold, c.dry) = (cold as f32, dry as f32 * 0.001);
    for q in c.famous.iter_mut() {
        *q = (900.0, 900.0, 0.0);
    }
    for q in c.places.iter_mut() {
        q.long = 0.0;
    }
    w.town.nplots = (n as usize).min(town::PLOTS);
}
/// Goes on by `dt` millionths of a second, and gets everything ready for a picture of the given size.
#[inline(never)]
pub fn api_step(w: &mut World, dt: u32) {
    game::step(w, dt as f32 * 1e-6);
}
#[inline(never)]
pub fn api_stage(w: &mut World, width: u32, height: u32, ow: u32, oh: u32, mode: u32) {
    scene::stage(w, width, height, ow, oh, mode);
}
/// Says who flies together from the next mission on: which one sits here, who takes part, one bit for each, the types,
/// four bits for each, and the number of the flight. One alone is as if there were no others.
#[inline(never)]
pub fn api_join(w: &mut World, own: u32, here: u32, kinds: u32, round: u32) {
    w.net.join(own, here, kinds, round);
}
/// A message of `n` bytes from another player lies in the inbox.
#[inline(never)]
pub fn api_hear(w: &mut World, n: u32) {
    net::hear(w, n as usize);
}
/// Chooses the types for a mission. Gives a bit for each of those that has to be built anew.
#[inline(never)]
pub fn api_dress(w: &mut World, mine: u32, mission: u32) -> u32 {
    scene::dress(w, mine, mission)
}
/// Numbers of a type that the page draws and shows, in thousandths. See `TYPE` in web/v24/core.js for the order.
#[inline(never)]
pub fn api_type(_w: &mut World, k: u32, what: u32) -> i32 {
    let (p, s) = (hangar::plan(k), hangar::spec(k));
    let g = |i: usize| p.glove[i.min(p.glove.len() - 1)];
    let list = [
        s.top, s.load, s.roll, s.angle, s.wet / (s.mass * 9.81), s.short, s.long as f32, s.reach * 0.001, 1.0 / s.frail, s.seen, p.size(), s.wing / s.mass * 17_600.0,
        p.root.0, p.root.1, p.root.2, p.tip.0, p.tip.1, p.tip.2, p.troot.0, p.troot.1, p.troot.2, p.ttip.0, p.ttip.1, p.ttip.2,
        p.froot.0, p.froot.1, p.ftip.0, p.ftip.1, p.fhigh, p.fx, p.fy, p.lean, p.fins as f32, p.wide[0].0, p.wide[p.wide.len() - 1].0, p.pipe.0, p.pipe.2, p.pipes as f32,
        p.flat as i32 as f32, p.swing, g(0).0, g(0).1, g(1).0, g(1).1, g(2).0, g(2).1, g(9).0, g(9).1, p.flap.0, p.flap.1, p.wy, p.cg,
    ];
    if (what as usize) < list.len() { (list[what as usize] * 1000.0) as i32 } else { 0 }
}
#[inline(never)]
pub fn api_start(w: &mut World, mission: u32, level: u32) {
    game::start(w, mission, level);
}
#[inline(never)]
pub fn api_command(w: &mut World, what: u32, a: i32, b: i32, c: i32) -> i32 {
    game::command(w, what, a, b, c)
}

macro_rules! kernels {
    ($($name:ident = $f:path, $p:ty $(, $n:ident)?;)*) => { $(#[inline(never)] pub fn $name(w: &World, p: &mut $p, x: u32, y: u32 $(, $n: u32)?) { $f(w, p, x, y $(, $n)?); })* };
}
kernels! {
    api_k_carve = cloud::carve, cloud::Bake;
    api_k_gather = cloud::gather, cloud::Bake;
    api_k_sky = kern::sky, Pix;
    api_k_env = kern::env, Pix;
    api_k_haze = kern::haze, Pix;
    api_k_roll = sea::roll, Pix, n;
    api_k_see = kern::see, Pix;
    api_k_coat = kern::coat, Pix;
    api_k_earth = kern::earth, Pix;
    api_k_sun = kern::sun, Pix;
    api_k_soft = kern::soft, Pix;
    api_k_shine = kern::shine, Pix;
    api_k_blend = kern::blend, Pix;
    api_k_calm = kern::calm, Pix, n;
    api_k_clouds = film::clouds, Pix;
    api_k_drift = film::drift, Pix;
    api_k_compose = film::compose, Pix;
    api_k_steady = film::steady, Pix;
    api_k_shrink = film::shrink, Pix, n;
    api_k_spread = film::spread, Pix, n;
    api_k_meter = film::meter, Pix;
    api_k_develop = film::develop, Pix;
    api_k_fly = flock::fly, Pix;
    api_k_key = flock::key, Pix;
    api_k_swap = flock::swap, Pix, n;
    api_k_lead = flock::lead, Pix;
    api_k_wrap = flock::wrap, Pix, n;
    api_k_spot = flock::spot, Pix;
    api_k_plume = flock::plume, Pix;
    api_k_shadow = flock::shadow, Pix;
    api_k_glance = flock::glance, Pix;
    api_k_deep = deep::deep, Pix;
    api_k_pile = deep::pile, Pix;
    api_k_peel = deep::peel, Pix;
}
#[inline(never)]
pub fn api_v_puff(w: &World, at: u32, nth: u32) {
    film::puff_corner(w, at, nth);
}
#[inline(never)]
pub fn api_s_puff(w: &World, p: &mut Pix, x: f32, y: f32, u: f32, v: f32, kind: f32, seed: f32, r: f32, g: f32, b: f32, alpha: f32, far: f32, size: f32, heat: f32, long: f32) {
    let q = film::puff_point(w, p, x, y, u, v, kind, seed, r, g, b, alpha, far, size, heat, long);
    gpu::gpu_out(0, gpu::gpu_half_a(q[0]));
    gpu::gpu_out(1, gpu::gpu_half_b(q[0]));
    gpu::gpu_out(2, gpu::gpu_half_a(q[1]));
    gpu::gpu_out(3, gpu::gpu_half_b(q[1]));
}
#[inline(never)]
pub fn api_s_show(w: &World, p: &mut Pix, x: f32, y: f32) -> u32 {
    film::show(w, p, x, y)
}

fn zeroed<T>() -> &'static mut T {
    let l = std::alloc::Layout::new::<T>();
    unsafe { &mut *(std::alloc::alloc_zeroed(l) as *mut T) }
}
/// Nothing calls this in a browser. It keeps the compiler from leaving out what the page needs.
fn main() {
    let n = std::env::args().count();
    println!("{} {}", api_size(), std::mem::size_of::<Pix>());
    if n > 9 {
        let w: &mut World = zeroed();
        let p: &mut Pix = zeroed();
        let b: &mut cloud::Bake = zeroed();
        println!("{} {} {}", api_span(w, n as u32), api_make(w, n as u32, 0), api_build(w, 0));
        println!("{} {}", api_dress(w, n as u32, n as u32), api_type(w, n as u32, n as u32));
        api_real(w, n as u32, 0, 0, 1);
        api_join(w, 0, 1, 0, 0);
        api_start(w, 0, 0);
        api_step(w, 1);
        api_hear(w, n as u32);
        api_stage(w, 8, 8, 8, 8, 0);
        println!("{}", api_command(w, 0, 0, 0, 0));
        for f in [api_k_sky, api_k_env, api_k_haze, api_k_see, api_k_coat, api_k_earth, api_k_sun, api_k_soft, api_k_shine, api_k_blend, api_k_clouds, api_k_drift, api_k_compose, api_k_steady, api_k_meter, api_k_develop, api_k_fly, api_k_key, api_k_lead, api_k_spot, api_k_plume, api_k_shadow, api_k_glance, api_k_deep, api_k_pile, api_k_peel] {
            f(w, p, n as u32, n as u32);
        }
        for f in [api_k_roll, api_k_calm, api_k_shrink, api_k_spread, api_k_swap, api_k_wrap] {
            f(w, p, n as u32, n as u32, 0);
        }
        api_k_carve(w, b, 0, 0);
        api_k_gather(w, b, 0, 0);
        api_v_puff(w, 0, 0);
        let k = n as f32;
        api_s_puff(w, p, k, k, k, k, k, k, k, k, k, k, k, k, k, k);
        println!("{}", api_s_show(w, p, k, k));
        let _ = PI;
    }
}

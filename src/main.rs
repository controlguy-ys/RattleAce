//! An air combat game whose picture is made by following rays: the flight, the fights and every ray, in Rattle.
//!
//! Functions named `api_` are what the page calls. Those named `api_k_` run on the graphics card, `api_v_` for the
//! corners of smoke and `api_s_` for points of the screen. Everything lives in one block of memory, `World`.

mod air;
mod cloud;
mod film;
mod frame;
mod gpu;
mod jet;
mod kern;
mod land;
mod math;
mod mesh;
mod places;
mod rays;
mod sea;
mod shade;
mod game;
mod fly;
mod props;
mod pit;
mod war;
mod scene;
mod spots;
mod town;

use kern::Pix;
use math::*;
use shade::*;

#[repr(C, align(16))]
pub struct World {
    // Goes to the card for every picture.
    pub live: frame::Live,
    pub sea: sea::Sea,
    pub screens: [u32; SCREEN_W * SCREEN_H],
    // Goes there once.
    pub tables: air::Tables,
    pub paint: Paint,
    pub shapes: mesh::Shapes,
    pub land: land::Land,
    // The card carves this itself.
    pub sky: cloud::Sky,
    // Stays with the processor.
    pub bench: mesh::Bench,
    pub swell: sea::Swell,
    pub town: town::Town,
    pub game: game::Game,
    /// How things stood half way through the mission.
    pub half: game::Game,
    pub picture: [u32; land::N * land::N],
    pub spare: [frame::Puff; frame::MAX_PUFFS],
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
        _ => 0,
    }
}
/// Builds what stands still, one step at a time. Gives 0 when done.
#[inline(never)]
pub fn api_build(w: &mut World, step: u32) -> u32 {
    scene::build(w, step)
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
    api_k_see = kern::see, Pix;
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
        println!("{} {}", api_span(w, n as u32), api_build(w, 0));
        api_start(w, 0, 0);
        api_step(w, 1);
        api_stage(w, 8, 8, 8, 8, 0);
        println!("{}", api_command(w, 0, 0, 0, 0));
        for f in [api_k_sky, api_k_env, api_k_haze, api_k_see, api_k_sun, api_k_soft, api_k_shine, api_k_blend, api_k_clouds, api_k_drift, api_k_compose, api_k_steady, api_k_meter, api_k_develop] {
            f(w, p, n as u32, n as u32);
        }
        for f in [api_k_calm, api_k_shrink, api_k_spread] {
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

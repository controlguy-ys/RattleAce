//! What the graphics card needs anew for every picture: the camera, the light, and where everything is.
//! Places are counted from the camera, so that small things near it stay sharp far from the middle of the map.

use crate::math::*;
use crate::mesh::*;

pub const MAX_THINGS: usize = 1536;
pub const MAX_PUFFS: usize = 6144;
pub const SCARS: usize = 12;
pub const WAKES: usize = 5;

/// Something with a mesh. `rx`, `ry` and `rz` take a point into its own space, and `was` to where it was,
/// as the camera of the last picture saw it.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Thing {
    pub rx: [f32; 4],
    pub ry: [f32; 4],
    pub rz: [f32; 4],
    pub was: [[f32; 4]; 3],
    pub root: u32,
    pub flags: u32,
    /// Color that it is tinted with, and light that it gives by itself, as two half floats.
    pub tint: u32,
    pub glow: f32,
}
pub mod flag {
    /// Hidden from the eye, but not from mirrors and light.
    pub const UNSEEN: u32 = 1;
    /// Hidden from light and mirrors.
    pub const GHOST: u32 = 2;
    /// A part of the player's own aircraft.
    pub const OWN: u32 = 4;
    /// Far away or fixed to the ground, so rays between parts of aircraft skip it.
    pub const GROUND: u32 = 8;
    pub const BURNT: u32 = 16;
    /// The outside of the player's aircraft, which light inside the cockpit need not ask about.
    pub const SHELL: u32 = 32;
    /// Part of the city, which keeps the marks of what hit it.
    pub const TOWN: u32 = 64;
}

/// A ball of smoke, a spark, a flame or a beam.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Puff {
    pub p: V3,
    pub size: f32,
    /// Where a long one ends, counted from its place.
    pub to: V3,
    pub kind: u32,
    pub color: V3,
    pub alpha: f32,
    pub seed: f32,
    pub heat: f32,
    pub spin: f32,
    pub pad: f32,
}

#[repr(C, align(16))]
pub struct Live {
    pub nodes: [Node; MAX_THINGS + 8],
    pub things: [Thing; MAX_THINGS],
    pub puffs: [Puff; MAX_PUFFS],
    pub nthings: usize,
    pub npuffs: usize,
    /// Axes of the camera now and in the last picture; `t` of both is where it is in the world.
    pub cam: M34,
    pub was: M34,
    /// The axes along which the boxes over things lie: those of the player's aircraft, so that they fit it closely.
    pub base: M34,
    pub cam_drawn: M34,
    pub anchor: V3,
    pub off: V3,
    /// Where this camera is, seen from the last one.
    pub step: V3,
    /// Half the picture's width and height at a distance of one, and the shift within a point.
    pub wide: f32,
    pub tall: f32,
    pub jx: f32,
    pub jy: f32,
    pub was_wide: f32,
    pub was_tall: f32,
    pub w: u32,
    pub h: u32,
    pub ow: u32,
    pub oh: u32,
    pub count: u32,
    /// Bit 0: no history. Bit 1: fewer rays. Bit 2: in the cockpit. Bit 3: no clouds.
    pub mode: u32,
    pub time: f32,
    pub dt: f32,
    pub sun: V3,
    /// Sunlight here, after the air; and light of the sky from above, from the side and from below.
    pub sunny: V3,
    pub sky_up: V3,
    pub sky_side: V3,
    pub sky_low: V3,
    pub haze: f32,
    pub cover: f32,
    pub wind: V3,
    /// Flash of an explosion: place and light.
    pub flash: V3,
    pub flash_c: V3,
    pub flash2: V3,
    pub flash2_c: V3,
    /// Of the player: burner of each engine, load factor for the eyes, buffet and speed.
    pub burn: [f32; 2],
    pub gray: f32,
    pub red: f32,
    pub shake: f32,
    pub blur: f32,
    pub wet: f32,
    /// Exposure that the page asks for, in stops.
    pub bias: f32,
    pub grade: u32,
    pub fade: f32,
    /// Bounds that the card cannot know when it is translated, so that it does not unroll loops.
    pub n4: u32,
    pub n8: u32,
    pub n16: u32,
    pub n64: u32,
    pub missile: f32,
    pub focus: f32,
    pub sea_w: V3,
    /// Lights of the ground at night, from none to one.
    pub night: f32,
    /// Hot air behind the player's engines: where it leaves them, which way it goes, and how hot it is.
    pub hot_at: [V3; 2],
    pub hot_to: V3,
    pub hot: f32,
    /// Where something blew up against the city, and how wide it burned.
    pub scars: [[f32; 4]; SCARS],
    /// One when the eye is inside the mountain, where no sky lights anything.
    pub indoors: f32,
    /// Rain at the eye, whether it is snow, and the light of a flash in the clouds.
    pub rain: f32,
    pub snow: f32,
    pub bolt: f32,
    /// How fast everything seems to rush by, from none to one.
    pub rush: f32,
    /// Where the sun stands in the picture, from -1 to 1 to the right and down, and whether it is before the eye.
    pub sun_at: [f32; 2],
    pub sun_on: f32,
    /// How much of the sky rain clouds take away: none for whoever is above them.
    pub dull: f32,
    /// How many of the puffs are balls of smoke. They come first, and are drawn with a quarter of the points.
    pub nballs: usize,
    /// The great waves: how far each turns in a metre to the east and to the south, how high it is, and where it stands.
    pub swell: [[f32; 4]; 5],
    /// What the page asks of the show, see `show` in src/flock.rs, and the mesh that all in the flock have.
    pub show: [f32; 48],
    /// The clouds as the weather has them.
    pub cover_own: f32,
    pub bird_root: u32,
    pub bird_tris: u32,
    pub bird_lo: V3,
    pub bird_hi: V3,
    /// Ships under way, two entries for each: place and heading, then half its length and width, speed, and how much it stirs.
    pub wakes: [[f32; 4]; WAKES * 2],
    pub nwakes: u32,
}

/// The way back from the world into a thing.
pub fn invert(m: &M34) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let c = m.y.cross(m.z);
    let det = m.x.dot(c);
    let k = 1.0 / if abs(det) < 1e-12 { 1e-12 } else { det };
    let (a, b, c) = (c * k, m.z.cross(m.x) * k, m.x.cross(m.y) * k);
    ([a.x, a.y, a.z, -a.dot(m.t)], [b.x, b.y, b.z, -b.dot(m.t)], [c.x, c.y, c.z, -c.dot(m.t)])
}
fn rows(m: &M34) -> [[f32; 4]; 3] {
    [[m.x.x, m.y.x, m.z.x, m.t.x], [m.x.y, m.y.y, m.z.y, m.t.y], [m.x.z, m.y.z, m.z.z, m.t.z]]
}

impl Live {
    /// Adds a thing whose places are counted from the camera, now and in the last picture.
    pub fn add(&mut self, b: &mut Bench, mesh: usize, m: &M34, was: &M34, flags: u32, tint: u32, glow: f32) {
        let n = self.nthings;
        if n >= MAX_THINGS || b.root[mesh] == 0 && mesh != 0 {
            return;
        }
        let (rx, ry, rz) = invert(m);
        self.things[n] = Thing { rx, ry, rz, was: rows(was), root: b.root[mesh], flags, tint, glow };
        let (lo, hi) = (b.lo[mesh], b.hi[mesh]);
        let e = &self.base;
        let m = &M34 { x: e.back(m.x), y: e.back(m.y), z: e.back(m.z), t: e.back(m.t) };
        let (mid, half) = (m.point((lo + hi) * 0.5), (hi - lo) * 0.5);
        let r = v3(
            abs(m.x.x) * half.x + abs(m.y.x) * half.y + abs(m.z.x) * half.z,
            abs(m.x.y) * half.x + abs(m.y.y) * half.y + abs(m.z.y) * half.z,
            abs(m.x.z) * half.x + abs(m.y.z) * half.y + abs(m.z.z) * half.z,
        );
        (b.sort.lo[n], b.sort.hi[n], b.sort.order[n]) = (mid - r, mid + r, n as u32);
        self.nthings = n + 1;
    }
    /// Makes the tree over the things.
    pub fn close(&mut self, b: &mut Bench) {
        let mut used = 0;
        b.sort.tree(&mut self.nodes, &mut used, self.nthings, 1, 0);
        // A leaf names a thing rather than a place in the order.
        for k in 0..used {
            let q = &mut self.nodes[k];
            for inside in [&mut q.in0, &mut q.in1] {
                if *inside != NONE && *inside & LEAF != 0 {
                    *inside = LEAF | 1 << 26 | b.sort.order[(*inside & 0x3ffffff) as usize];
                }
            }
        }
    }
}

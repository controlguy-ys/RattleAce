//! What stands outside the city: the places worth flying to, on land and at sea. Each thing has a mesh, a place, and
//! boxes in its own frame that stop whatever runs into them.

use crate::land::{Land, height};
use crate::math::*;
use crate::mesh::*;
use crate::places::*;
use crate::props;
use crate::town::{Block, slab, walls};

const FIRST: usize = 110;
pub const TUNNEL: usize = FIRST;
pub const TURBINE: usize = FIRST + 1;
pub const BLADES: usize = FIRST + 2;
pub const RIG: usize = FIRST + 3;
pub const CARRIER: usize = FIRST + 4;
pub const DAM: usize = FIRST + 5;
pub const WATER: usize = FIRST + 6;
pub const COOLER: usize = FIRST + 7;
pub const HALLS: usize = FIRST + 8;
pub const PANELS: usize = FIRST + 9;
pub const BEACON: usize = FIRST + 10;
pub const EAR: usize = FIRST + 11;
pub const EAR_FOOT: usize = FIRST + 12;
pub const DOMES: usize = FIRST + 13;
pub const CASTLE: usize = FIRST + 14;
pub const LIGHT: usize = FIRST + 15;
pub const BERG: usize = FIRST + 16;
pub const BALLOON: usize = FIRST + 19;
pub const VILLAGE: usize = FIRST + 23;
pub const DIGGER: usize = FIRST + 26;
pub const CARGO: usize = FIRST + 27;
pub const LINER: usize = FIRST + 28;
pub const RING: usize = FIRST + 29;
pub const RING_FAR: usize = FIRST + 30;
pub const RUIN: usize = FIRST + 31;
pub const BLIMP: usize = FIRST + 32;
pub const CORE: usize = FIRST + 33;

/// The deck of the carrier: how high it is, half its length and half its width.
pub const DECK: (f32, f32, f32) = (20.0, 166.0, 34.0);
/// Where the wind and the listeners' dishes point.
pub const WIND_YAW: f32 = 2.0;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Spot {
    pub mesh: u32,
    /// How it moves: 0 not, 1 blades, 2 a balloon, 3 a dish.
    pub kind: u32,
    pub m: M34,
    /// From how far away it is drawn, and how large it is.
    pub far: f32,
    pub size: f32,
    first: u32,
    n: u32,
}
const MOST: usize = 460;
const CELL: f32 = 1000.0;
const SIDE: usize = 64;
#[repr(C)]
pub struct Spots {
    pub list: [Spot; MOST],
    pub n: usize,
    /// Boxes in the frame of each kind of mesh, and which of them belong to it.
    boxes: [Block; 700],
    nboxes: usize,
    of: [(u32, u32, f32); MAX_MESHES],
    /// Which things reach into each square kilometre.
    cells: [(u32, u32); SIDE * SIDE],
    refs: [u32; 3000],
}

impl Spots {
    pub fn hits(&self, p: V3, r: f32) -> bool {
        let (i, j) = ((p.x / CELL).floor() as i32 + SIDE as i32 / 2, (p.z / CELL).floor() as i32 + SIDE as i32 / 2);
        if i < 0 || j < 0 || i >= SIDE as i32 || j >= SIDE as i32 {
            return false;
        }
        let (first, n) = self.cells[j as usize * SIDE + i as usize];
        for k in first..first + n {
            let s = &self.list[self.refs[k as usize] as usize];
            let d = p - s.m.t;
            if d.dot(d) > (s.size + r) * (s.size + r) {
                continue;
            }
            let q = s.m.back(d);
            for b in s.first..s.first + s.n {
                let b = &self.boxes[b as usize];
                if q.x < b.hi.x + r && q.x > b.lo.x - r && q.y < b.hi.y + r && q.y > b.lo.y - r && q.z < b.hi.z + r && q.z > b.lo.z - r {
                    return true;
                }
            }
        }
        false
    }
    /// Closes a mesh, with the boxes that go with it.
    fn close(&mut self, b: &mut Bench, s: &mut Shapes, id: usize, boxes: &[(V3, V3)]) {
        let first = self.nboxes;
        for (lo, hi) in boxes {
            self.boxes[self.nboxes] = Block { lo: *lo, hi: *hi };
            self.nboxes += 1;
        }
        b.finish(s, id);
        let far = |a: V3, c: V3| max(abs(a.x), abs(c.x)) + max(abs(a.y), abs(c.y)) + max(abs(a.z), abs(c.z));
        let mut size: f32 = 0.0;
        for (lo, hi) in boxes {
            size = max(size, far(*lo, *hi));
        }
        self.of[id] = (first as u32, boxes.len() as u32, size);
    }
    pub fn put(&mut self, mesh: usize, m: M34, far: f32, kind: u32) {
        if self.n >= MOST {
            return;
        }
        let (first, n, size) = self.of[mesh];
        self.list[self.n] = Spot { mesh: mesh as u32, kind, m, far, size, first, n };
        self.n += 1;
    }

    // ------------------------------------------------------------ meshes
    pub fn build(&mut self, b: &mut Bench, s: &mut Shapes, land: &Land) {
        (self.n, self.nboxes) = (0, 0);
        self.tunnel(b, s, land.long);
        self.power(b, s);
        self.sea(b, s);
        self.mountains(b, s);
        self.plains(b, s);
        self.place(land);
        if land.chart.real != 0 {
            self.n = 0;
        }
        self.sort();
    }
    fn tunnel(&mut self, b: &mut Bench, s: &mut Shapes, long: f32) {
        let (w, h, mid) = (TUBE_W, TUBE_H, 0.5 * long);
        b.begin();
        // A stretch of tunnel from `a` to `e` metres.
        let mut stretch = |b: &mut Bench, a: f32, e: f32| {
            let c = 21.0;
            let o = [(-w, 0.0), (w, 0.0), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, 0.0)];
            for k in 0..6 {
                b.ink(mat::STONE, [0x4a4d50u32, 0x6d6f70, 0x5a5d60, 0x515457, 0x5a5d60, 0x6d6f70][k]);
                let (p, q) = (o[k], o[k + 1]);
                // Long faces are cut, or their numbers lose their ends.
                let n = ((e - a) / 200.0).ceil() as i32;
                for i in 0..n {
                    let (z0, z1) = (-mix(a, e, i as f32 / n as f32), -mix(a, e, (i + 1) as f32 / n as f32));
                    b.flat(v3(p.0, p.1, z0), v3(q.0, q.1, z0), v3(q.0, q.1, z1), v3(p.0, p.1, z1));
                }
            }
            // Ribs, with a lamp on each side.
            let n = ((e - a) / 56.0) as i32;
            for i in 0..n {
                let z = -(a + 56.0 * (i as f32 + 0.5));
                b.ink(mat::HULL, 0x7a7d78);
                for x in [-w + 1.0, w - 1.0] {
                    walls(b, v3(x - 1.0, 0.0, z - 1.4), v3(x + 1.0, h - c, z + 1.4));
                }
                slab(b, v3(-w + c, h - 2.2, z - 1.4), v3(w - c, h, z + 1.4));
                b.ink(mat::LAMP, if i % 4 == 3 { 0xff5a20 } else { 0xffd9a0 });
                for x in [-w + 2.2, w - 2.2] {
                    for y in [20.0f32, 58.0] {
                        b.flat(v3(x, y, z - 13.0), v3(x, y, z + 13.0), v3(x, y + 2.0, z + 13.0), v3(x, y + 2.0, z - 13.0));
                    }
                }
                b.ink(mat::LAMP, 0xdfe8ff);
                for x in [-26.0f32, 0.0, 26.0] {
                    b.flat(v3(x - 4.0, h - 2.4, z - 8.0), v3(x + 4.0, h - 2.4, z - 8.0), v3(x + 4.0, h - 2.4, z + 8.0), v3(x - 4.0, h - 2.4, z + 8.0));
                }
            }
            // Pipes along the walls and a line down the middle of the floor.
            b.ink(mat::METAL, 0x8a6a40);
            for (x, y, r) in [(-w + 3.0, 40.0f32, 1.9f32), (-w + 2.4, 46.0, 1.1), (w - 3.2, 11.0, 2.2), (w - 2.4, 38.0, 1.2)] {
                b.rod(v3(x, y, -a), v3(x, y, -e), r, r, 7);
            }
            b.ink(mat::LAMP, 0x20c0ff);
            // Three lines, so that the eye has something to hold on to in so wide a room.
            for x in [-w * 0.55, 0.0, w * 0.55] {
                let n = ((e - a) / 200.0).ceil() as i32;
                for i in 0..n {
                    let (z0, z1) = (-mix(a, e, i as f32 / n as f32), -mix(a, e, (i + 1) as f32 / n as f32));
                    b.flat(v3(x - 0.6, 0.15, z0), v3(x + 0.6, 0.15, z0), v3(x + 0.6, 0.15, z1), v3(x - 0.6, 0.15, z1));
                }
            }
        };
        stretch(b, -30.0, mid - HALL);
        stretch(b, mid + HALL, long + 30.0);
        // The hall: walls, a roof on arches, and the ends around the openings.
        let (hw, hh) = (HALL_W, HALL_H);
        let (z0, z1) = (-(mid - HALL), -(mid + HALL));
        b.ink(mat::STONE, 0x55585a);
        b.flat(v3(-hw, 0.0, z0), v3(hw, 0.0, z0), v3(hw, 0.0, z1), v3(-hw, 0.0, z1));
        b.ink(mat::STONE, 0x5f6366);
        b.flat(v3(-hw, 0.0, z0), v3(-hw, 0.0, z1), v3(-hw, hh, z1), v3(-hw, hh, z0));
        b.flat(v3(hw, 0.0, z0), v3(hw, 0.0, z1), v3(hw, hh, z1), v3(hw, hh, z0));
        b.flat(v3(-hw, hh, z0), v3(hw, hh, z0), v3(hw, hh, z1), v3(-hw, hh, z1));
        for z in [z0, z1] {
            b.flat(v3(-hw, 0.0, z), v3(-w, 0.0, z), v3(-w, hh, z), v3(-hw, hh, z));
            b.flat(v3(w, 0.0, z), v3(hw, 0.0, z), v3(hw, hh, z), v3(w, hh, z));
            b.flat(v3(-w, h, z), v3(w, h, z), v3(w, hh, z), v3(-w, hh, z));
        }
        for i in 0..13 {
            let z = mix(z0, z1, (i as f32 + 0.5) / 13.0);
            b.ink(mat::HULL, 0x6a6e6c);
            for x in [-hw + 3.0, hw - 3.0] {
                walls(b, v3(x - 3.0, 0.0, z - 3.0), v3(x + 3.0, hh, z + 3.0));
            }
            slab(b, v3(-hw, hh - 5.0, z - 1.5), v3(hw, hh - 2.0, z + 1.5));
            b.ink(mat::LAMP, 0xfff0d0);
            for x in [-130.0f32, -65.0, 0.0, 65.0, 130.0] {
                b.flat(v3(x - 13.0, hh - 5.3, z - 5.0), v3(x + 13.0, hh - 5.3, z - 5.0), v3(x + 13.0, hh - 5.3, z + 5.0), v3(x - 13.0, hh - 5.3, z + 5.0));
            }
            b.ink(mat::LAMP, 0xff3a18);
            for x in [-hw + 6.2, hw - 6.2] {
                b.flat(v3(x, 60.0, z - 1.6), v3(x, 60.0, z + 1.6), v3(x, 110.0, z + 1.6), v3(x, 110.0, z - 1.6));
            }
        }
        // Tanks along the hall, taller ones behind, and walks that cross high above them.
        for i in 0..9 {
            let z = mix(z0, z1, (i as f32 + 0.5) / 9.0) + 12.0;
            for (x, r, high) in [(-112.0f32, 15.0f32, 34.0f32), (112.0, 15.0, 34.0), (-160.0, 19.0, 72.0), (160.0, 19.0, 72.0)] {
                b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(x, 0.0, z) });
                b.ink(mat::HULL, if (i + (r > 16.0) as i32) % 2 == 0 { 0xb8bab4 } else { 0x8a4a30 });
                b.lathe(&[(r, 0.0), (r, high), (r * 0.75, high + r * 0.4), (0.0, high + r * 0.55)], 16, false);
                b.at(IDENT);
            }
        }
        for k in 0..4 {
            let z = mix(z0, z1, (k as f32 + 0.5) / 4.0) + 45.0;
            b.ink(mat::HULL, 0x5c6264);
            slab(b, v3(-hw, 158.0, z - 4.0), v3(hw, 161.0, z + 4.0));
            b.ink(mat::LAMP, 0xffb060);
            for e in [z - 4.2, z + 4.2] {
                b.flat(v3(-hw, 159.0, e), v3(hw, 159.0, e), v3(hw, 160.0, e), v3(-hw, 160.0, e));
            }
        }
        // What makes the way harder: gates half closed.
        for (t, x0, y0, x1, y1) in BARS {
            let z = -long * t;
            b.ink(mat::HULL, 0x8a7a30);
            slab(b, v3(x0, y0, z - 2.5), v3(x1, y1, z + 2.5));
            b.ink(mat::LAMP, 0xff4a10);
            for e in [z - 2.7, z + 2.7] {
                if x1 - x0 > 100.0 {
                    let y = if y0 > 0.0 { y0 + 1.0 } else { y1 - 1.0 };
                    b.flat(v3(x0, y - 0.6, e), v3(x1, y - 0.6, e), v3(x1, y + 0.6, e), v3(x0, y + 0.6, e));
                } else {
                    for x in [x0 + 0.8, x1 - 0.8] {
                        b.flat(v3(x - 0.5, y0, e), v3(x + 0.5, y0, e), v3(x + 0.5, y1, e), v3(x - 0.5, y1, e));
                    }
                }
            }
        }
        // Frames around both mouths.
        for z in [30.0, -long - 30.0] {
            b.ink(mat::STONE, 0x8d8b84);
            for (lo, hi) in [(v3(-w - 16.0, -40.0, z - 9.0), v3(-w, h + 18.0, z + 9.0)), (v3(w, -40.0, z - 9.0), v3(w + 16.0, h + 18.0, z + 9.0)), (v3(-w, h, z - 9.0), v3(w, h + 18.0, z + 9.0)), (v3(-w, -40.0, z - 9.0), v3(w, 0.0, z + 9.0))] {
                slab(b, lo, hi);
            }
            b.ink(mat::LAMP, 0xff3018);
            let e = if z > 0.0 { z + 9.3 } else { z - 9.3 };
            for x in [-w - 8.0, w + 8.0] {
                b.flat(v3(x - 2.0, 4.0, e), v3(x + 2.0, 4.0, e), v3(x + 2.0, h, e), v3(x - 2.0, h, e));
            }
        }
        // The outside of the tube, where it stands free of the rock.
        b.ink(mat::STONE, 0x77766f);
        for (a, e) in [(-30.0f32, 420.0f32), (long - 420.0, long + 30.0)] {
            let o = [(-w - 6.0, -30.0), (-w - 6.0, h - 6.0), (-w + 8.0, h + 6.0), (w - 8.0, h + 6.0), (w + 6.0, h - 6.0), (w + 6.0, -30.0)];
            for k in 0..5 {
                b.flat(v3(o[k].0, o[k].1, -a), v3(o[k + 1].0, o[k + 1].1, -a), v3(o[k + 1].0, o[k + 1].1, -e), v3(o[k].0, o[k].1, -e));
            }
        }
        let mut boxes = [(ZERO, ZERO); 32];
        let mut n = 0;
        let mut add = |lo: V3, hi: V3| {
            boxes[n] = (lo, hi);
            n += 1;
        };
        for (a, e) in [(-39.0, mid - HALL), (mid + HALL, long + 39.0)] {
            add(v3(-w - 9.0, -9.0, -e), v3(-w, h + 9.0, -a));
            add(v3(w, -9.0, -e), v3(w + 9.0, h + 9.0, -a));
            add(v3(-w, h, -e), v3(w, h + 9.0, -a));
            add(v3(-w, -9.0, -e), v3(w, 0.0, -a));
        }
        add(v3(-hw - 9.0, -9.0, z1), v3(-hw, hh + 9.0, z0));
        add(v3(hw, -9.0, z1), v3(hw + 9.0, hh + 9.0, z0));
        add(v3(-hw, hh, z1), v3(hw, hh + 9.0, z0));
        add(v3(-hw, -9.0, z1), v3(hw, 0.0, z0));
        for z in [z0 + 4.0, z1 - 4.0] {
            add(v3(-hw, 0.0, z - 4.0), v3(-w, hh, z + 4.0));
            add(v3(w, 0.0, z - 4.0), v3(hw, hh, z + 4.0));
            add(v3(-w, h, z - 4.0), v3(w, hh, z + 4.0));
        }
        for k in 0..4 {
            let z = mix(z0, z1, (k as f32 + 0.5) / 4.0) + 45.0;
            add(v3(-hw, 158.0, z - 4.0), v3(hw, 161.0, z + 4.0));
        }
        for (t, x0, y0, x1, y1) in BARS {
            add(v3(x0, y0, -long * t - 2.5), v3(x1, y1, -long * t + 2.5));
        }
        self.close(b, s, TUNNEL, &boxes[..n]);

        // What burns in the middle of the hall.
        b.begin();
        b.ink(mat::METAL, 0x9a9ea2);
        b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO });
        b.lathe(&[(24.0, 0.0), (22.0, 6.0), (9.0, 16.0), (6.0, HEART - 24.0)], 20, false);
        b.lathe(&[(6.0, HEART + 24.0), (9.0, HALL_H - 60.0), (14.0, HALL_H - 14.0), (22.0, HALL_H)], 20, false);
        for d in [-18.0f32, -9.0, 9.0, 18.0] {
            let y = HEART + d;
            let r = 20.0 - abs(d) * 0.35;
            b.lathe(&[(r, y - 1.2), (r + 2.0, y), (r, y + 1.2), (r - 2.0, y), (r, y - 1.2)], 24, true);
        }
        b.ink(mat::LAMP, 0x30c8ff);
        b.at(IDENT);
        b.ball(v3(0.0, HEART, 0.0), v3(14.0, 14.0, 14.0), 12);
        b.ink(mat::METAL, 0x5a5e62);
        for k in 0..4 {
            let a = 0.5 * PI * k as f32 + 0.4;
            b.rod(v3(16.0 * cos(a), 0.0, 16.0 * sin(a)), v3(13.0 * cos(a), 112.0, 13.0 * sin(a)), 0.9, 0.9, 7);
        }
        b.finish(s, CORE);
    }
    fn power(&mut self, b: &mut Bench, s: &mut Shapes) {
        let up = M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO };
        // A wind turbine: its tower, and blades that turn about `z`.
        b.begin();
        b.ink(mat::PLASTIC, 0xd8dcdd);
        b.at(up);
        b.lathe(&[(3.4, -30.0), (3.2, 4.0), (1.9, 118.0)], 14, false);
        b.at(IDENT);
        b.block(v3(0.0, 120.0, 1.5), v3(2.2, 2.3, 6.5), 0.8);
        b.ink(mat::PLASTIC, 0xd8a020);
        b.at(up);
        b.lathe(&[(4.6, -30.0), (4.6, 9.0), (3.3, 9.0)], 14, true);
        b.at(IDENT);
        self.close(b, s, TURBINE, &[(v3(-3.4, -30.0, -3.4), v3(3.4, 123.0, 8.0))]);
        b.begin();
        b.ink(mat::PLASTIC, 0xe4e7e8);
        b.ball(ZERO, v3(2.3, 2.3, 3.2), 7);
        for k in 0..3 {
            b.at(M34::roll(TAU * k as f32 / 3.0));
            b.plate(ZERO, v3(1.0, 0.0, 0.18).norm(), UP, &[(-1.3, 1.5), (1.4, 1.5), (2.6, 12.0), (0.9, 62.0), (-0.3, 62.0), (-1.4, 12.0)], 0.35, 0.2);
        }
        b.at(IDENT);
        b.finish(s, BLADES);

        // The power station: towers that steam, and the halls beside them.
        b.begin();
        b.ink(mat::STONE, 0xb9b6ae);
        b.at(up);
        b.lathe(&[(47.0, 8.0), (38.0, 45.0), (31.0, 85.0), (30.0, 100.0), (33.0, 130.0), (31.5, 130.0), (28.5, 100.0), (29.5, 85.0), (36.5, 45.0), (45.0, 8.0)], 32, false);
        b.ink(mat::PLASTIC, 0xb03a28);
        b.lathe(&[(33.2, 122.0), (33.6, 129.0)], 32, true);
        for k in 0..18 {
            let a = TAU * k as f32 / 18.0;
            b.at(IDENT);
            b.ink(mat::STONE, 0x9a978f);
            b.rod(v3(50.0 * cos(a), -4.0, 50.0 * sin(a)), v3(46.5 * cos(a + 0.1), 9.0, 46.5 * sin(a + 0.1)), 0.9, 0.9, 5);
        }
        self.close(b, s, COOLER, &[(v3(-34.0, 0.0, -34.0), v3(34.0, 60.0, 34.0)), (v3(-28.0, 60.0, -28.0), v3(28.0, 130.0, 28.0))]);
        b.begin();
        b.ink(mat::HOUSE, 0x9aa4aa);
        walls(b, v3(-90.0, -8.0, -28.0), v3(90.0, 36.0, 28.0));
        b.ink(mat::HOUSE, 0x6f7a80);
        walls(b, v3(-60.0, -8.0, 40.0), v3(40.0, 52.0, 74.0));
        b.ink(mat::STONE, 0xc4c2ba);
        b.at(M34 { t: v3(-30.0, 0.0, -66.0), ..up });
        b.lathe(&[(22.0, -8.0), (22.0, 34.0), (18.0, 46.0), (9.0, 53.0), (0.0, 55.0)], 24, false);
        b.at(M34 { t: v3(40.0, 0.0, -66.0), ..up });
        b.lathe(&[(22.0, -8.0), (22.0, 34.0), (18.0, 46.0), (9.0, 53.0), (0.0, 55.0)], 24, false);
        b.at(IDENT);
        for x in [70.0f32, 96.0] {
            for k in 0..8 {
                b.ink(mat::PLASTIC, if k % 2 == 0 { 0xd6d6d0 } else { 0xb03a28 });
                b.at(M34 { t: v3(x, 0.0, 58.0), ..up });
                let y = k as f32 * 19.0 - 6.0;
                b.lathe(&[(4.6 - 0.2 * k as f32, y), (4.4 - 0.2 * k as f32, y + 19.0)], 12, false);
                b.at(IDENT);
            }
        }
        b.ink(mat::METAL, 0x8d9194);
        for k in 0..12 {
            let (x, z) = (-150.0 + 9.0 * (k % 6) as f32, -30.0 + 26.0 * (k / 6) as f32);
            b.rod(v3(x, 0.0, z), v3(x, 17.0, z), 0.4, 0.3, 5);
            b.rod(v3(x - 3.0, 15.0, z), v3(x + 3.0, 15.0, z), 0.25, 0.25, 5);
        }
        self.close(b, s, HALLS, &[(v3(-90.0, -8.0, -28.0), v3(90.0, 36.0, 28.0)), (v3(-60.0, -8.0, 40.0), v3(40.0, 52.0, 74.0)), (v3(-52.0, 0.0, -88.0), v3(62.0, 46.0, -44.0)), (v3(65.0, 0.0, 53.0), v3(75.0, 146.0, 63.0)), (v3(91.0, 0.0, 53.0), v3(101.0, 146.0, 63.0))]);

        // Mirrors in rows, and the tower on which they throw the sun.
        b.begin();
        for i in 0..9 {
            for j in 0..10 {
                let (x, z) = (-88.0 + 22.0 * i as f32, -90.0 + 20.0 * j as f32);
                b.ink(mat::METAL, 0x33506e);
                let (n, u) = (v3(0.0, 0.80, 0.60), v3(8.5, 0.0, 0.0));
                let v = v3(0.0, 0.60, -0.80) * 6.0;
                let c = v3(x, 5.6, z);
                let _ = n;
                b.flat(c - u + v * -1.0, c + u - v, c + u + v, c - u + v);
                b.ink(mat::STONE, 0x8a8c8c);
                b.rod(v3(x, -3.0, z), v3(x, 5.4, z), 0.3, 0.3, 4);
            }
        }
        b.finish(s, PANELS);
        b.begin();
        b.ink(mat::STONE, 0xc9c6bd);
        b.at(up);
        b.lathe(&[(13.0, -6.0), (8.0, 60.0), (6.5, 150.0)], 18, false);
        b.ink(mat::LAMP, 0xfff4d0);
        b.lathe(&[(8.5, 150.0), (8.5, 172.0)], 18, false);
        b.ink(mat::STONE, 0x6a6c6c);
        b.lathe(&[(9.0, 172.0), (9.0, 180.0), (0.0, 182.0)], 18, true);
        b.at(IDENT);
        self.close(b, s, BEACON, &[(v3(-8.0, 0.0, -8.0), v3(8.0, 182.0, 8.0))]);
    }
    fn sea(&mut self, b: &mut Bench, s: &mut Shapes) {
        let up = M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO };
        // An oil platform.
        b.begin();
        b.ink(mat::HULL, 0xc08a20);
        for x in [-30.0f32, 30.0] {
            for z in [-30.0f32, 30.0] {
                b.rod(v3(x * 1.15, -40.0, z * 1.15), v3(x, 30.0, z), 3.6, 3.0, 10);
                b.rod(v3(x * 1.1, 4.0, z * 1.1), v3(-x, 26.0, z), 0.9, 0.9, 6);
                b.rod(v3(x * 1.1, 4.0, z * 1.1), v3(x, 26.0, -z), 0.9, 0.9, 6);
            }
        }
        b.ink(mat::HULL, 0x7d8488);
        slab(b, v3(-42.0, 29.0, -42.0), v3(42.0, 33.0, 42.0));
        slab(b, v3(-36.0, 43.0, -10.0), v3(18.0, 45.0, 38.0));
        let mut r = Rng::new(5);
        for k in 0..16 {
            b.ink(mat::HULL, [0xb8bab4u32, 0x9a4a2c, 0x4a6a80, 0xc8a040][k % 4]);
            let (x, z, h) = (r.range(-36.0, 30.0), r.range(-34.0, 32.0), r.range(5.0, 13.0));
            walls(b, v3(x, 33.0, z), v3(x + r.range(6.0, 13.0), 33.0 + h, z + r.range(6.0, 13.0)));
        }
        b.ink(mat::HULL, 0xb03a28);
        for (x, z) in [(-7.0f32, -7.0f32), (7.0, -7.0), (-7.0, 7.0), (7.0, 7.0)] {
            b.rod(v3(16.0 + x, 33.0, -20.0 + z), v3(16.0 + x * 0.25, 96.0, -20.0 + z * 0.25), 0.7, 0.5, 5);
        }
        for k in 0..7 {
            let (y, w) = (36.0 + 9.0 * k as f32, 7.0 - 0.78 * k as f32);
            for (a, c) in [((-w, -w), (w, -w)), ((w, -w), (w, w)), ((w, w), (-w, w)), ((-w, w), (-w, -w))] {
                b.rod(v3(16.0 + a.0, y, -20.0 + a.1), v3(16.0 + c.0 * 0.9, y + 8.0, -20.0 + c.1 * 0.9), 0.35, 0.35, 4);
            }
        }
        // The arm with the flame, and a place for helicopters.
        b.ink(mat::HULL, 0xc4c6c0);
        b.rod(v3(-40.0, 33.0, -30.0), v3(-92.0, 74.0, -52.0), 1.3, 0.8, 6);
        b.ink(mat::HULL, 0x3a6a4a);
        b.at(M34 { t: v3(40.0, 0.0, 34.0), ..up });
        b.lathe(&[(0.0, 46.0), (15.0, 46.0), (15.0, 47.2), (0.0, 47.3)], 16, true);
        b.at(IDENT);
        b.rod(v3(36.0, 33.0, 30.0), v3(40.0, 46.0, 34.0), 1.2, 1.2, 6);
        self.close(b, s, RIG, &[(v3(-42.0, 28.0, -42.0), v3(42.0, 47.0, 42.0)), (v3(9.0, 47.0, -27.0), v3(23.0, 96.0, -13.0)), (v3(-34.0, 0.0, -34.0), v3(-27.0, 28.0, -27.0)), (v3(27.0, 0.0, -34.0), v3(34.0, 28.0, -27.0)), (v3(-34.0, 0.0, 27.0), v3(-27.0, 28.0, 34.0)), (v3(27.0, 0.0, 27.0), v3(34.0, 28.0, 34.0))]);

        // The carrier. Aircraft land from `+z` and leave towards `-z`.
        b.begin();
        let (deck, long, wide) = DECK;
        b.ink(mat::STEEL, 0x6d757a);
        b.twin = true;
        b.sheet(40, 5, true, |i, j| {
            let (z, t) = (-long - 6.0 + (2.0 * long + 8.0) * i as f32 / 40.0, j as f32 / 5.0);
            let bow = smooth(-long - 8.0, -long + 95.0, z);
            v3(max(19.0 * bow.sqrt() * (0.72 + 0.28 * t), 0.1), mix(-6.0, deck - 3.0, t), z)
        }, |_| (0.0, 0.0));
        b.twin = false;
        b.ink(mat::STEEL, 0x5a6166);
        // The hull ends at a wall, and the deck reaches out over it.
        walls(b, v3(-18.0, -6.0, long - 4.0), v3(18.0, deck - 3.0, long + 1.0));
        b.ink(mat::ROAD, 0x3c3f41);
        let edge = [(-24.0f32, -long), (22.0, -long), (30.0, -long + 80.0), (34.0, 20.0), (34.0, 110.0), (26.0, long), (-24.0, long), (-36.0, 90.0), (-36.0, -40.0), (-26.0, -90.0)];
        for k in 0..edge.len() {
            let (p, q) = (edge[k], edge[(k + 1) % edge.len()]);
            b.tri(corner(v3(0.0, deck, 0.0), UP, 0.0, 0.0), corner(v3(p.0, deck, p.1), UP, 0.0, 0.0), corner(v3(q.0, deck, q.1), UP, 0.0, 0.0));
        }
        b.ink(mat::STEEL, 0x6d757a);
        for k in 0..edge.len() {
            let (p, q) = (edge[k], edge[(k + 1) % edge.len()]);
            b.flat(v3(p.0, deck - 3.0, p.1), v3(q.0, deck - 3.0, q.1), v3(q.0, deck, q.1), v3(p.0, deck, p.1));
            b.flat(v3(p.0 * 0.62, deck - 8.0, p.1 * 0.97), v3(q.0 * 0.62, deck - 8.0, q.1 * 0.97), v3(q.0, deck - 3.0, q.1), v3(p.0, deck - 3.0, p.1));
        }
        // Lines on the deck: the middle, the edges, and the wires.
        let y = deck + 0.06;
        b.ink(mat::PLASTIC, 0xe8e6dc);
        for (x, w) in [(-14.0f32, 0.35f32), (14.0, 0.35)] {
            b.flat(v3(x - w, y, long - 6.0), v3(x + w, y, long - 6.0), v3(x + w, y, -long + 6.0), v3(x - w, y, -long + 6.0));
        }
        for k in 0..15 {
            let z = long - 12.0 - 22.0 * k as f32;
            b.ink(mat::PLASTIC, 0xe0b020);
            b.flat(v3(-0.4, y, z), v3(0.4, y, z), v3(0.4, y, z - 12.0), v3(-0.4, y, z - 12.0));
        }
        b.ink(mat::METAL, 0x24282a);
        for k in 0..4 {
            let z = long - 52.0 - 13.0 * k as f32;
            b.rod(v3(-16.0, y + 0.1, z), v3(16.0, y + 0.1, z), 0.12, 0.12, 4);
        }
        // The island.
        b.ink(mat::STEEL, 0x7d868b);
        for (lo, hi) in [(v3(22.0, deck, 2.0), v3(32.0, deck + 14.0, 40.0)), (v3(23.0, deck + 14.0, 5.0), v3(31.5, deck + 21.0, 30.0)), (v3(24.0, deck + 21.0, 8.0), v3(31.0, deck + 26.0, 22.0))] {
            walls(b, lo, hi);
        }
        b.ink(mat::METAL, 0x14181c);
        walls(b, v3(22.8, deck + 16.5, 4.8), v3(31.7, deck + 19.0, 30.2));
        b.ink(mat::STEEL, 0x8b9398);
        b.rod(v3(27.5, deck + 26.0, 15.0), v3(27.5, deck + 48.0, 15.0), 0.7, 0.25, 8);
        for h in [33.0f32, 38.0, 43.0] {
            b.rod(v3(23.5, deck + h, 15.0), v3(31.5, deck + h, 15.0), 0.18, 0.18, 5);
        }
        b.ink(mat::PLASTIC, 0xd8dcdc);
        b.ball(v3(27.5, deck + 29.0, 26.0), v3(2.4, 2.4, 2.4), 9);
        // What makes an island of steel look lived in: lit windows, walks with rails, aerials and boxes.
        b.ink(mat::LAMP, 0xffcf90);
        for (lo, hi) in [(v3(21.95, deck + 8.2, 6.0), v3(32.05, deck + 8.7, 12.0)), (v3(21.95, deck + 8.2, 20.0), v3(32.05, deck + 8.7, 34.0)), (v3(23.95, deck + 23.4, 9.0), v3(31.05, deck + 24.4, 21.0))] {
            walls(b, lo, hi);
        }
        b.ink(mat::STEEL, 0x6d757a);
        for h in [6.0f32, 13.8, 20.8] {
            walls(b, v3(20.6, deck + h, 1.0 + h * 0.14), v3(33.2, deck + h + 0.25, 41.0 - h * 0.5));
        }
        props::clutter(b, 61, 26, 0.6, |x, z| v3(mix(23.4, 31.4, x), deck + 14.0, mix(31.0, 39.0, z)));
        props::clutter(b, 62, 14, 0.5, |x, z| v3(mix(25.0, 30.4, x), deck + 26.0, mix(9.0, 21.0, z)));
        props::clutter(b, 63, 18, 0.7, |x, z| v3(mix(30.0, 33.2, x), deck, mix(44.0, 80.0, z)));
        b.ink(mat::STEEL, 0x9aa3a8);
        b.block(v3(27.5, deck + 45.0, 15.4), v3(3.6, 1.0, 0.25), 0.0);
        b.block(v3(23.4, deck + 11.0, 40.6), v3(0.5, 2.4, 0.3), 0.0);
        b.rod(v3(24.0, deck + 26.0, 9.4), v3(23.2, deck + 39.0, 9.0), 0.12, 0.05, 5);
        b.rod(v3(31.0, deck + 26.0, 20.0), v3(32.0, deck + 37.0, 20.6), 0.12, 0.05, 5);
        b.ink(mat::PLASTIC, 0x8a9298);
        for k in 0..19 {
            let z0 = 1.6 + 2.0 * k as f32;
            for h in [6.25f32, 14.05] {
                for x in [20.7f32, 33.1] {
                    b.flat(v3(x, deck + h, z0), v3(x, deck + h, z0 + 0.08), v3(x, deck + h + 1.1, z0 + 0.08), v3(x, deck + h + 1.1, z0));
                    b.flat(v3(x, deck + h + 1.0, z0), v3(x, deck + h + 1.0, z0 + 2.0), v3(x, deck + h + 1.08, z0 + 2.0), v3(x, deck + h + 1.08, z0));
                }
            }
        }
        // Boats and guns below the edge of the deck.
        b.ink(mat::STEEL, 0x5d656a);
        for z in [-70.0f32, 40.0, 96.0] {
            props::quick_gun(b, v3(29.0, deck - 6.0, z), 0.9);
        }
        b.ink(mat::PLASTIC, 0xc8571e);
        for z in [-20.0f32, -8.0, 60.0, 72.0] {
            b.ball(v3(25.5, deck - 7.5, z), v3(1.2, 1.1, 3.6), 6);
        }
        self.close(b, s, CARRIER, &[(v3(-24.0, -6.0, -long), v3(26.0, deck, long)), (v3(-36.0, deck - 3.0, -40.0), v3(34.0, deck, 110.0)), (v3(22.0, deck, 2.0), v3(32.0, deck + 26.0, 40.0)), (v3(27.0, deck + 26.0, 14.0), v3(28.0, deck + 48.0, 16.0))]);

        // Ice: a lump, and what the sea has cut from it.
        for k in 0..3 {
            b.begin();
            b.ink(mat::PLASTIC, [0xe6f0f5u32, 0xd8e9f2, 0xeef4f6][k]);
            let e = k as f32 * 17.0;
            let f = |i: i32, j: i32| {
                let (a, t) = (TAU * j as f32 / 14.0, clamp(i as f32 / 7.0, 0.0, 1.0));
                let c = noise2(cos(a) * 1.6 + e, sin(a) * 1.6 + 4.0);
                let r = (62.0 + 70.0 * c) * (1.0 - t * t * (0.55 + 0.45 * noise2(a * 2.0 + e, t * 3.0))) * if i >= 7 { 0.02 } else { 1.0 };
                let h = [58.0f32, 34.0, 82.0][k] * t * (0.75 + 0.5 * noise2(cos(a) * 1.1 + e + 9.0, sin(a) * 1.1));
                v3(cos(a) * r, h - 6.0, sin(a) * r)
            };
            for i in 0..7 {
                for j in 0..14 {
                    b.flat(f(i, j), f(i, j + 1), f(i + 1, j + 1), f(i + 1, j));
                }
            }
            let h = [44.0f32, 26.0, 62.0][k];
            self.close(b, s, BERG + k, &[(v3(-46.0, -6.0, -46.0), v3(46.0, h * 0.5, 46.0)), (v3(-24.0, h * 0.5, -24.0), v3(24.0, h, 24.0))]);
        }
        // A ship full of boxes.
        b.begin();
        b.ink(mat::HULL, 0x5a2420);
        b.twin = true;
        b.sheet(30, 3, true, |i, j| {
            let z = -110.0 + 220.0 * i as f32 / 30.0;
            v3(max(15.5 * smooth(-112.0, -62.0, z).sqrt() * (1.0 - 0.15 * smooth(80.0, 110.0, z)), 0.1), mix(-5.0, 13.0 + 4.0 * smooth(-70.0, -110.0, z), j as f32 / 3.0), z)
        }, |_| (0.0, 0.0));
        b.twin = false;
        b.ink(mat::HULL, 0x6a6e6a);
        b.flat(v3(-13.0, 12.8, 110.0), v3(13.0, 12.8, 110.0), v3(13.0, 12.8, -76.0), v3(-13.0, 12.8, -76.0));
        walls(b, v3(-13.0, -5.0, 108.0), v3(13.0, 13.0, 110.0));
        let mut r = Rng::new(77);
        for i in 0..11 {
            for j in 0..5 {
                let n = 2 + (r.f() * 4.0) as i32;
                b.ink(mat::HULL, [0xa03a24u32, 0x2c5a86, 0x3d7a4a, 0xc08a2a, 0x8d9296, 0x7a2f3a][(r.next() % 6) as usize]);
                let (x, z) = (-12.6 + 5.1 * j as f32, -72.0 + 13.6 * i as f32);
                walls(b, v3(x, 13.0, z), v3(x + 4.8, 13.0 + 2.7 * n as f32, z + 12.6));
            }
        }
        b.ink(mat::HOUSE, 0xe0ddd2);
        walls(b, v3(-13.0, 13.0, 82.0), v3(13.0, 38.0, 96.0));
        b.ink(mat::METAL, 0x14181c);
        walls(b, v3(-15.5, 34.0, 81.5), v3(15.5, 36.8, 90.0));
        b.finish(s, CARGO);
        // The lighthouse.
        b.begin();
        b.at(up);
        for k in 0..5 {
            b.ink(mat::PLASTIC, if k % 2 == 0 { 0xe6e4da } else { 0xb8322a });
            let y = k as f32 * 9.0;
            b.lathe(&[(5.4 - 0.42 * k as f32, if k == 0 { -6.0 } else { y }), (4.98 - 0.42 * k as f32, y + 9.0)], 16, false);
        }
        b.ink(mat::LAMP, 0xfff0c0);
        b.lathe(&[(2.2, 45.0), (2.2, 49.0)], 12, false);
        b.ink(mat::PLASTIC, 0xb8322a);
        b.lathe(&[(3.6, 44.0), (3.6, 45.0), (2.4, 45.0)], 14, true);
        b.lathe(&[(2.7, 49.0), (0.0, 52.5)], 12, true);
        b.at(IDENT);
        b.ink(mat::HOUSE, 0xe0ddd2);
        walls(b, v3(8.0, -6.0, -5.0), v3(22.0, 6.0, 5.0));
        self.close(b, s, LIGHT, &[(v3(-4.5, -6.0, -4.5), v3(4.5, 52.0, 4.5)), (v3(8.0, -6.0, -5.0), v3(22.0, 6.0, 5.0))]);
    }
    fn mountains(&mut self, b: &mut Bench, s: &mut Shapes) {
        let up = M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO };
        // The dam, a bow against the lake, which lies towards `+z`. Its foot is far below its crest at zero.
        b.begin();
        let at = |k: i32, y: f32, out: f32| {
            let a = (k as f32 / 16.0 - 0.5) * 1.5;
            let r = 190.0 + out + (-y) * 0.10;
            v3(sin(a) * r, y, 190.0 - cos(a) * r)
        };
        for k in 0..16 {
            b.ink(mat::STONE, 0x8b8880);
            for (y0, y1) in [(-135.0f32, -90.0f32), (-90.0, -45.0), (-45.0, 0.0)] {
                b.flat(at(k + 1, y0, 0.0), at(k, y0, 0.0), at(k, y1, 0.0), at(k + 1, y1, 0.0));
            }
            b.flat(at(k, -20.0, -14.0), at(k + 1, -20.0, -14.0), at(k + 1, 0.0, -14.0), at(k, 0.0, -14.0));
            b.ink(mat::ROAD, 0x55575a);
            b.flat(at(k, 0.0, 0.0), at(k, 0.0, -14.0), at(k + 1, 0.0, -14.0), at(k + 1, 0.0, 0.0));
            b.ink(mat::STONE, 0xc9c6bc);
            b.flat(at(k + 1, 0.0, 0.0), at(k, 0.0, 0.0), at(k, 2.0, 0.0), at(k + 1, 2.0, 0.0));
            if k % 4 == 2 {
                walls(b, at(k, 0.0, -10.0) - v3(5.0, 0.0, 5.0), at(k, 13.0, -10.0) + v3(5.0, 0.0, 5.0));
            }
            // Water that falls through the gates.
            if (6..10).contains(&k) {
                b.ink(mat::PLASTIC, 0xb8c8d0);
                let o = |k: f32, y: f32| at(0, 0.0, 0.0) * 0.0 + {
                    let a = (k / 16.0 - 0.5) * 1.5;
                    let r = 190.6 + (-y) * 0.10 + 6.0 * smooth(-100.0, -135.0, y);
                    v3(sin(a) * r, y, 190.0 - cos(a) * r)
                };
                for (y0, y1) in [(-135.0f32, -80.0f32), (-80.0, -8.0)] {
                    b.flat(o(k as f32 + 0.8, y0), o(k as f32 + 0.2, y0), o(k as f32 + 0.2, y1), o(k as f32 + 0.8, y1));
                }
            }
        }
        self.close(b, s, DAM, &[(v3(-62.0, -135.0, -16.0), v3(62.0, 1.0, 14.0)), (v3(-128.0, -135.0, 4.0), v3(-62.0, 1.0, 52.0)), (v3(62.0, -135.0, 4.0), v3(128.0, 1.0, 52.0))]);
        // The lake.
        b.begin();
        b.ink(mat::WATER, 0x203840);
        for i in 0..4 {
            for j in 0..3 {
                let (x, z) = (-3150.0 + 1575.0 * i as f32, -2300.0 + 1533.0 * j as f32);
                b.flat(v3(x, 0.0, z + 1533.0), v3(x + 1575.0, 0.0, z + 1533.0), v3(x + 1575.0, 0.0, z), v3(x, 0.0, z));
            }
        }
        b.finish(s, WATER);

        // A dish that listens to the sky, and what it stands on.
        b.begin();
        b.ink(mat::PLASTIC, 0xe2e4e2);
        b.at(M34::at(v3(0.0, 0.0, 0.0)));
        b.lathe(&[(0.0, 5.0), (6.0, 4.2), (14.0, 0.6), (21.0, -5.6), (27.0, -13.5), (27.4, -13.4), (21.0, -4.6), (14.0, 1.8), (6.0, 5.4), (0.0, 6.2)], 28, false);
        b.ink(mat::METAL, 0x9a9ea2);
        for k in 0..4 {
            let a = 0.5 * PI * k as f32;
            b.rod(v3(19.0 * cos(a), 19.0 * sin(a), -4.0), v3(1.4 * cos(a), 1.4 * sin(a), -29.0), 0.35, 0.3, 5);
        }
        b.ball(v3(0.0, 0.0, -29.0), v3(2.2, 2.2, 2.6), 6);
        b.block(v3(0.0, 0.0, 9.0), v3(5.0, 4.0, 4.5), 0.8);
        b.finish(s, EAR);
        b.begin();
        b.ink(mat::STONE, 0xc9c7be);
        b.at(up);
        b.lathe(&[(10.0, -8.0), (9.0, 6.0), (5.5, 14.0), (4.5, 27.0)], 16, false);
        b.at(IDENT);
        b.ink(mat::HOUSE, 0xb8b6ac);
        walls(b, v3(14.0, -8.0, -5.0), v3(28.0, 5.0, 6.0));
        self.close(b, s, EAR_FOOT, &[(v3(-9.0, -8.0, -9.0), v3(9.0, 24.0, 9.0)), (v3(-20.0, 24.0, -20.0), v3(20.0, 52.0, 20.0))]);

        // An observatory on a peak.
        b.begin();
        b.ink(mat::STONE, 0x8a8982);
        walls(b, v3(-46.0, -60.0, -34.0), v3(46.0, 0.0, 34.0));
        for (x, z, r) in [(-22.0f32, 0.0f32, 15.0f32), (20.0, 12.0, 10.0), (22.0, -16.0, 7.0)] {
            b.at(M34 { t: v3(x, 0.0, z), ..up });
            b.ink(mat::PLASTIC, 0xdadcd8);
            b.lathe(&[(r, 0.0), (r, r * 0.7)], 24, false);
            b.lathe(&[(r * 1.04, r * 0.7), (r * 0.98, r * 1.1), (r * 0.78, r * 1.4), (r * 0.42, r * 1.62), (0.0, r * 1.70)], 24, false);
            b.at(IDENT);
            b.ink(mat::METAL, 0x14181c);
            walls(b, v3(x - r * 0.14, r * 0.8, z - r * 1.03), v3(x + r * 0.14, r * 1.64, z + r * 0.1));
        }
        b.ink(mat::HOUSE, 0xc9c4ba);
        walls(b, v3(-4.0, 0.0, -28.0), v3(12.0, 9.0, 26.0));
        b.ink(mat::METAL, 0xb03a28);
        b.rod(v3(40.0, 0.0, 28.0), v3(40.0, 46.0, 28.0), 0.6, 0.2, 5);
        self.close(b, s, DOMES, &[(v3(-46.0, -60.0, -34.0), v3(46.0, 0.0, 34.0)), (v3(-36.0, 0.0, -14.0), v3(-8.0, 25.0, 14.0)), (v3(-4.0, 0.0, -28.0), v3(30.0, 15.0, 26.0))]);

        // The old castle.
        b.begin();
        let ring = [(-70.0f32, -50.0f32), (20.0, -72.0), (82.0, -20.0), (64.0, 52.0), (-20.0, 74.0), (-84.0, 26.0)];
        for k in 0..6 {
            let (p, q) = (ring[k], ring[(k + 1) % 6]);
            let d = v3(q.0 - p.0, 0.0, q.1 - p.1);
            let n = v3(-d.z, 0.0, d.x).norm() * 3.0;
            let (a, c) = (v3(p.0, 0.0, p.1), v3(q.0, 0.0, q.1));
            b.ink(mat::STONE, 0x8d8678);
            for (o, f) in [(n, 1.0f32), (-n, -1.0)] {
                let (x, y) = if f > 0.0 { (a + o, c + o) } else { (c + o, a + o) };
                b.flat(x - UP * 60.0, y - UP * 60.0, y + UP * 17.0, x + UP * 17.0);
            }
            b.flat(a + n + UP * 17.0, c + n + UP * 17.0, c - n + UP * 17.0, a - n + UP * 17.0);
            let teeth = (d.len() / 7.0) as i32;
            for i in 0..teeth {
                let e = a + d * ((i as f32 + 0.5) / teeth as f32) + UP * 17.0;
                walls(b, e - v3(1.6, 0.0, 1.6), e + v3(1.6, 2.6, 1.6));
            }
            b.at(M34 { t: a, ..up });
            b.lathe(&[(9.5, -60.0), (8.8, 27.0), (10.2, 28.0), (10.2, 32.0)], 14, true);
            b.ink(mat::PLASTIC, 0x4a3a34);
            b.lathe(&[(10.8, 32.0), (0.0, 50.0)], 14, true);
            b.at(IDENT);
        }
        b.ink(mat::STONE, 0x9a9384);
        walls(b, v3(-24.0, -40.0, -18.0), v3(16.0, 44.0, 20.0));
        b.at(M34 { t: v3(20.0, 0.0, 8.0), ..up });
        b.lathe(&[(11.0, -40.0), (10.0, 66.0), (12.0, 68.0), (12.0, 73.0)], 16, true);
        b.ink(mat::PLASTIC, 0x4a3a34);
        b.lathe(&[(12.6, 73.0), (0.0, 98.0)], 16, true);
        b.at(IDENT);
        self.close(b, s, CASTLE, &[(v3(-24.0, -40.0, -18.0), v3(16.0, 44.0, 20.0)), (v3(9.0, 0.0, -3.0), v3(31.0, 90.0, 19.0)), (v3(-79.0, 0.0, -59.0), v3(-61.0, 40.0, -41.0)), (v3(11.0, 0.0, -81.0), v3(29.0, 40.0, -63.0)), (v3(73.0, 0.0, -29.0), v3(91.0, 40.0, -11.0)), (v3(55.0, 0.0, 43.0), v3(73.0, 40.0, 61.0)), (v3(-29.0, 0.0, 65.0), v3(-11.0, 40.0, 83.0)), (v3(-93.0, 0.0, 17.0), v3(-75.0, 40.0, 35.0))]);

        // What is left of a laboratory on the island.
        b.begin();
        let mut r = Rng::new(41);
        for _ in 0..13 {
            b.ink(mat::HOUSE, [0x7a7770u32, 0x66645e, 0x8a867c][(r.next() % 3) as usize]);
            let (x, z) = (r.range(-130.0, 110.0), r.range(-100.0, 90.0));
            walls(b, v3(x, -14.0, z), v3(x + r.range(14.0, 34.0), r.range(5.0, 19.0), z + r.range(12.0, 28.0)));
        }
        b.ink(mat::PLASTIC, 0xc8cac4);
        // A broken ball: only its lower part stands.
        b.at(M34 { t: v3(10.0, 4.0, -10.0), ..up });
        b.lathe(&[(18.0, -16.0), (26.0, 2.0), (30.0, 18.0), (28.0, 30.0), (27.0, 30.0), (29.0, 18.0), (25.0, 2.0)], 22, true);
        b.at(IDENT);
        b.ink(mat::METAL, 0x7a4a30);
        for k in 0..7 {
            let a = 0.9 * k as f32;
            b.rod(v3(10.0 + 28.0 * cos(a), 33.0, -10.0 + 28.0 * sin(a)), v3(10.0 + 16.0 * cos(a), 52.0 - 2.0 * (k % 3) as f32, -10.0 + 16.0 * sin(a)), 0.5, 0.3, 5);
        }
        self.close(b, s, RUIN, &[(v3(-18.0, -14.0, -38.0), v3(38.0, 36.0, 18.0))]);

        // The machine in the mine: a wheel of buckets on a long arm.
        b.begin();
        b.ink(mat::HULL, 0xc49a28);
        walls(b, v3(-14.0, 0.0, -12.0), v3(14.0, 9.0, 16.0));
        b.rod(v3(0.0, 9.0, 0.0), v3(0.0, 46.0, 4.0), 3.0, 1.6, 8);
        b.rod(v3(0.0, 16.0, -6.0), v3(0.0, 24.0, -72.0), 2.6, 1.8, 7);
        b.rod(v3(0.0, 16.0, 6.0), v3(0.0, 26.0, 48.0), 2.6, 2.0, 7);
        b.rod(v3(0.0, 46.0, 4.0), v3(0.0, 25.0, -66.0), 0.4, 0.4, 5);
        b.rod(v3(0.0, 46.0, 4.0), v3(0.0, 28.0, 46.0), 0.4, 0.4, 5);
        walls(b, v3(-7.0, 20.0, 42.0), v3(7.0, 34.0, 56.0));
        b.at(M34 { x: v3(0.0, 0.0, 1.0), y: UP, z: v3(-1.0, 0.0, 0.0), t: v3(0.0, 22.0, -78.0) });
        b.lathe(&[(0.0, -1.6), (12.0, -1.6), (12.0, 1.6), (0.0, 1.6)], 18, true);
        b.at(IDENT);
        for k in 0..12 {
            let a = TAU * k as f32 / 12.0;
            let c = v3(0.0, 22.0 + 13.0 * sin(a), -78.0 + 13.0 * cos(a));
            walls(b, c - v3(2.2, 1.4, 1.4), c + v3(2.2, 1.4, 1.4));
        }
        self.close(b, s, DIGGER, &[(v3(-14.0, 0.0, -12.0), v3(14.0, 9.0, 16.0)), (v3(-3.0, 9.0, -4.0), v3(3.0, 46.0, 6.0)), (v3(-4.0, 8.0, -92.0), v3(4.0, 36.0, -64.0)), (v3(-7.0, 20.0, 42.0), v3(7.0, 34.0, 56.0))]);
    }
    fn plains(&mut self, b: &mut Bench, s: &mut Shapes) {
        let up = M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO };
        // Balloons in four pairs of colors.
        for k in 0..4 {
            b.begin();
            let (c, d) = [(0xc8342cu32, 0xf0ead8u32), (0x2c62b0, 0xf0c030), (0x2f8a4a, 0xe8e6da), (0x7a3a9a, 0xf08a30)][k];
            let o = [(1.6f32, 0.0f32), (5.0, 5.0), (8.6, 11.0), (9.8, 16.0), (8.8, 21.0), (5.4, 24.6), (0.3, 26.0)];
            for i in 0..6 {
                for j in 0..16 {
                    b.ink(mat::CLOTH, if (j + (i / 3) as i32) % 4 < 2 { c } else { d });
                    let q = |i: usize, j: i32| v3(cos(TAU * j as f32 / 16.0) * o[i].0, o[i].1, sin(TAU * j as f32 / 16.0) * o[i].0);
                    b.flat(q(i, j + 1), q(i, j), q(i + 1, j), q(i + 1, j + 1));
                }
            }
            b.ink(mat::PLASTIC, 0x7a5a34);
            walls(b, v3(-1.0, -5.6, -1.0), v3(1.0, -4.2, 1.0));
            for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                b.rod(v3(x, -4.2, z), v3(x * 1.4, 0.1, z * 1.4), 0.05, 0.05, 3);
            }
            self.close(b, s, BALLOON + k, &[(v3(-7.5, 4.0, -7.5), v3(7.5, 25.0, 7.5))]);
        }
        // Villages: gabled houses around a church.
        for k in 0..3 {
            b.begin();
            let mut r = Rng::new(900 + k as u32 * 37);
            let mut boxes = [(ZERO, ZERO); 1];
            for i in 0..46 {
                let (a, d) = (r.range(0.0, TAU), 30.0 + 205.0 * r.f().sqrt());
                let (x, z) = (cos(a) * d, sin(a) * d * [0.6f32, 1.0, 0.8][k]);
                let (w, l, h) = (r.range(4.0, 6.0), r.range(5.5, 9.5), r.range(4.0, 7.0));
                b.at(M34::yaw((r.f() * 4.0).floor() * 0.5 * PI + 0.2 * k as f32, v3(x, 0.0, z)));
                b.ink(mat::HOUSE, [0xd8d0bcu32, 0xc9b89a, 0xe2ddd0, 0xb8a88c][(r.next() & 3) as usize]);
                walls(b, v3(-w, -16.0, -l), v3(w, h, l));
                b.ink(mat::STONE, [0x8a4a34u32, 0x7a4030, 0x5a5450][(r.next() % 3) as usize]);
                let (e, t) = (0.8, h + w * 0.75);
                b.flat(v3(-w - e, h - 0.4, -l - e), v3(-w - e, h - 0.4, l + e), v3(0.0, t, l + e), v3(0.0, t, -l - e));
                b.flat(v3(w + e, h - 0.4, l + e), v3(w + e, h - 0.4, -l - e), v3(0.0, t, -l - e), v3(0.0, t, l + e));
                b.ink(mat::HOUSE, 0xd8d0bc);
                for f in [-1.0f32, 1.0] {
                    b.tri(corner(v3(-w, h, f * l), v3(0.0, 0.0, f), 0.0, 0.0), corner(v3(w, h, f * l), v3(0.0, 0.0, f), 0.0, 0.0), corner(v3(0.0, t, f * l), v3(0.0, 0.0, f), 0.0, 0.0));
                }
                if i % 3 == 0 {
                    b.ink(mat::CLOTH, 0x3f5a2c);
                    b.at(M34 { t: v3(x + 13.0, 0.0, z + 5.0), ..up });
                    b.lathe(&[(0.4, -8.0), (4.2, 3.0), (0.0, 13.0)], 6, true);
                }
            }
            b.at(IDENT);
            b.ink(mat::HOUSE, 0xe2ddd0);
            walls(b, v3(-6.0, -16.0, -12.0), v3(6.0, 10.0, 12.0));
            walls(b, v3(-3.5, -16.0, -19.0), v3(3.5, 23.0, -12.0));
            b.ink(mat::STONE, 0x5a5450);
            b.at(M34 { t: v3(0.0, 23.0, -15.5), ..up });
            b.lathe(&[(5.4, 0.0), (0.0, 16.0)], 4, true);
            b.at(IDENT);
            boxes[0] = (v3(-3.5, 0.0, -19.0), v3(3.5, 36.0, -12.0));
            self.close(b, s, VILLAGE + k, &boxes);
        }
        // An airliner, and an airship that carries screens.
        b.begin();
        b.ink(mat::PLASTIC, 0xe8eaec);
        b.lathe(&[(0.0, -31.0), (1.2, -30.0), (2.3, -27.5), (2.8, -24.0), (2.8, 14.0), (2.0, 24.0), (0.7, 32.0), (0.0, 32.5)], 18, false);
        b.ink(mat::PLASTIC, 0xc4c8cc);
        b.twin = true;
        b.plate(v3(0.0, -1.2, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0), &[(-9.0, 2.0), (3.5, 2.0), (4.0, 10.0), (13.0, 30.0), (10.5, 30.0)], 0.35, 0.2);
        b.plate(v3(0.0, 0.8, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0), &[(23.0, 1.0), (29.0, 1.0), (31.5, 10.5), (29.5, 10.5)], 0.2, 0.1);
        b.rod(v3(9.5, -3.2, -7.0), v3(9.5, -3.2, -1.5), 1.5, 1.3, 12);
        b.twin = false;
        b.ink(mat::PLASTIC, 0x2c62b0);
        b.plate(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), UP, &[(20.0, 1.5), (30.5, 1.5), (33.0, 11.5), (29.0, 11.5)], 0.25, 0.1);
        b.finish(s, LINER);
        b.begin();
        b.ink(mat::HULL, 0x3a4048);
        b.lathe(&[(0.0, -62.0), (6.0, -58.0), (12.5, -46.0), (16.5, -26.0), (17.5, -4.0), (16.0, 20.0), (11.5, 42.0), (5.0, 58.0), (0.0, 62.0)], 24, false);
        for k in 0..4 {
            b.at(M34::roll(0.5 * PI * k as f32));
            b.plate(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), UP, &[(38.0, 8.0), (58.0, 4.0), (62.0, 21.0), (52.0, 23.0)], 0.5, 0.2);
        }
        b.at(IDENT);
        walls(b, v3(-3.0, -21.5, -14.0), v3(3.0, -16.0, 10.0));
        for x in [-18.2f32, 18.2] {
            b.ink(mat::SIGN, if x < 0.0 { 0x6a3151 } else { 0x2a9143 });
            let (z0, z1) = if x < 0.0 { (30.0, -34.0) } else { (-34.0, 30.0) };
            b.flat(v3(x, -8.0, z1), v3(x, -8.0, z0), v3(x, 9.0, z0), v3(x, 9.0, z1));
        }
        b.finish(s, BLIMP);
        // Gates to fly through: the next one, and those after it.
        for (id, c) in [(RING, 0x18e0ff), (RING_FAR, 0xff8a20)] {
            b.begin();
            for j in 0..32 {
                let q = |j: i32, r: f32, z: f32| v3(cos(TAU * j as f32 / 32.0) * r, sin(TAU * j as f32 / 32.0) * r, z);
                b.ink(mat::LAMP, c);
                b.flat(q(j, 46.0, 1.6), q(j + 1, 46.0, 1.6), q(j + 1, 46.0, -1.6), q(j, 46.0, -1.6));
                if j % 4 < 3 {
                    b.ink(mat::HULL, 0x30343a);
                    for z in [1.7f32, -1.7] {
                        b.flat(q(j, 46.0, z), q(j + 1, 46.0, z), q(j + 1, 49.5, z), q(j, 49.5, z));
                    }
                }
            }
            b.finish(s, id);
        }
    }

    // ------------------------------------------------------------ where everything is
    fn place(&mut self, land: &Land) {
        let on = |x: f32, z: f32| v3(x * 1000.0, max(height(land, x * 1000.0, z * 1000.0), 0.0), z * 1000.0);
        let c = &land.chart;
        let at = |k: usize| (c.famous[k].0, c.famous[k].1);
        self.put(TUNNEL, land.tube, 30_000.0, 0);
        let sea = at(famous::WIND);
        // Wind over the sea to the east, and on the hills in the south.
        for i in 0..5 {
            for j in 0..5 {
                let p = v3(sea.0 * 1000.0 - 1200.0 + 640.0 * i as f32 + 160.0 * (j % 2) as f32, 0.0, sea.1 * 1000.0 - 1500.0 + 720.0 * j as f32);
                if height(land, p.x, p.z) > -3.0 {
                    continue;
                }
                self.put(TURBINE, M34::yaw(-WIND_YAW, p), 22_000.0, 0);
                self.put(BLADES, M34 { t: p + M34::yaw(-WIND_YAW, ZERO).dir(v3(0.0, 120.0, -7.4)), ..M34::yaw(-WIND_YAW, ZERO) }, 22_000.0, 1);
            }
        }
        for (x, z) in c.mills {
            let p = on(x, z);
            if p.y < 3.0 {
                continue;
            }
            self.put(TURBINE, M34::yaw(-WIND_YAW, p), 18_000.0, 0);
            self.put(BLADES, M34 { t: p + M34::yaw(-WIND_YAW, ZERO).dir(v3(0.0, 120.0, -7.4)), ..M34::yaw(-WIND_YAW, ZERO) }, 18_000.0, 1);
        }
        let q = at(famous::RIGS);
        for (x, z, a) in [(0.0f32, 0.0f32, 0.2f32), (-0.42, 0.12, 1.1), (0.4, 0.35, 2.4), (-2.6, -2.6, 0.7)] {
            let p = v3((q.0 + x) * 1000.0, 0.0, (q.1 + z) * 1000.0);
            if height(land, p.x, p.z) < -5.0 {
                self.put(RIG, M34::yaw(-a, p), 26_000.0, 0);
            }
        }
        self.put(CARRIER, carrier(), 30_000.0, 0);
        self.put(DAM, M34::yaw(-1.95, v3(6365.0, LAKE + 9.0, -12_085.0)), 24_000.0, 0);
        self.put(WATER, M34::at(v3(3190.0, LAKE, -12_700.0)), 40_000.0, 0);
        let frame = |k: usize| {
            let q = &c.places[k];
            M34::yaw(-q.turn, v3(q.x * 1000.0, q.high, q.z * 1000.0))
        };
        let m = frame(PLANT);
        for (x, z) in [(-170.0f32, -120.0f32), (-50.0, -120.0), (70.0, -120.0), (190.0, -120.0)] {
            self.put(COOLER, m.then(&M34::at(v3(x, 0.0, z))), 28_000.0, 0);
        }
        self.put(HALLS, m.then(&M34::at(v3(-40.0, 0.0, 80.0))), 24_000.0, 0);
        self.put(HALLS, m.then(&M34::at(v3(190.0, 0.0, 110.0))), 24_000.0, 0);
        let m = frame(SOLAR);
        for i in 0..5 {
            for j in 0..5 {
                if i == 2 && j == 2 {
                    self.put(BEACON, m, 28_000.0, 0);
                } else {
                    self.put(PANELS, m.then(&M34::at(v3(212.0 * (i as f32 - 2.0), 0.0, 212.0 * (j as f32 - 2.0)))), 12_000.0, 0);
                }
            }
        }
        let m = frame(ARRAY);
        for arm in 0..3 {
            let a = TAU * arm as f32 / 3.0 + 0.3;
            for k in 0..5 {
                let r = 90.0 + 130.0 * k as f32;
                let q = m.then(&M34::at(v3(sin(a) * r, 0.0, cos(a) * r)));
                self.put(EAR_FOOT, M34::at(q.t), 16_000.0, 0);
                self.put(EAR, M34::at(q.t + UP * 38.0), 22_000.0, 3);
            }
        }
        // On the peak: the highest place near by.
        let peak = at(famous::PEAK);
        let mut top = on(peak.0, peak.1);
        for i in -14..15 {
            for j in -14..15 {
                let q = on(peak.0 + 0.024 * i as f32, peak.1 + 0.024 * j as f32);
                if q.y > top.y {
                    top = q;
                }
            }
        }
        self.put(DOMES, M34::at(top + UP * 6.0), 26_000.0, 0);
        self.put(CASTLE, M34::yaw(0.4, on(at(famous::CASTLE).0, at(famous::CASTLE).1) + UP * 6.0), 22_000.0, 0);
        self.put(RUIN, M34::yaw(-0.5, on(-12.0, -14.8) + UP * 2.0), 18_000.0, 0);
        let q = at(famous::MINE);
        for (x, z, a) in [(-0.15f32, -0.15f32, 0.6f32), (0.3, 0.25, 2.9), (-0.35, 0.35, 4.4)] {
            self.put(DIGGER, M34::yaw(a, on(q.0 + x, q.1 + z)), 14_000.0, 0);
        }
        // The light stands at the first dry place from the cape inland.
        let q = c.cape;
        let mut p = on(q.0, q.1);
        for k in 0..60 {
            let e = on(q.0 + q.2 * k as f32, q.1 + q.3 * k as f32);
            if e.y > 3.5 {
                p = e;
                break;
            }
        }
        self.put(LIGHT, M34::at(p), 20_000.0, 0);
        let mut r = Rng::new(123 + c.seed);
        let ice = at(famous::ICE);
        for k in 0..30 {
            let (a, d) = (r.range(0.0, TAU), 3300.0 * r.f().sqrt());
            let p = v3(ice.0 * 1000.0 + cos(a) * d * 1.5, 0.0, ice.1 * 1000.0 + sin(a) * d);
            let turn = r.range(0.0, TAU);
            if abs(p.x) > 24_000.0 || abs(p.z) > 24_000.0 || height(land, p.x, p.z) < -20.0 {
                self.put(BERG + k % 3, M34::yaw(turn, p), 20_000.0, 0);
            }
        }
        let q = at(famous::BALLOONS);
        for k in 0..16 {
            let p = on(q.0 + r.range(-1.1, 1.1), q.1 + r.range(-0.9, 0.9)) + UP * (110.0 + 330.0 * r.f());
            self.put(BALLOON + k % 4, M34::yaw(r.range(0.0, TAU), p), 14_000.0, 2);
        }
        // Villages, each on the most level ground around where it should be.
        for (k, (x, z)) in c.villages.iter().enumerate() {
            if abs(*x) > 24.0 {
                continue;
            }
            let mut best = (1e9, ZERO);
            for i in -8..9 {
                for j in -8..9 {
                    let (u, v) = (x + 0.11 * i as f32, z + 0.11 * j as f32);
                    let c = on(u, v);
                    let mut rough = 0.0;
                    for (a, b) in [(0.2f32, 0.0f32), (-0.2, 0.0), (0.0, 0.2), (0.0, -0.2), (0.14, 0.14), (-0.14, 0.14), (0.14, -0.14), (-0.14, -0.14)] {
                        rough = max(rough, abs(on(u + a, v + b).y - c.y));
                    }
                    if c.y > 6.0 && rough < best.0 {
                        best = (rough, c);
                    }
                }
            }
            if best.0 < 13.0 {
                self.put(VILLAGE + k % 3, M34::yaw(1.3 * k as f32, best.1), 17_000.0, 0);
            }
        }
    }
    /// Notes for every square kilometre which things reach into it.
    fn sort(&mut self) {
        let mut n = 0;
        for j in 0..SIDE {
            for i in 0..SIDE {
                let first = n;
                let (x, z) = ((i as f32 - SIDE as f32 / 2.0) * CELL, (j as f32 - SIDE as f32 / 2.0) * CELL);
                for k in 0..self.n {
                    let s = &self.list[k];
                    let (p, r) = (s.m.t, s.size + 40.0);
                    if s.n > 0 && p.x + r > x && p.x - r < x + CELL && p.z + r > z && p.z - r < z + CELL && n < self.refs.len() {
                        self.refs[n] = k as u32;
                        n += 1;
                    }
                }
                self.cells[j * SIDE + i] = (first as u32, (n - first) as u32);
            }
        }
    }
}
/// An airliner on its way across the island, high above everything: where it is and where it goes.
pub fn liner(k: usize, time: f32) -> (V3, f32) {
    let (a, b, y) = [(v3(-34_000.0, 0.0, 9_000.0), v3(36_000.0, 0.0, 15_500.0), 8900.0f32), (v3(30_000.0, 0.0, -24_000.0), v3(-30_000.0, 0.0, 26_000.0), 9700.0), (v3(4_000.0, 0.0, 36_000.0), v3(12_000.0, 0.0, -34_000.0), 8300.0)][k];
    let d = b - a;
    let l = d.len();
    let t = (time * 236.0 + k as f32 * 27_000.0 + 30_000.0) / l;
    (a + d * (t - t.floor()) + UP * y, atan2(d.x, -d.z))
}
/// A freighter on its lane: where it is and where it goes.
pub fn freighter(k: usize, time: f32) -> (V3, f32) {
    let (a, b) = [((-24.0f32, 21.5f32), (-6.2, 12.6)), ((6.0, 27.0), (30.0, 12.0)), ((-30.0, 14.0), (2.0, 29.0)), ((27.0, 2.0), (24.0, -26.0)), ((-22.0, -16.0), (-10.0, -30.0))][k];
    let (a, b) = (v3(a.0 * 1000.0, 0.0, a.1 * 1000.0), v3(b.0 * 1000.0, 0.0, b.1 * 1000.0));
    let d = b - a;
    let l = d.len();
    let t = (time * 9.0 + (0.17 + 0.21 * k as f32) * l) / l;
    let t = t - 2.0 * (t * 0.5).floor();
    let (t, s) = if t < 1.0 { (t, 1.0) } else { (2.0 - t, -1.0) };
    (a + d * t, atan2(d.x * s, -d.z * s))
}
/// The airship over the city.
pub fn blimp(time: f32) -> (V3, f32) {
    let a = time * 0.0052 + 2.2;
    (v3(1600.0 + 4300.0 * sin(a), 640.0, 12_000.0 - 3900.0 * cos(a)), a + 0.5 * PI)
}
/// Where the carrier lies. Its bow points along `-z` of this frame, into the wind.
pub fn carrier() -> M34 {
    M34::yaw(-0.35, v3(8500.0, 0.0, 23_500.0))
}
/// The deck under a place, if there is one: how high it is, and where on it this is.
pub fn deck(p: V3) -> Option<V3> {
    let m = carrier();
    let q = m.back(p - m.t);
    if abs(q.x) < DECK.2 && abs(q.z) < DECK.1 && q.y > DECK.0 - 3.0 && q.y < DECK.0 + 60.0 { Some(q) } else { None }
}

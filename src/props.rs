//! What stands on the ground and swims on the sea, and what hangs under the wings.

use crate::land::{Land, height};
use crate::math::*;
use crate::mesh::*;
use crate::places::*;

pub const LAUNCHER: u32 = 0;
pub const RADAR: u32 = 1;
pub const HANGAR: u32 = 2;
pub const DEPOT: u32 = 3;
pub const SHIP: u32 = 4;
pub const TOWER: u32 = 5;

pub const MISSILE: usize = 40;
pub const TRUCK: usize = 41;
pub const TUBES: usize = 42;
pub const RADOME: usize = 43;
pub const DISH: usize = 44;
pub const SHED: usize = 45;
pub const TANKS: usize = 46;
pub const FRIGATE: usize = 47;
pub const TOWER_M: usize = 48;
pub const CITY_M: usize = 49;
pub const PORT_M: usize = 50;
pub const LONG_MISSILE: usize = 51;

/// Walls and a roof, without a floor.
fn house(b: &mut Bench, x: f32, z: f32, w: f32, d: f32, y0: f32, y1: f32) {
    let q = |x1: f32, y: f32, z1: f32| v3(x + x1 * w, y, z + z1 * d);
    b.flat(q(-1.0, y0, 1.0), q(1.0, y0, 1.0), q(1.0, y1, 1.0), q(-1.0, y1, 1.0));
    b.flat(q(1.0, y0, -1.0), q(-1.0, y0, -1.0), q(-1.0, y1, -1.0), q(1.0, y1, -1.0));
    b.flat(q(1.0, y0, 1.0), q(1.0, y0, -1.0), q(1.0, y1, -1.0), q(1.0, y1, 1.0));
    b.flat(q(-1.0, y0, -1.0), q(-1.0, y0, 1.0), q(-1.0, y1, 1.0), q(-1.0, y1, -1.0));
    b.flat(q(-1.0, y1, 1.0), q(1.0, y1, 1.0), q(1.0, y1, -1.0), q(-1.0, y1, -1.0));
}
fn missile(b: &mut Bench, r: f32, long: f32, body: u32) {
    let l = long * 0.5;
    b.ink(mat::METAL, 0x30343a);
    b.ball(v3(0.0, 0.0, -l + 0.02), v3(r * 0.92, r * 0.92, r * 1.6), 10);
    b.ink(mat::PLASTIC, body);
    b.lathe(&[(r * 0.93, -l), (r, -l + 0.12), (r, l - 0.06), (r * 0.9, l)], 20, false);
    b.ink(mat::PLASTIC, 0xb58a18);
    b.lathe(&[(r * 1.01, -l + 0.52), (r * 1.01, -l + 0.57)], 20, true);
    b.ink(mat::PLASTIC, 0x6b3a20);
    b.lathe(&[(r * 1.01, l - 1.0), (r * 1.01, l - 0.95)], 20, true);
    b.ink(mat::PIPE, 0x2a2420);
    b.lathe(&[(r * 0.9, l), (r * 0.62, l - 0.02), (r * 0.4, l - 0.12), (0.0, l - 0.13)], 18, true);
    b.ink(mat::METAL, 0x8c9094);
    for k in 0..4 {
        let m = M34::about(v3(0.0, 0.0, 1.0), 0.25 * PI + 0.5 * PI * k as f32);
        b.at(m);
        b.plate(v3(0.0, r, -l + 0.45), v3(0.0, 0.0, 1.0), UP, &[(-0.10, 0.0), (0.05, 0.15), (0.10, 0.15), (0.12, 0.0)], 0.005, 0.002);
        b.plate(v3(0.0, r, l - 0.34), v3(0.0, 0.0, 1.0), UP, &[(-0.26, 0.0), (0.06, 0.24), (0.26, 0.24), (0.26, 0.0)], 0.006, 0.002);
        b.at(IDENT);
    }
}
fn ship(b: &mut Bench) {
    // 150 metres of hull with a flare at the bow.
    let half = |z: f32, y: f32| {
        let t = (z + 75.0) / 150.0;
        let bow = smooth(0.0, 0.42, t);
        let w = 9.2 * bow.sqrt() * (1.0 - 0.18 * smooth(0.75, 1.0, t));
        w * (0.72 + 0.28 * smooth(-3.0, 7.0, y) * (1.0 + 0.4 * (1.0 - bow)))
    };
    let deck = |z: f32| 6.6 + 3.4 * smooth(-25.0, -75.0, z) - 1.4 * smooth(38.0, 44.0, z);
    b.ink(mat::HULL, 0x7f878c);
    b.twin = true;
    b.sheet(60, 6, true, |i, j| {
        let z = -75.0 + 150.0 * i as f32 / 60.0;
        let y = mix(-2.5, deck(z), j as f32 / 6.0);
        v3(max(half(z, y), 0.05), y, z + 4.0 * (1.0 - smooth(0.0, 0.2, (z + 75.0) / 150.0)) * (1.0 - j as f32 / 6.0))
    }, |_| (0.0, 0.0));
    b.ink(mat::HULL, 0x4b5054);
    b.sheet(60, 1, false, |i, j| {
        let z = -75.0 + 150.0 * i as f32 / 60.0;
        v3(half(z, deck(z)) * j as f32, deck(z), z)
    }, |_| (0.0, 0.0));
    b.twin = false;
    b.flat(v3(-half(75.0, 0.0), -2.5, 75.0), v3(half(75.0, 0.0), -2.5, 75.0), v3(half(75.0, 5.0), deck(75.0), 75.0), v3(-half(75.0, 5.0), deck(75.0), 75.0));
    b.ink(mat::HULL, 0x8b9398);
    // Walls that lean inwards.
    let mut slab = |b: &mut Bench, z0: f32, z1: f32, w: f32, y0: f32, y1: f32| {
        let k = (y1 - y0) * 0.16;
        let q = |x: f32, y: f32, z: f32| v3(x, y, z);
        let (a, c) = (w, w - k);
        b.flat(q(-a, y0, z1), q(a, y0, z1), q(c, y1, z1 - k), q(-c, y1, z1 - k));
        b.flat(q(a, y0, z0), q(-a, y0, z0), q(-c, y1, z0 + k), q(c, y1, z0 + k));
        b.flat(q(a, y0, z1), q(a, y0, z0), q(c, y1, z0 + k), q(c, y1, z1 - k));
        b.flat(q(-a, y0, z0), q(-a, y0, z1), q(-c, y1, z1 - k), q(-c, y1, z0 + k));
        b.flat(q(-c, y1, z1 - k), q(c, y1, z1 - k), q(c, y1, z0 + k), q(-c, y1, z0 + k));
    };
    slab(b, -32.0, 2.0, 8.6, 6.6, 13.0);
    slab(b, -27.0, -8.0, 7.4, 13.0, 19.5);
    slab(b, 8.0, 38.0, 7.6, 6.6, 12.5);
    slab(b, 6.0, 16.0, 3.6, 12.5, 18.0);
    slab(b, -13.0, -8.0, 2.4, 19.5, 33.0);
    b.ink(mat::METAL, 0x14181c);
    slab(b, -26.6, -24.5, 6.6, 16.3, 18.0);
    b.ink(mat::HULL, 0x6e767b);
    b.at(M34::at(v3(0.0, 8.5, -47.0)));
    b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(0.0, 8.0, -47.0) });
    b.lathe(&[(3.0, 0.0), (2.8, 1.6), (1.6, 3.0), (0.0, 3.2)], 14, false);
    b.at(IDENT);
    b.rod(v3(0.0, 9.8, -48.5), v3(0.0, 11.0, -57.0), 0.22, 0.16, 10);
    b.rod(v3(0.0, 33.0, -10.0), v3(0.0, 42.0, -10.0), 0.35, 0.12, 8);
    for y in [26.0f32, 30.0, 35.0] {
        b.rod(v3(-4.0, y, -10.0), v3(4.0, y, -10.0), 0.14, 0.14, 6);
    }
    b.ink(mat::PLASTIC, 0xd8dcdc);
    b.ball(v3(0.0, 22.0, 11.0), v3(2.6, 2.6, 2.6), 12);
    b.ink(mat::HULL, 0x565c60);
    for x in 0..8 {
        for z in 0..4 {
            b.block(v3(-4.2 + 1.2 * x as f32, 7.35, -39.0 + 1.5 * z as f32), v3(0.5, 0.3, 0.65), 0.08);
        }
    }
}
fn city(b: &mut Bench, land: &Land) {
    let c = &PLACES[CITY];
    let (ox, oz) = (c.x * 1000.0, c.z * 1000.0);
    let mut r = Rng::new(9);
    const WALLS: [u32; 8] = [0xb9b2a6, 0xa49a8c, 0xc9c4ba, 0x8f8a86, 0xb0a08c, 0x9da4a8, 0xd4cfc4, 0x857a70];
    for j in -24..24 {
        for i in -18..18 {
            let (x, z) = ((i as f32 + 0.5) * 110.0, (j as f32 + 0.5) * 80.0);
            let d = (x * x + z * z).sqrt() + (noise2(i as f32 * 0.35 + 9.0, j as f32 * 0.35) - 0.5) * 700.0;
            let y = height(land, ox + x, oz + z);
            if d > 1900.0 || y < 4.0 || y > 60.0 || r.f() < 0.07 {
                continue;
            }
            let tall = exp_neg(max(d - 140.0, 0.0) / 330.0);
            let base = y - c.high - 5.0;
            let (nx, nz) = if tall > 0.45 { (2, 1) } else if d < 1100.0 { (3, 2) } else { (5, 3) };
            for a in 0..nx {
                for e in 0..nz {
                    if r.f() < 0.12 {
                        continue;
                    }
                    let (w, l) = (94.0 / nx as f32, 64.0 / nz as f32);
                    let px = x - 47.0 + w * (a as f32 + 0.5) + r.range(-1.5, 1.5);
                    let pz = z - 32.0 + l * (e as f32 + 0.5) + r.range(-1.5, 1.5);
                    let hw = w * r.range(0.30, 0.44);
                    let hl = l * r.range(0.30, 0.44);
                    let h = 6.0 + 9.0 * r.f() + tall * 118.0 * r.f() * r.f() + if d < 1100.0 { 14.0 * r.f() } else { 0.0 };
                    let ink = WALLS[(r.next() & 7) as usize];
                    b.ink(mat::HOUSE, ink);
                    let top = base + 5.0 + h;
                    house(b, px, pz, hw, hl, base, top);
                    if h > 45.0 {
                        house(b, px, pz, hw * 0.7, hl * 0.7, top, top + h * 0.22);
                    }
                    if h > 16.0 {
                        b.ink(mat::STONE, 0x8a8c8c);
                        house(b, px + hw * r.range(-0.4, 0.4), pz + hl * r.range(-0.4, 0.4), 2.2, 1.7, top, top + 2.6);
                    }
                }
            }
        }
    }
}
fn port(b: &mut Bench) {
    let mut r = Rng::new(31);
    const BOX: [u32; 6] = [0xa03a24, 0x2c5a86, 0x3d7a4a, 0xc08a2a, 0x8d9296, 0x7a2f3a];
    // Along the quay is y in the place's frame, which here is minus z.
    for i in 0..14 {
        for j in 0..5 {
            let n = (r.f() * 5.0) as i32;
            for k in 0..n {
                b.ink(mat::HULL, BOX[(r.next() % 6) as usize]);
                b.block(v3(-60.0 + 16.0 * j as f32, 1.5 + 2.7 * k as f32, -430.0 + 60.0 * i as f32 + r.range(-8.0, 8.0)), v3(1.3, 1.3, 6.1), 0.05);
                b.block(v3(-56.6 + 16.0 * j as f32, 1.5 + 2.7 * k as f32, -430.0 + 60.0 * i as f32 + r.range(-8.0, 8.0)), v3(1.3, 1.3, 6.1), 0.05);
            }
        }
    }
    for i in 0..5 {
        b.ink(mat::HOUSE, 0xa9a49a);
        house(b, 150.0, -420.0 + 200.0 * i as f32, 34.0, 78.0, -4.0, 13.0);
    }
    for i in 0..4 {
        let z = -360.0 + 230.0 * i as f32;
        b.ink(mat::HULL, 0x2f6aa0);
        for (x, w) in [(-175.0f32, 0.0f32), (-150.0, 0.0)] {
            for s in [-9.0f32, 9.0] {
                b.rod(v3(x, 0.0, z + s), v3(x + 2.0 + w, 34.0, z + s * 0.8), 0.7, 0.6, 8);
            }
        }
        for s in [-7.2f32, 7.2] {
            b.rod(v3(-215.0, 35.0, z + s), v3(-128.0, 35.0, z + s), 0.8, 0.8, 8);
            b.rod(v3(-160.0, 52.0, z), v3(-212.0, 35.5, z + s), 0.25, 0.25, 6);
        }
        b.rod(v3(-160.0, 34.0, z), v3(-160.0, 52.0, z), 0.7, 0.4, 8);
        b.block(v3(-150.0, 37.5, z), v3(5.0, 2.2, 4.0), 0.3);
    }
}

pub fn build(b: &mut Bench, s: &mut Shapes, land: &Land) {
    b.begin();
    missile(b, 0.076, 3.05, 0xd7dadb);
    b.finish(s, MISSILE);
    b.begin();
    missile(b, 0.092, 3.70, 0xb8bcbe);
    b.finish(s, LONG_MISSILE);

    b.begin();
    b.ink(mat::HULL, 0x5d6146);
    b.block(v3(0.0, 1.5, 0.0), v3(1.45, 0.45, 5.2), 0.15);
    b.block(v3(0.0, 2.5, -4.1), v3(1.4, 0.85, 1.1), 0.25);
    b.ink(mat::RUBBER, 0x151515);
    for z in [-3.9f32, -1.2, 1.6, 3.6] {
        for x in [-1.25f32, 1.25] {
            let mut m = M34::about(UP, 0.5 * PI);
            m.t = v3(x, 0.65, z);
            b.at(m);
            b.lathe(&[(0.0, -0.22), (0.58, -0.22), (0.65, -0.12), (0.65, 0.12), (0.58, 0.22), (0.0, 0.22)], 16, false);
        }
    }
    b.finish(s, TRUCK);
    b.begin();
    b.ink(mat::HULL, 0x6a6e52);
    b.block(v3(0.0, 0.4, 0.8), v3(1.1, 0.4, 1.2), 0.1);
    for x in [-0.75f32, 0.75] {
        for y in [0.0f32, 1.35] {
            let q = v3(x, 1.5 + y, 1.6);
            b.rod(q, q + v3(0.0, 3.0, -4.6), 0.58, 0.58, 14);
        }
    }
    b.finish(s, TUBES);

    b.begin();
    b.ink(mat::HOUSE, 0xa7a59c);
    house(b, 0.0, 0.0, 13.0, 9.0, -6.0, 8.0);
    b.ink(mat::STONE, 0xb4b2a8);
    house(b, 0.0, 0.0, 5.0, 5.0, 8.0, 12.0);
    b.ink(mat::PLASTIC, 0xe2e4e4);
    b.ball(v3(27.0, 11.0, 6.0), v3(9.0, 9.0, 9.0), 18);
    b.ink(mat::STONE, 0x9c9a92);
    b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(27.0, -6.0, 6.0) });
    b.lathe(&[(6.5, 0.0), (6.0, 11.0), (0.0, 11.0)], 20, true);
    b.at(IDENT);
    b.finish(s, RADOME);
    b.begin();
    b.ink(mat::METAL, 0x9b9fa2);
    b.rod(ZERO, v3(0.0, 4.0, 0.0), 0.8, 0.6, 12);
    b.sheet(20, 8, false, |i, j| {
        let (x, y) = ((i as f32 / 10.0 - 1.0) * 9.5, (j as f32 / 4.0 - 1.0) * 3.4);
        v3(x, y + 6.8, -0.030 * x * x - 0.05 * y * y)
    }, |_| (0.0, 0.0));
    for x in [-6.0f32, 0.0, 6.0] {
        b.rod(v3(0.0, 5.0, 1.0), v3(x, 6.8, -0.030 * x * x + 0.1), 0.15, 0.10, 8);
    }
    b.rod(v3(0.0, 5.0, 0.0), v3(0.0, 6.0, -8.0), 0.12, 0.10, 8);
    b.finish(s, DISH);

    b.begin();
    b.ink(mat::HULL, 0x7d8478);
    b.sheet(16, 1, false, |i, j| {
        let a = PI * i as f32 / 16.0;
        v3(cos(a) * 21.0, sin(a) * 13.0 - 1.0, -24.0 + 48.0 * j as f32)
    }, |_| (0.0, 0.0));
    b.ink(mat::STONE, 0x5c605a);
    for z in [-23.5f32, 23.5] {
        for i in 0..16 {
            let q = |i: i32| {
                let a = PI * i as f32 / 16.0;
                v3(cos(a) * 21.0, sin(a) * 13.0 - 1.0, z)
            };
            b.flat(v3(0.0, -1.0, z), q(i), q(i + 1), v3(0.0, -1.0, z));
            b.tri(corner(v3(0.0, -1.0, z), v3(0.0, 0.0, 1.0), 0.0, 0.0), corner(q(i), v3(0.0, 0.0, 1.0), 0.0, 0.0), corner(q(i + 1), v3(0.0, 0.0, 1.0), 0.0, 0.0));
        }
    }
    b.finish(s, SHED);

    b.begin();
    for (x, z) in [(-14.0f32, -13.0f32), (14.0, -13.0), (-14.0, 13.0), (14.0, 13.0)] {
        b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(x, -2.0, z) });
        b.ink(mat::HULL, 0xc4c6c0);
        b.lathe(&[(9.5, 0.0), (9.5, 12.0), (8.8, 12.6), (0.0, 14.0)], 28, false);
        b.ink(mat::HULL, 0x9c4a30);
        b.lathe(&[(9.56, 10.4), (9.56, 11.4)], 28, true);
    }
    b.at(IDENT);
    b.ink(mat::METAL, 0x8d8f90);
    b.rod(v3(-14.0, 1.0, 0.0), v3(14.0, 1.0, 0.0), 0.4, 0.4, 8);
    b.finish(s, TANKS);

    b.begin();
    ship(b);
    b.finish(s, FRIGATE);

    b.begin();
    b.ink(mat::STONE, 0xc3c1b8);
    house(b, 0.0, 0.0, 4.5, 4.5, -3.0, 24.0);
    b.ink(mat::HOUSE, 0xb9b7ae);
    house(b, 16.0, 0.0, 13.0, 8.0, -3.0, 9.0);
    b.ink(mat::METAL, 0x18242c);
    b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(0.0, 24.0, 0.0) });
    b.lathe(&[(5.2, 0.0), (6.6, 4.0)], 8, true);
    b.ink(mat::STONE, 0xd0cec6);
    b.lathe(&[(6.9, 4.0), (6.9, 4.8), (0.0, 5.4)], 8, true);
    b.lathe(&[(0.0, -0.4), (5.4, -0.4), (5.4, 0.1)], 8, true);
    b.at(IDENT);
    b.rod(v3(0.0, 29.0, 0.0), v3(0.0, 38.0, 0.0), 0.2, 0.08, 6);
    b.finish(s, TOWER_M);

    b.begin();
    city(b, land);
    b.finish(s, CITY_M);
    b.begin();
    port(b);
    b.finish(s, PORT_M);
}

//! What stands on the ground and swims on the sea, and what hangs under the wings.

use crate::math::*;
use crate::jet::{Wing, slab};
use crate::mesh::*;

pub const LAUNCHER: u32 = 0;
pub const RADAR: u32 = 1;
pub const HANGAR: u32 = 2;
pub const DEPOT: u32 = 3;
pub const SHIP: u32 = 4;
pub const TOWER: u32 = 5;
pub const HELI: u32 = 6;
pub const CRUISE: u32 = 7;
/// What feeds the enemy's tunnel.
pub const CORE: u32 = 8;
/// A heavy bomber, a fortress that flies, and one of the turrets on it.
pub const BOMBER: u32 = 9;
pub const FORT: u32 = 10;
pub const TURRET: u32 = 11;
/// A battleship and one of its great guns, and a car of the armoured train.
pub const BATTLE: u32 = 12;
pub const GUN: u32 = 13;
pub const TRAIN: u32 = 14;

pub const MISSILE: usize = 40;
pub const TRUCK: usize = 41;
pub const TUBES: usize = 42;
pub const RADOME: usize = 43;
pub const DISH: usize = 44;
pub const SHED: usize = 45;
pub const TANKS: usize = 46;
pub const FRIGATE: usize = 47;
pub const TOWER_M: usize = 48;
pub const PORT_M: usize = 50;
pub const LONG_MISSILE: usize = 51;
pub const BOMBER_M: usize = 52;
pub const FORT_M: usize = 53;
pub const TURRET_M: usize = 54;
pub const BATTLE_M: usize = 55;
pub const GUN_M: usize = 56;
/// The cars of the train: engine, guns, missiles and freight. Then its way: a bank, a deck, a longer bank for far away, and
/// a pier one metre high.
pub const CARS: usize = 68;
pub const BANK_M: usize = 72;
pub const DECK_M: usize = 73;
pub const FAR_M: usize = 74;
pub const PIER_M: usize = 75;
pub const HELI_M: usize = 90;
pub const ROTOR: usize = 91;
pub const TAIL_ROTOR: usize = 92;
pub const CRUISE_M: usize = 93;
/// Cars of four colors, and a bus.
pub const CAR: usize = 94;
pub const BUS: usize = 98;
/// What grows and lies about near the eye: each once with branches and once as a mere shape for farther away.
pub const OAK: usize = 144;
pub const FIR: usize = 146;
pub const FIR_SNOW: usize = 148;
pub const ROCK: usize = 170;
pub const BUSH: usize = 171;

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
    b.ink(mat::STEEL, 0x7f878c);
    b.twin = true;
    b.sheet(60, 6, true, |i, j| {
        let z = -75.0 + 150.0 * i as f32 / 60.0;
        let y = mix(-2.5, deck(z), j as f32 / 6.0);
        v3(max(half(z, y), 0.05), y, z + 4.0 * (1.0 - smooth(0.0, 0.2, (z + 75.0) / 150.0)) * (1.0 - j as f32 / 6.0))
    }, |_| (0.0, 0.0));
    b.ink(mat::STEEL, 0x4b5054);
    b.sheet(60, 1, false, |i, j| {
        let z = -75.0 + 150.0 * i as f32 / 60.0;
        v3(half(z, deck(z)) * j as f32, deck(z), z)
    }, |_| (0.0, 0.0));
    b.twin = false;
    b.flat(v3(-half(75.0, 0.0), -2.5, 75.0), v3(half(75.0, 0.0), -2.5, 75.0), v3(half(75.0, 5.0), deck(75.0), 75.0), v3(-half(75.0, 5.0), deck(75.0), 75.0));
    b.ink(mat::STEEL, 0x8b9398);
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
    b.ink(mat::STEEL, 0x6e767b);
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
    b.ink(mat::STEEL, 0x565c60);
    for x in 0..8 {
        for z in 0..4 {
            b.block(v3(-4.2 + 1.2 * x as f32, 7.35, -39.0 + 1.5 * z as f32), v3(0.5, 0.3, 0.65), 0.08);
        }
    }
    clutter(b, 41, 46, 0.55, |x, z| {
        let z = mix(-66.0, 70.0, z);
        v3((x * 2.0 - 1.0) * (half(z, 6.0) - 1.4), deck(z), z)
    });
    clutter(b, 42, 16, 0.45, |x, z| v3((x * 2.0 - 1.0) * 5.4, 19.5, mix(-24.0, -12.0, z)));
    clutter(b, 43, 18, 0.5, |x, z| v3((x * 2.0 - 1.0) * 5.6, 12.5, mix(18.0, 35.0, z)));
    b.twin = true;
    quick_gun(b, v3(5.6, 12.6, 30.0), 0.55);
    quick_gun(b, v3(6.4, 13.0, -4.0), 0.55);
    b.ink(mat::PLASTIC, 0xc8571e);
    b.ball(v3(7.9, 11.0, 4.6), v3(0.8, 0.7, 2.4), 6);
    b.ink(mat::PLASTIC, 0x9aa3a8);
    for i in 0..36 {
        let (z0, z1) = (-72.0 + 4.0 * i as f32, -68.0 + 4.0 * i as f32);
        let at = |z: f32, h: f32| v3(half(z, deck(z)) - 0.15, deck(z) + h, z);
        b.flat(at(z0, 1.0), at(z1, 1.0), at(z1, 1.07), at(z0, 1.07));
        b.flat(at(z0, 0.0), at(z0 + 0.08, 0.0), at(z0 + 0.08, 1.05), at(z0, 1.05));
    }
    b.twin = false;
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

/// An attack helicopter: two seats behind each other, stub wings with pods, and a gun under the chin.
fn heli(b: &mut Bench) {
    b.ink(mat::HULL, 0x4b5142);
    b.tube(&[(v3(0.0, -0.35, -6.4), 0.18), (v3(0.0, -0.25, -5.6), 0.75), (v3(0.0, 0.0, -4.0), 1.12), (v3(0.0, 0.15, -1.5), 1.30), (v3(0.0, 0.25, 1.0), 1.20), (v3(0.0, 0.45, 3.2), 0.72), (v3(0.0, 0.75, 7.5), 0.38), (v3(0.0, 0.95, 9.6), 0.26)], 12);
    b.ink(mat::METAL, 0x1c2630);
    b.ball(v3(0.0, 0.72, -4.1), v3(0.66, 0.72, 1.35), 7);
    b.ball(v3(0.0, 1.15, -2.0), v3(0.72, 0.78, 1.45), 7);
    b.ink(mat::HULL, 0x434939);
    b.block(v3(0.0, 1.55, 0.6), v3(0.80, 0.52, 1.9), 0.2);
    for x in [-1.15f32, 1.15] {
        b.rod(v3(x, 1.25, -0.8), v3(x, 1.25, 2.2), 0.42, 0.34, 10);
        b.block(v3(x * 1.75, 0.05, 0.1), v3(1.05, 0.07, 0.45), 0.03);
        b.rod(v3(x * 2.2, -0.35, -1.0), v3(x * 2.2, -0.35, 1.1), 0.27, 0.27, 9);
        b.rod(v3(x * 1.5, -0.32, -0.9), v3(x * 1.5, -0.32, 0.9), 0.20, 0.20, 8);
    }
    b.plate(v3(0.0, 1.0, 9.0), v3(0.0, 0.0, 1.0), UP, &[(-0.9, 0.0), (0.9, 1.9), (1.5, 1.9), (0.8, 0.0)], 0.07, 0.02);
    b.block(v3(0.0, 0.9, 8.4), v3(1.6, 0.05, 0.38), 0.02);
    b.ink(mat::METAL, 0x24282a);
    b.rod(v3(0.0, -1.1, -4.6), v3(0.0, -1.2, -6.7), 0.07, 0.05, 6);
    b.ball(v3(0.0, -1.0, -4.5), v3(0.34, 0.34, 0.34), 6);
    b.rod(v3(0.0, 2.0, 0.0), v3(0.0, 2.75, 0.0), 0.16, 0.14, 8);
    for x in [-0.95f32, 0.95] {
        b.rod(v3(x * 0.7, -0.8, -2.8), v3(x * 1.3, -1.75, -2.6), 0.08, 0.08, 6);
        b.ball(v3(x * 1.3, -1.8, -2.6), v3(0.12, 0.36, 0.36), 6);
    }
}
fn blades(b: &mut Bench, n: i32, long: f32, wide: f32) {
    b.ink(mat::METAL, 0x202324);
    b.rod(v3(0.0, -0.12, 0.0), v3(0.0, 0.18, 0.0), 0.30, 0.22, 8);
    for k in 0..n {
        b.at(M34::yaw(TAU * k as f32 / n as f32, ZERO).then(&M34::roll(0.05)));
        b.block(v3(long * 0.52, 0.0, 0.0), v3(long * 0.48, 0.025, wide), 0.01);
    }
    b.at(IDENT);
}
fn cruise(b: &mut Bench) {
    b.ink(mat::PLASTIC, 0xc4c8c4);
    b.lathe(&[(0.0, -3.4), (0.16, -3.25), (0.29, -2.8), (0.32, -2.2), (0.32, 2.5), (0.22, 3.1), (0.0, 3.12)], 16, false);
    b.ink(mat::METAL, 0x8c9094);
    b.block(v3(0.0, 0.0, 0.2), v3(1.55, 0.03, 0.26), 0.01);
    b.block(v3(0.0, -0.42, 1.2), v3(0.17, 0.15, 0.6), 0.04);
    for k in 0..4 {
        b.at(M34::about(v3(0.0, 0.0, 1.0), 0.25 * PI + 0.5 * PI * k as f32));
        b.block(v3(0.0, 0.55, 2.75), v3(0.02, 0.32, 0.20), 0.008);
    }
    b.at(IDENT);
}
/// A car from boxes: seen from above and at great speed that is enough.
fn car(b: &mut Bench, color: u32, bus: bool) {
    b.ink(mat::PLASTIC, color);
    if bus {
        house(b, 0.0, 0.0, 1.25, 5.6, 0.45, 3.1);
        b.ink(mat::METAL, 0x1a2126);
        house(b, 0.0, 0.0, 1.27, 5.3, 1.45, 2.45);
    } else {
        house(b, 0.0, 0.0, 0.92, 2.25, 0.35, 0.95);
        b.ink(mat::METAL, 0x1a2126);
        house(b, 0.0, 0.25, 0.80, 1.15, 0.95, 1.38);
        b.ink(mat::PLASTIC, color);
        house(b, 0.0, 0.25, 0.70, 0.95, 1.38, 1.45);
    }
    let (z, y) = if bus { (5.63, 0.8) } else { (2.28, 0.68) };
    let w = if bus { 0.95 } else { 0.66 };
    for x in [-w, w] {
        b.ink(mat::LAMP, 0xfff2d8);
        b.flat(v3(x + 0.18, y - 0.1, -z), v3(x - 0.18, y - 0.1, -z), v3(x - 0.18, y + 0.1, -z), v3(x + 0.18, y + 0.1, -z));
        b.ink(mat::LAMP, 0xff2a12);
        b.flat(v3(x - 0.18, y - 0.1, z), v3(x + 0.18, y - 0.1, z), v3(x + 0.18, y + 0.1, z), v3(x - 0.18, y + 0.1, z));
    }
}

/// Trees with their feet at the origin. A leaf crown is a few balls, that of a fir a row of cones.
fn trees(b: &mut Bench, s: &mut Shapes) {
    b.begin();
    b.ink(mat::CLOTH, 0x4a3a28);
    b.rod(v3(0.0, -0.8, 0.0), v3(0.3, 4.6, 0.1), 0.42, 0.24, 6);
    let mut r = Rng::new(9);
    for k in 0..11 {
        let (a, t) = (2.4 * k as f32, k as f32 / 10.0);
        let out = 2.7 * (1.0 - (2.0 * t - 0.75) * (2.0 * t - 0.75) * 0.45) * r.range(0.62, 1.0);
        let c = mix_color(hex(0x33471f), hex(0x5a7434), r.f() * 0.6 + t * 0.4);
        b.ink(mat::LEAF, 0);
        b.color = c;
        let size = r.range(1.45, 2.35);
        b.ball(v3(cos(a) * out, 3.9 + 5.4 * t, sin(a) * out), v3(size, size * 0.80, size), 4);
    }
    b.finish(s, OAK);
    b.begin();
    b.ink(mat::CLOTH, 0x4a3a28);
    b.rod(v3(0.0, -0.8, 0.0), v3(0.0, 4.0, 0.0), 0.40, 0.26, 4);
    for (k, (x, y, z, q)) in [(0.0f32, 7.6f32, 0.2f32, 2.6f32), (2.0, 5.6, 0.6, 2.3), (-1.5, 5.3, 1.6, 2.4), (-0.5, 5.0, -2.0, 2.4), (1.2, 4.6, -1.0, 2.0)].iter().enumerate() {
        b.ink(mat::LEAF, [0x5c7434u32, 0x4c6630, 0x425c2a, 0x4a6430, 0x3c5426][k]);
        b.ball(v3(*x, *y, *z), v3(*q, *q * 0.86, *q), 3);
    }
    b.finish(s, OAK + 1);
    for (id, green, tip) in [(FIR, 0x2c4224u32, 0x35502cu32), (FIR_SNOW, 0x5c6a60, 0xe4eaee)] {
        let up = M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO };
        b.begin();
        b.at(up);
        b.ink(mat::CLOTH, 0x3a2e22);
        b.lathe(&[(0.34, -0.8), (0.24, 3.0)], 6, false);
        for k in 0..8 {
            // Row over row of branches that hang a little, each turned against the one below.
            let t = k as f32 / 7.0;
            let (y, r, h) = (1.5 + 9.4 * t, 3.1 * (1.0 - 0.80 * t), 3.0 - 1.0 * t);
            b.at(up.then(&M34::about(v3(0.0, 0.0, 1.0), 0.7 * k as f32)).then(&M34::at(v3(0.0, 0.0, y))));
            b.ink(mat::LEAF, green);
            b.lathe(&[(r * 0.35, 0.5), (r, -0.35), (r * 0.55, h * 0.40)], 7, false);
            b.ink(mat::LEAF, tip);
            b.lathe(&[(r * 0.55, h * 0.40), (0.0, h)], 7, false);
        }
        b.finish(s, id);
        b.begin();
        b.at(up);
        b.ink(mat::LEAF, if id == FIR { green } else { 0xb4bec2 });
        for (y, r, h) in [(1.3f32, 2.9f32, 5.2f32), (4.6, 2.2, 5.0), (8.0, 1.4, 4.8)] {
            b.lathe(&[(0.0, y + 0.2), (r, y), (0.0, y + h)], 6, false);
        }
        b.finish(s, id + 1);
    }
    b.begin();
    b.ink(mat::STONE, 0x847a6c);
    b.ball(v3(0.0, 0.3, 0.0), v3(1.9, 1.3, 1.5), 4);
    b.ball(v3(1.5, 0.1, 0.9), v3(1.0, 0.8, 1.2), 4);
    b.finish(s, ROCK);
    b.begin();
    b.ink(mat::LEAF, 0x6a6a3c);
    b.ball(v3(0.0, 0.6, 0.0), v3(1.5, 1.0, 1.4), 4);
    b.ball(v3(1.3, 0.4, 0.6), v3(0.9, 0.7, 1.0), 4);
    b.finish(s, BUSH);
}
pub fn build(b: &mut Bench, s: &mut Shapes) {
    trees(b, s);
    b.begin();
    heli(b);
    b.finish(s, HELI_M);
    b.begin();
    blades(b, 4, 7.2, 0.26);
    b.finish(s, ROTOR);
    b.begin();
    blades(b, 4, 1.35, 0.11);
    b.finish(s, TAIL_ROTOR);
    b.begin();
    cruise(b);
    b.finish(s, CRUISE_M);
    for (k, c) in [0xd8dadb, 0x24272a, 0xc79a1e, 0x7a1f1a].iter().enumerate() {
        b.begin();
        car(b, *c, false);
        b.finish(s, CAR + k);
    }
    b.begin();
    car(b, 0x2f6f9c, true);
    b.finish(s, BUS);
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
    port(b);
    b.finish(s, PORT_M);

    b.begin();
    bomber(b);
    b.grow(GIANT);
    b.finish(s, BOMBER_M);
    b.begin();
    fort(b);
    b.grow(HUGE);
    b.finish(s, FORT_M);
    b.begin();
    battleship(b);
    b.finish(s, BATTLE_M);
    b.begin();
    great_gun(b);
    b.finish(s, GUN_M);
    train(b, s);
    b.begin();
    b.ink(mat::HULL, 0x596067);
    b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO });
    b.lathe(&[(3.4, -1.5), (3.4, 0.9), (2.9, 1.5), (0.0, 1.5)], 18, true);
    b.at(IDENT);
    b.ink(mat::HULL, 0x8a2f26);
    b.block(v3(0.0, 2.5, 0.2), v3(2.0, 1.1, 2.4), 0.35);
    b.ink(mat::METAL, 0x24282c);
    for (x, y) in [(-0.8f32, 2.3f32), (0.8, 2.3), (-0.8, 3.0), (0.8, 3.0)] {
        b.rod(v3(x, y, -1.8), v3(x, y + 0.7, -7.2), 0.20, 0.15, 8);
    }
    b.grow(HUGE);
    b.finish(s, TURRET_M);
}
/// How much larger the bomber and the fortress are than they are drawn below.
pub const GIANT: f32 = 2.75;
pub const HUGE: f32 = 1.6;
/// The great guns of the battleship, and how long it is.
pub const GUNS: [V3; 4] = [V3 { x: 0.0, y: 19.5, z: -118.0 }, V3 { x: 0.0, y: 27.0, z: -84.0 }, V3 { x: 0.0, y: 25.0, z: 86.0 }, V3 { x: 0.0, y: 17.5, z: 122.0 }];
pub const KEEL: f32 = 405.0;
/// How wide its hull is at `z`, half of it.
pub fn beam(z: f32) -> f32 {
    let t = z / KEEL + 0.5;
    27.0 * smooth(0.0, 0.46, t).sqrt() * (1.0 - 0.34 * smooth(0.72, 1.0, t))
}
/// Boxes of all sizes, strewn over a surface: lockers, vents and whatever else a crew leaves on a deck. They are what tells
/// the eye how large the rest is.
pub fn clutter(b: &mut Bench, seed: u32, n: i32, big: f32, at: impl Fn(f32, f32) -> V3) {
    let mut r = Rng::new(seed);
    for _ in 0..n {
        let p = at(r.f(), r.f());
        let (x, y, z) = (r.range(0.35, 1.0) * big, r.range(0.3, 0.9) * big, r.range(0.4, 1.6) * big);
        b.block(p + UP * (y * 0.8), v3(x, y, z), 0.0);
    }
}
/// A light gun with two barrels, that points to the right and up.
pub fn quick_gun(b: &mut Bench, p: V3, k: f32) {
    b.block(p + UP * (0.9 * k), v3(1.3, 0.9, 1.5) * k, 0.35 * k);
    for z in [-0.5f32, 0.5] {
        b.rod(p + v3(0.6, 1.2, z) * k, p + v3(4.6, 3.6, z * 1.2) * k, 0.16 * k, 0.11 * k, 5);
    }
}
fn battleship(b: &mut Bench) {
    let (gray, dark, pale, red) = (0x69727a, 0x43494f, 0x818b92, 0x7a2a22);
    let deck = |z: f32| 16.0 + 7.5 * smooth(-60.0, -200.0, z) - 2.5 * smooth(110.0, 125.0, z);
    b.twin = true;
    for (y0, y1, c) in [(-7.0f32, 1.6f32, red), (1.6, 99.0, gray)] {
        b.ink(mat::STEEL, c);
        b.sheet(64, 4, true, |i, j| {
            let z = KEEL * (i as f32 / 64.0 - 0.5);
            let y = mix(y0, min(y1, deck(z)), j as f32 / 4.0);
            let flare = 0.80 + 0.20 * smooth(-8.0, 16.0, y);
            v3(max(beam(z) * flare, 0.05), y, z + 16.0 * (1.0 - smooth(0.0, 0.16, i as f32 / 64.0)) * smooth(20.0, -6.0, y))
        }, |_| (0.0, 0.0));
    }
    b.ink(mat::STEEL, dark);
    b.sheet(64, 1, false, |i, j| {
        let z = KEEL * (i as f32 / 64.0 - 0.5);
        v3(beam(z) * j as f32, deck(z), z)
    }, |_| (0.0, 0.0));
    // Belts of armour, and the small guns along the sides.
    b.ink(mat::STEEL, pale);
    for k in 0..9 {
        let z = -64.0 + 16.0 * k as f32;
        b.block(v3(beam(z) - 3.0, deck(z) + 2.6, z), v3(3.2, 2.6, 5.4), 0.6);
        b.rod(v3(beam(z) - 0.5, deck(z) + 3.6, z), v3(beam(z) + 7.5, deck(z) + 6.4, z - 2.0), 0.42, 0.30, 8);
    }
    // A belt along the side, that stands out a little.
    b.sheet(40, 2, true, |i, j| {
        let z = -128.0 + 262.0 * i as f32 / 40.0;
        let y = 3.2 + 6.4 * j as f32 / 2.0;
        v3(beam(z) * (0.80 + 0.20 * smooth(-8.0, 16.0, y)) + if j == 1 { 0.9 } else { 0.0 }, y, z)
    }, |_| (0.0, 0.0));
    // Railings.
    b.ink(mat::PLASTIC, 0x9aa3a8);
    for i in 0..50 {
        let (z0, z1) = (-196.0 + 7.8 * i as f32, -196.0 + 7.8 * (i + 1) as f32);
        let at = |z: f32, h: f32| v3(beam(z) - 0.35, deck(z) + h, z);
        for h in [0.75f32, 1.45] {
            b.flat(at(z0, h), at(z1, h), at(z1, h + 0.11), at(z0, h + 0.11));
        }
        for z in [z0, (z0 + z1) * 0.5] {
            b.flat(at(z, 0.0), at(z + 0.12, 0.0), at(z + 0.12, 1.5), at(z, 1.5));
        }
    }
    // Boats in their davits, and light guns on the decks above.
    for z in [-8.0f32, 7.0, 22.0] {
        b.ink(mat::PLASTIC, 0xd8d4c8);
        b.ball(v3(18.6, 29.4, z), v3(1.7, 1.5, 5.2), 7);
        b.ink(mat::PLASTIC, 0xc8571e);
        b.block(v3(18.6, 30.3, z), v3(1.25, 0.6, 4.2), 0.3);
        b.ink(mat::STEEL, pale);
        for e in [-4.0f32, 4.0] {
            b.rod(v3(16.4, 27.5, z + e), v3(18.8, 33.0, z + e), 0.24, 0.20, 5);
        }
    }
    b.ink(mat::STEEL, 0x586067);
    for z in [-46.0f32, -38.0, 38.0, 47.0] {
        quick_gun(b, v3(14.0, 27.3, z), 1.25);
    }
    for z in [-14.0f32, 20.0, 40.0] {
        quick_gun(b, v3(10.8, 34.0, z), 1.1);
    }
    quick_gun(b, v3(7.0, 40.5, 47.0), 1.0);
    // The wings of the bridge.
    b.ink(mat::STEEL, pale);
    b.block(v3(12.6, 47.6, -34.0), v3(3.4, 0.35, 2.2), 0.0);
    b.block(v3(15.8, 48.6, -34.0), v3(0.2, 1.1, 2.2), 0.0);
    b.rod(v3(11.0, 58.0, -30.0), v3(14.5, 58.0, -30.0), 0.3, 0.3, 6);
    b.ball(v3(15.4, 58.4, -30.0), v3(1.5, 1.7, 1.5), 6);
    // Anchors and their chains.
    b.ink(mat::METAL, 0x2c3033);
    b.rod(v3(4.5, 23.8, -190.0), v3(6.5, 21.7, -160.0), 0.40, 0.40, 5);
    b.block(v3(beam(-184.0) + 0.5, 14.0, -184.0), v3(0.7, 2.6, 0.7), 0.2);
    b.block(v3(beam(-184.0) + 0.5, 11.6, -184.0), v3(0.7, 0.7, 2.4), 0.2);
    // A crane beside the funnels.
    b.ink(mat::STEEL, gray);
    b.rod(v3(13.5, 27.0, 62.0), v3(13.5, 45.0, 62.0), 0.8, 0.6, 7);
    b.rod(v3(13.5, 34.0, 62.0), v3(17.0, 47.0, 88.0), 0.5, 0.3, 6);
    b.twin = false;
    b.flat(v3(-beam(202.0), -7.0, 202.5), v3(beam(202.0), -7.0, 202.5), v3(beam(202.0), 13.5, 202.5), v3(-beam(202.0), 13.5, 202.5));
    // What the raised guns stand on.
    b.ink(mat::STEEL, gray);
    b.block(v3(0.0, 20.0, -76.0), v3(13.0, 6.0, 22.0), 1.5);
    b.block(v3(0.0, 19.0, 78.0), v3(12.5, 5.5, 20.0), 1.5);
    b.block(v3(0.0, 21.0, 4.0), v3(16.0, 6.5, 58.0), 1.8);
    b.block(v3(0.0, 30.0, -2.0), v3(12.5, 4.0, 46.0), 1.4);
    // The tower, deck upon deck, each leaning over the one below.
    for (k, (w, l)) in [(11.0f32, 13.0f32), (9.0, 11.0), (10.4, 11.5), (7.6, 9.0), (8.8, 9.6), (6.0, 7.0), (7.2, 7.4)].iter().enumerate() {
        let y = 37.0 + 7.0 * k as f32;
        b.ink(mat::STEEL, if k & 1 == 0 { pale } else { gray });
        b.block(v3(0.0, y, -30.0), v3(*w, 3.5, *l), 0.9);
        b.ink(mat::LAMP, 0xffc070);
        b.block(v3(0.0, y + 1.3, -30.0), v3(*w + 0.08, 0.35, *l + 0.08), 0.02);
    }
    b.ink(mat::STEEL, dark);
    b.block(v3(0.0, 87.0, -30.0), v3(12.0, 1.4, 2.6), 0.6);
    b.rod(v3(0.0, 84.0, -28.0), v3(0.0, 112.0, -26.0), 0.9, 0.25, 8);
    for y in [94.0f32, 101.0] {
        b.rod(v3(-8.0, y, -27.0), v3(8.0, y, -27.0), 0.35, 0.35, 6);
    }
    // Two funnels, and the tower at the back.
    for z in [8.0f32, 34.0] {
        b.ink(mat::STEEL, gray);
        b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: v3(0.0, 0.97, 0.24), t: v3(0.0, 32.0, z) }.scaled(v3(0.8, 1.3, 1.0)));
        b.lathe(&[(7.4, 0.0), (6.6, 24.0), (7.1, 25.0), (7.1, 29.0), (5.6, 29.0), (5.2, 20.0), (0.0, 20.0)], 20, false);
        b.at(IDENT);
    }
    // What lies about on the decks, and wires from mast to mast.
    b.ink(mat::STEEL, 0x565e65);
    clutter(b, 5, 70, 1.1, |x, z| {
        let z = mix(-176.0, 190.0, z);
        v3((x * 2.0 - 1.0) * (beam(z) - 4.0), deck(z), z)
    });
    clutter(b, 6, 54, 1.0, |x, z| v3((x * 2.0 - 1.0) * 14.5, 27.4, mix(-50.0, 58.0, z)));
    clutter(b, 7, 34, 0.9, |x, z| v3((x * 2.0 - 1.0) * 11.0, 33.9, mix(-46.0, 42.0, z)));
    b.ink(mat::METAL, 0x202326);
    for x in [-7.6f32, 7.6] {
        b.rod(v3(x, 101.0, -27.0), v3(x * 0.4, 66.0, 56.0), 0.09, 0.09, 4);
        b.rod(v3(x, 94.0, -27.0), v3(x * 0.3, 25.0, -190.0), 0.09, 0.09, 4);
    }
    for z in [8.0f32, 34.0] {
        for a in 0..5 {
            let a = a as f32 * 1.256 + 0.4;
            b.rod(v3(5.4 * cos(a), 33.0, z + 8.8 * sin(a)), v3(5.0 * cos(a), 58.0, z + 6.0 + 7.6 * sin(a)), 0.35, 0.35, 5);
        }
    }
    b.ink(mat::STEEL, pale);
    // The great radar.
    b.block(v3(0.0, 92.0, -30.6), v3(9.0, 2.0, 0.4), 0.0);
    b.block(v3(0.0, 40.0, 56.0), v3(8.0, 8.0, 8.0), 1.2);
    b.block(v3(0.0, 51.0, 56.0), v3(9.4, 3.0, 7.0), 0.8);
    b.ink(mat::PLASTIC, 0xc9cfd2);
    b.ball(v3(0.0, 60.0, 56.0), v3(6.0, 6.0, 6.0), 10);
    b.ink(mat::LAMP, 0xff3020);
    b.ball(v3(0.0, 112.5, -26.0), v3(0.9, 0.9, 0.9), 6);
}
/// A turret with three barrels, each as long as a fighter.
fn great_gun(b: &mut Bench) {
    b.ink(mat::STEEL, 0x5a6269);
    b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: ZERO });
    b.lathe(&[(12.0, -6.0), (12.0, 1.0), (0.0, 1.0)], 24, true);
    b.at(IDENT);
    b.ink(mat::STEEL, 0x737d85);
    b.block(v3(0.0, 5.0, 3.0), v3(11.5, 4.2, 14.0), 2.0);
    b.ink(mat::STEEL, 0x4b5258);
    for x in [-6.4f32, 0.0, 6.4] {
        b.block(v3(x, 5.6, -11.4), v3(2.0, 2.4, 1.6), 0.5);
        b.rod(v3(x, 5.6, -11.0), v3(x, 14.0, -41.0), 1.35, 0.85, 14);
        b.rod(v3(x, 13.7, -39.9), v3(x, 14.4, -42.4), 1.12, 1.12, 12);
    }
    b.ink(mat::METAL, 0x9aa2a8);
    b.rod(v3(-13.4, 7.6, 9.0), v3(13.4, 7.6, 9.0), 0.8, 0.8, 8);
}
/// How long the cars of the train are, from the first kind on, and how wide and high all of them.
pub const LONG: [f32; 4] = [66.0, 50.0, 50.0, 46.0];
pub const CAR_W: f32 = 7.6;
pub const CAR_H: f32 = 17.0;
fn train(b: &mut Bench, s: &mut Shapes) {
    let (green, dark, rust, pale) = (0x4a5240, 0x2f342c, 0x7a3a26, 0x6a725c);
    for kind in 0..4usize {
        b.begin();
        let l = LONG[kind] * 0.5 - 1.0;
        // Wheels, each higher than two men, under a frame.
        b.twin = true;
        let n = if kind == 0 { 7 } else { 5 };
        for k in 0..n {
            let z = (k as f32 / (n - 1) as f32 - 0.5) * (2.0 * l - 8.0);
            b.ink(mat::METAL, 0x3a3d40);
            b.at(M34 { t: v3(5.6, 2.4, z), ..M34::about(UP, 0.5 * PI) });
            b.lathe(&[(0.0, -0.7), (1.0, -0.6), (2.0, -0.7), (2.4, -0.6), (2.4, 0.5), (2.0, 0.6), (0.9, 0.4), (0.0, 0.8)], 20, true);
            b.at(IDENT);
        }
        b.twin = false;
        b.ink(mat::STEEL, dark);
        b.block(v3(0.0, 4.4, 0.0), v3(6.8, 1.2, l), 0.4);
        b.ink(mat::METAL, 0x55595c);
        b.rod(v3(0.0, 4.2, -l - 1.6), v3(0.0, 4.2, l + 1.6), 0.6, 0.6, 8);
        if kind == 0 {
            // The engine: a plough, a long boiler behind plates, a cabin, and two stacks.
            b.ink(mat::STEEL, rust);
            for x in [-1.0f32, 1.0] {
                b.flat(v3(0.0, 0.6, -l - 7.0), v3(7.4 * x, 0.6, -l + 2.0), v3(7.4 * x, 9.0, -l + 1.0), v3(0.0, 6.0, -l - 4.0));
            }
            b.ink(mat::STEEL, green);
            b.at(M34::at(v3(0.0, 10.4, 0.0)));
            b.lathe(&[(0.0, -l + 0.5), (3.6, -l + 0.8), (5.4, -l + 3.0), (5.8, -l + 8.0), (5.8, 10.0), (0.0, 10.0)], 22, false);
            b.at(IDENT);
            b.block(v3(0.0, 11.0, 20.0), v3(7.4, 6.4, 11.0), 1.2);
            b.block(v3(0.0, 18.0, 16.0), v3(5.0, 1.8, 5.0), 0.6);
            for x in [-6.6f32, 6.6] {
                b.block(v3(x, 8.0, -8.0), v3(0.7, 3.4, l - 14.0), 0.3);
            }
            b.ink(mat::METAL, 0x24272a);
            for z in [-19.0f32, -11.0] {
                b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(0.0, 15.0, z) });
                b.lathe(&[(1.9, 0.0), (1.7, 4.4), (2.3, 5.0), (2.3, 6.2), (1.5, 6.2), (1.3, 3.0), (0.0, 3.0)], 16, false);
                b.at(IDENT);
            }
            // Pipes along the boiler, a dome, and a walk with a rail.
            b.ink(mat::METAL, 0x6a4a30);
            for x in [-1.0f32, 1.0] {
                b.rod(v3(3.6 * x, 15.3, -l + 5.0), v3(3.6 * x, 15.3, 9.0), 0.26, 0.26, 6);
                b.rod(v3(5.9 * x, 12.4, -l + 7.0), v3(5.9 * x, 12.4, 9.0), 0.20, 0.20, 6);
                b.rod(v3(7.3 * x, 13.2, -l + 10.0), v3(7.3 * x, 13.2, 9.0), 0.10, 0.10, 4);
                for k in 0..7 {
                    let z = -l + 10.0 + 4.6 * k as f32;
                    b.rod(v3(7.3 * x, 11.2, z), v3(7.3 * x, 13.2, z), 0.08, 0.08, 4);
                    b.rod(v3(5.4 * x, 13.0, z), v3(3.6 * x, 15.3, z), 0.10, 0.10, 4);
                }
            }
            b.ink(mat::STEEL, dark);
            b.ball(v3(0.0, 15.8, -3.0), v3(2.1, 2.4, 2.1), 9);
            b.ball(v3(0.0, 15.8, 4.0), v3(1.7, 1.9, 1.7), 8);
            for k in 0..8 {
                // Bands around the boiler.
                b.at(M34::at(v3(0.0, 10.4, -l + 8.5 + 4.4 * k as f32)));
                b.lathe(&[(5.75, -0.25), (6.0, -0.2), (6.0, 0.2), (5.75, 0.25)], 22, true);
                b.at(IDENT);
            }
            clutter(b, 3, 14, 0.6, |x, z| v3((x * 2.0 - 1.0) * 4.0, 19.7, mix(12.0, 20.0, z)));
            clutter(b, 4, 12, 0.7, |x, z| v3((x * 2.0 - 1.0) * 6.0, 17.3, mix(23.0, 30.0, z)));
            b.ink(mat::LAMP, 0xfff0c8);
            b.ball(v3(0.0, 14.0, -l + 1.0), v3(1.6, 1.6, 0.9), 8);
            for x in [-4.6f32, 4.6] {
                b.ball(v3(x, 7.0, -l - 0.4), v3(0.9, 0.9, 0.6), 6);
            }
            b.ink(mat::LAMP, 0xff8a3a);
            b.block(v3(0.0, 14.4, 20.0), v3(7.46, 0.6, 8.0), 0.02);
        } else {
            // Walls that lean in, with slits that glow.
            b.ink(mat::STEEL, green);
            let (w0, w1, y0, y1) = (CAR_W, CAR_W - 1.8, 5.4, if kind == 3 { 15.0 } else { 11.5 });
            for x in [-1.0f32, 1.0] {
                b.flat(v3(w0 * x, y0, -l * x), v3(w0 * x, y0, l * x), v3(w1 * x, y1, l * x), v3(w1 * x, y1, -l * x));
                b.flat(v3(-w0 * x, y0, l * x), v3(w0 * x, y0, l * x), v3(w1 * x, y1, l * x), v3(-w1 * x, y1, l * x));
            }
            b.flat(v3(-w1, y1, l), v3(w1, y1, l), v3(w1, y1, -l), v3(-w1, y1, -l));
            b.ink(mat::STEEL, pale);
            for k in 0..6 {
                let z = (k as f32 / 5.0 - 0.5) * (2.0 * l - 5.0);
                b.block(v3(0.0, 8.0, z), v3(w0 - 0.1, 2.9, 0.5), 0.15);
            }
            b.ink(mat::LAMP, 0xff9a4a);
            for k in 0..5 {
                let z = (k as f32 / 4.0 - 0.5) * (2.0 * l - 14.0);
                b.block(v3(0.0, 8.8, z), v3(w0 - 0.74, 0.22, 2.0), 0.02);
            }
            b.ink(mat::STEEL, rust);
            b.block(v3(0.0, 6.0, 0.0), v3(w0 + 0.05, 0.5, l + 0.05), 0.1);
            // Ladders, rails along the roof, and boxes and hatches on it.
            b.ink(mat::PLASTIC, 0x8a8f80);
            for x in [-1.0f32, 1.0] {
                b.rod(v3((w1 - 0.3) * x, y1 + 1.1, -l + 0.6), v3((w1 - 0.3) * x, y1 + 1.1, l - 0.6), 0.07, 0.07, 4);
                for k in 0..9 {
                    let z = (k as f32 / 8.0 - 0.5) * (2.0 * l - 1.4);
                    b.rod(v3((w1 - 0.3) * x, y1, z), v3((w1 - 0.3) * x, y1 + 1.1, z), 0.07, 0.07, 4);
                }
                for z in [-l + 2.2, l - 2.2] {
                    for k in 0..7 {
                        let t = (k as f32 + 0.5) / 7.0;
                        let (w, y) = (mix(w0, w1, t) + 0.16, mix(y0, y1, t));
                        b.block(v3(w * x, y, z), v3(0.08, 0.06, 0.55), 0.0);
                    }
                }
            }
            b.ink(mat::STEEL, dark);
            clutter(b, 10 + kind as u32, if kind == 3 { 26 } else { 18 }, 0.7, |x, z| v3((x * 2.0 - 1.0) * (w1 - 1.4), y1, (z - 0.5) * (2.0 * l - 4.0)));
            if kind == 1 {
                // A gun that would do for a ship, and small ones at the ends.
                b.ink(mat::STEEL, 0x5a624e);
                b.at(M34 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, -1.0), z: UP, t: v3(0.0, y1, 2.0) });
                b.lathe(&[(6.6, 0.0), (6.6, 1.4), (0.0, 1.4)], 20, true);
                b.at(IDENT);
                b.block(v3(0.0, y1 + 3.9, 3.0), v3(5.6, 2.6, 7.6), 1.1);
                b.ink(mat::METAL, 0x33373a);
                for x in [-2.4f32, 2.4] {
                    b.rod(v3(x, y1 + 4.4, -4.0), v3(x, y1 + 10.0, -23.0), 0.95, 0.62, 12);
                    b.rod(v3(x, y1 + 9.8, -22.4), v3(x, y1 + 10.4, -24.4), 0.85, 0.85, 10);
                }
                for z in [-19.0f32, 19.0] {
                    b.block(v3(0.0, y1 + 1.0, z), v3(2.2, 1.0, 2.2), 0.4);
                    for x in [-0.7f32, 0.7] {
                        b.rod(v3(x, y1 + 1.6, z), v3(x, y1 + 5.0, z - 3.6), 0.22, 0.16, 6);
                    }
                }
            } else if kind == 2 {
                // Boxes of missiles, raised.
                for z in [-14.0f32, 0.0, 14.0] {
                    b.ink(mat::STEEL, 0x5a624e);
                    b.at(M34 { t: v3(0.0, y1 + 3.4, z), ..M34::pitch(0.55) });
                    b.block(v3(0.0, 0.0, 0.0), v3(5.2, 2.2, 5.6), 0.3);
                    b.ink(mat::METAL, 0x15181a);
                    for x in 0..4 {
                        for y in 0..2 {
                            b.block(v3(-3.6 + 2.4 * x as f32, -1.0 + 2.0 * y as f32, -5.5), v3(0.85, 0.75, 0.2), 0.1);
                        }
                    }
                    b.at(IDENT);
                }
            } else {
                // Tanks and crates under nets: what blows up best.
                b.ink(mat::STEEL, 0x8a4a2a);
                for z in [-12.0f32, 0.0, 12.0] {
                    b.at(M34::at(v3(0.0, y1 + 0.4, z)));
                    b.lathe(&[(0.0, -5.4), (2.8, -5.0), (3.2, -4.0), (3.2, 4.0), (2.8, 5.0), (0.0, 5.4)], 16, false);
                    b.at(IDENT);
                }
            }
        }
        b.finish(s, CARS + kind);
    }
    // Forty metres of its way, on a bank or on a deck, a longer piece without sleepers, and a pier.
    for (id, long, deep) in [(BANK_M, 40.6f32, 9.0f32), (DECK_M, 40.6, 3.0), (FAR_M, 161.0, 12.0)] {
        b.begin();
        let l = long * 0.5;
        let wide = if id == DECK_M { 10.0 } else { 10.0 + deep * 1.3 };
        b.ink(mat::STONE, if id == DECK_M { 0x77756f } else { 0x6a6459 });
        b.flat(v3(-10.0, 0.0, l), v3(10.0, 0.0, l), v3(10.0, 0.0, -l), v3(-10.0, 0.0, -l));
        for x in [-1.0f32, 1.0] {
            b.flat(v3(10.0 * x, 0.0, l * x), v3(wide * x, -deep, l * x), v3(wide * x, -deep, -l * x), v3(10.0 * x, 0.0, -l * x));
        }
        if id == DECK_M {
            b.flat(v3(-10.0, -deep, -l), v3(10.0, -deep, -l), v3(10.0, -deep, l), v3(-10.0, -deep, l));
        }
        b.ink(mat::METAL, 0x8f8a84);
        for x in [-5.6f32, 5.6] {
            b.block(v3(x, 0.45, 0.0), v3(0.45, 0.45, l), 0.1);
        }
        if id != FAR_M {
            b.ink(mat::PLASTIC, 0x3a3029);
            for k in 0..14 {
                b.block(v3(0.0, 0.12, -l + 1.45 + 2.9 * k as f32), v3(8.2, 0.22, 0.6), 0.05);
            }
        }
        b.finish(s, id);
    }
    b.begin();
    b.ink(mat::STONE, 0x7f7c75);
    b.block(v3(0.0, -0.5, 0.0), v3(6.5, 0.5, 2.6), 0.0);
    b.finish(s, PIER_M);
}
/// Eight engines under a wing swept far back, a round body and a tall fin. Drawn 47 metres long and 52 wide, and then
/// made as large as a block of houses.
fn bomber(b: &mut Bench) {
    let (gray, red) = (0x6a7580, 0x9a3428);
    b.ink(mat::ALLOY, gray);
    b.lathe(&[(0.0, -24.0), (0.75, -23.4), (1.35, -21.6), (1.75, -18.0), (1.85, -12.0), (1.85, 10.0), (1.45, 16.0), (0.75, 21.5), (0.25, 23.4), (0.0, 23.5)], 22, false);
    b.ink(mat::GLASS, 0x20303a);
    b.block(v3(0.0, 1.42, -19.2), v3(1.0, 0.42, 1.1), 0.18);
    b.ball(v3(0.0, -0.55, -22.6), v3(0.8, 0.7, 1.1), 8);
    b.ball(v3(0.0, 0.25, 22.6), v3(0.55, 0.55, 0.9), 8);
    b.ink(mat::METAL, 0x202428);
    for x in [-0.2f32, 0.2] {
        b.rod(v3(x, 0.25, 23.0), v3(x, 0.30, 25.4), 0.07, 0.06, 6);
    }
    b.twin = true;
    b.ink(mat::ALLOY, 0x626d78);
    let w = Wing { a: (1.0, -6.5, 3.6), b: (26.0, 10.5, 14.0), thick: (0.13, 0.10), y: 0.75, droop: -0.035 };
    slab(b, &w, 1.0, 26.0, 0.0, 1.0, 8, 7);
    let t = Wing { a: (0.6, 15.5, 20.6), b: (9.4, 21.0, 23.8), thick: (0.09, 0.08), y: 0.55, droop: 0.03 };
    slab(b, &t, 0.6, 9.4, 0.0, 1.0, 4, 5);
    // Turrets on its back and rows of windows, small against the rest.
    b.ink(mat::ALLOY, 0x555f69);
    for z in [-9.5f32, 7.0] {
        b.ball(v3(0.95, 1.55, z), v3(0.42, 0.42, 0.6), 7);
        b.rod(v3(0.95, 1.75, z), v3(1.05, 2.05, z - 1.3), 0.06, 0.045, 6);
    }
    b.ink(mat::LAMP, 0xffc878);
    for k in 0..16 {
        b.block(v3(1.80, 0.35, -16.0 + 1.55 * k as f32), v3(0.05, 0.10, 0.22), 0.0);
    }
    for (x, z) in [(6.0f32, -5.4f32), (10.6, -2.3), (15.2, 0.9), (19.8, 4.1)] {
        let y = 0.75 - 0.035 * (x - 1.0) - 1.55;
        b.ink(mat::ALLOY, gray);
        b.at(M34::at(v3(x, y, z)));
        b.lathe(&[(0.86, -3.6), (1.12, -3.0), (1.18, -0.5), (0.95, 2.6), (0.66, 4.0)], 16, false);
        b.ink(mat::METAL, 0x2a2d31);
        b.lathe(&[(0.0, -3.2), (0.84, -3.0), (0.88, -3.6)], 16, false);
        b.ink(mat::PIPE, 0x4a423c);
        b.lathe(&[(0.0, 3.6), (0.60, 3.7), (0.66, 4.0)], 16, false);
        b.at(IDENT);
        b.ink(mat::ALLOY, gray);
        b.block(v3(x, y + 1.35, z + 1.2), v3(0.16, 0.7, 2.6), 0.08);
    }
    // Fences and fairings on the wing, and what sticks out of the body.
    b.ink(mat::ALLOY, 0x59636d);
    for x in [4.2f32, 8.4, 12.9, 17.4, 22.4] {
        let (p, q) = (w.at(x, 0.16), w.at(x, 0.86));
        b.block((p + q) * 0.5 + UP * 0.05, v3(0.035, 0.15, 1.9), 0.0);
        let q = w.at(x, -0.84);
        b.block(q - UP * 0.06, v3(0.13, 0.12, 1.1), 0.05);
    }
    clutter(b, 21, 26, 0.13, |x, z| w.at(mix(2.4, 24.5, x), mix(0.25, 0.8, z)));
    b.ink(mat::METAL, 0x23282c);
    for z in [-14.0f32, -5.0, 4.0, 11.0] {
        b.rod(v3(0.42, 1.74, z), v3(0.42, 2.45, z + 0.35), 0.030, 0.014, 4);
        b.rod(v3(0.8, -1.60, z + 1.6), v3(0.8, -2.15, z + 1.9), 0.035, 0.016, 4);
    }
    b.twin = false;
    b.ink(mat::ALLOY, 0x59636d);
    b.ball(v3(0.0, 1.85, -13.0), v3(0.62, 0.42, 1.3), 8);
    b.ball(v3(0.0, -1.80, -14.5), v3(0.95, 0.62, 1.7), 9);
    b.ball(v3(0.0, 1.70, 12.5), v3(0.45, 0.34, 0.9), 7);
    clutter(b, 22, 22, 0.12, |x, z| v3((x * 2.0 - 1.0) * 0.8, 1.68, mix(-17.0, 9.5, z)));
    b.block(v3(0.0, -1.84, -1.0), v3(1.1, 0.10, 5.6), 0.05);
    b.ink(mat::ALLOY, red);
    let f = Wing { a: (0.0, 11.5, 20.8), b: (9.6, 19.4, 23.6), thick: (0.09, 0.07), y: 0.0, droop: 0.0 };
    b.at(M34 { t: v3(0.0, 1.0, 0.0), ..M34::about(v3(0.0, 0.0, 1.0), 0.5 * PI) });
    slab(b, &f, 0.0, 9.6, 0.0, 1.0, 5, 5);
    b.at(IDENT);
    b.ink(mat::LAMP, 0xff3020);
    b.ball(v3(0.0, 2.05, 2.0), v3(0.25, 0.18, 0.25), 6);
}
/// The outline of the fortress before it is made larger: the front and the back edge at `x` metres from the middle, and half
/// its height there.
pub const SPAN: f32 = 92.0;
pub fn fort_edge(x: f32) -> (f32, f32, f32) {
    let t = abs(x) / SPAN;
    (mix(-38.0, 26.0, t), mix(30.0, 44.0, t), mix(7.6, 1.2, t))
}
/// Where its six turrets stand, and where its heart is.
pub const POSTS: [V3; 6] = [V3 { x: 26.0, y: 6.4, z: 4.0 }, V3 { x: -26.0, y: 6.4, z: 4.0 }, V3 { x: 56.0, y: 4.0, z: 20.0 }, V3 { x: -56.0, y: 4.0, z: 20.0 }, V3 { x: 13.0, y: 7.2, z: -12.0 }, V3 { x: -13.0, y: 7.2, z: -12.0 }];
pub const REACTOR: V3 = V3 { x: 0.0, y: -9.5, z: 2.0 };
fn fort(b: &mut Bench) {
    let (dark, light, red) = (0x434a50, 0x5c656c, 0x8a2f26);
    b.twin = true;
    b.ink(mat::ALLOY, dark);
    let w = Wing { a: (0.0, -38.0, 30.0), b: (SPAN, 26.0, 44.0), thick: (0.215, 0.130), y: 0.0, droop: 0.0 };
    slab(b, &w, 0.0, SPAN, 0.0, 1.0, 14, 9);
    // Bands of armour along the leading edge, and hatches.
    b.ink(mat::ALLOY, light);
    for k in 0..7 {
        let x = 8.0 + 11.5 * k as f32;
        let (a, _, h) = fort_edge(x);
        b.block(v3(x, h * 0.72, a + 17.0), v3(3.6, 0.8, 6.0), 0.4);
        b.block(v3(x, -h * 0.72, a + 18.0), v3(3.0, 0.8, 5.0), 0.4);
    }
    // Streets of pipes, vents and houses on its back, and more below.
    b.ink(mat::ALLOY, 0x4d555b);
    clutter(b, 31, 90, 1.0, |x, z| w.at(mix(7.5, 80.0, x * x), mix(0.16, 0.90, z)));
    clutter(b, 32, 26, 2.1, |x, z| w.at(mix(9.0, 62.0, x), mix(0.24, 0.80, z)));
    clutter(b, 33, 44, 1.2, |x, z| w.at(mix(4.0, 70.0, x), -mix(0.16, 0.86, z)) - UP * 1.4);
    b.ink(mat::METAL, 0x5a4a3c);
    for c in [0.34f32, 0.37, 0.72] {
        for k in 0..6 {
            let x = |k: i32| 10.0 + 11.0 * k as f32;
            b.rod(w.at(x(k), c) + UP * 0.45, w.at(x(k + 1), c) + UP * 0.45, 0.42, 0.42, 6);
        }
    }
    b.ink(mat::ALLOY, light);
    for (x, c) in [(18.0f32, 0.46f32), (40.0, 0.36), (68.0, 0.5)] {
        // Domes, each with a dish in it.
        b.ball(w.at(x, c), v3(2.6, 2.4, 2.6), 9);
    }
    for (x, c) in [(33.0f32, 0.62f32), (48.0, 0.60), (74.0, 0.42), (12.0, 0.80)] {
        quick_gun(b, w.at(x, c), 1.3);
    }
    // Lamps along both edges.
    b.ink(mat::LAMP, 0xffd9a0);
    for k in 0..14 {
        let x = 7.0 + 6.0 * k as f32;
        b.block(w.at(x, 0.022) + v3(0.0, 0.0, -0.1), v3(0.5, 0.12, 0.3), 0.0);
        b.block(w.at(x, 0.985), v3(0.5, 0.12, 0.3), 0.0);
    }
    // Engines over the back edge.
    for k in 0..4 {
        let x = 20.0 + 15.0 * k as f32;
        let (_, e, h) = fort_edge(x);
        b.ink(mat::ALLOY, light);
        b.at(M34::at(v3(x, h * 0.35 + 3.0, e - 9.0)));
        b.lathe(&[(2.5, -9.5), (3.3, -8.0), (3.5, -1.0), (3.0, 7.0), (2.4, 11.0)], 18, false);
        b.ink(mat::METAL, 0x1e2124);
        b.lathe(&[(0.0, -8.0), (2.4, -8.2), (2.5, -9.5)], 18, false);
        b.ink(mat::PIPE, 0x5a4a40);
        b.lathe(&[(0.0, 8.0), (2.2, 9.0), (2.4, 11.0)], 18, false);
        b.at(IDENT);
    }
    // Fins.
    b.ink(mat::ALLOY, red);
    b.at(M34 { t: v3(66.0, 1.5, 0.0), ..M34::about(v3(0.0, 0.0, 1.0), 0.5 * PI - 0.30) });
    let f = Wing { a: (0.0, 20.0, 41.0), b: (17.0, 33.0, 45.0), thick: (0.08, 0.06), y: 0.0, droop: 0.0 };
    slab(b, &f, 0.0, 17.0, 0.0, 1.0, 4, 5);
    b.at(IDENT);
    b.ink(mat::LAMP, 0xff3020);
    b.ball(v3(SPAN, 0.0, 35.0), v3(0.7, 0.7, 0.9), 6);
    b.twin = false;
    // The spine, the bridge and its masts.
    b.ink(mat::ALLOY, light);
    b.at(M34 { t: v3(0.0, 4.6, 0.0), ..IDENT }.scaled(v3(1.25, 0.8, 1.0)));
    b.lathe(&[(0.0, -47.0), (2.4, -44.0), (5.2, -34.0), (6.4, -20.0), (6.4, 14.0), (4.6, 28.0), (2.0, 37.0), (0.0, 38.0)], 20, false);
    b.at(IDENT);
    b.ink(mat::ALLOY, dark);
    b.block(v3(0.0, 12.0, 2.0), v3(4.2, 3.4, 8.5), 0.8);
    b.block(v3(0.0, 16.6, -0.5), v3(5.6, 1.5, 3.6), 0.5);
    b.ink(mat::LAMP, 0xffc878);
    for z in [-3.0f32, 0.0, 3.0, 6.0] {
        b.block(v3(0.0, 12.9, z), v3(4.26, 0.28, 0.8), 0.02);
    }
    b.block(v3(0.0, 16.8, -0.5), v3(5.66, 0.30, 3.66), 0.02);
    b.ink(mat::METAL, 0x9aa2a8);
    b.rod(v3(-2.0, 18.0, 1.0), v3(-2.0, 27.0, 1.5), 0.25, 0.08, 6);
    b.rod(v3(2.4, 18.0, 0.0), v3(2.4, 24.0, 0.4), 0.22, 0.08, 6);
    // Below hangs the cage of its heart.
    b.ink(mat::ALLOY, red);
    for (x, z) in [(-6.0f32, -5.0f32), (6.0, -5.0), (-6.0, 9.0), (6.0, 9.0)] {
        b.rod(v3(x, -4.5, z), v3(x * 0.55, -14.5, 2.0 + (z - 2.0) * 0.5), 0.8, 0.5, 8);
    }
    b.ink(mat::LAMP, 0xff7a30);
    b.ball(REACTOR, v3(4.2, 4.2, 4.2), 10);
}

//! Makes the island that comes with the game, before the game is built, and writes its heights. Runs on the computer
//! that builds the game, never in a browser.

mod gpu;
mod isle;
mod math;
mod places;

use isle::*;
use math::*;
use places::*;
use std::io::Write;

const N: usize = 2048;

/// The land before the rain, in metres; places in kilometres.
fn raw(x: f32, z: f32) -> f32 {
    let (wx, wz) = (fbm(x * 0.13 + 3.0, z * 0.13, 5) - 0.5, fbm(x * 0.13 + 40.0, z * 0.13 + 9.0, 5) - 0.5);
    let (px, pz) = (x + wx * 7.0, z + wz * 7.0);
    let r = (px * px * 0.92 + pz * pz).sqrt();
    let shore = fbm(x * 0.35 + 11.0, z * 0.35 + 5.0, 5) - 0.5;
    let mut land = 1.0 - smooth(14.5, 20.5, r + shore * 6.0);
    // A wide bay in the south-west, with the harbor in it.
    let (bx, bz) = (px - BAY.0, pz - BAY.1);
    land -= 1.15 * exp_neg((bx * bx * 0.9 + bz * bz * 1.3) * 0.028);
    let mount = smooth(6.5, -5.0, pz + 0.30 * px + wx * 5.0);
    let peaks = ridges(px * 0.16 + 2.7, pz * 0.16 + 8.1, 8);
    let hills = worn(px * 0.24 + 20.0, pz * 0.24 + 31.0, 9);
    let low = fbm(px * 0.5, pz * 0.5, 6);
    let mut h = 22.0 + 60.0 * low + hills * 330.0 * smooth(12.0, 3.0, pz + px * 0.2 + wz * 6.0);
    h += mount * (peaks * 2750.0 + hills * 700.0 - 120.0);
    // Fjords: long cuts from the north-western sea into the mountains.
    let f = abs(noise2(px * 0.10 + 7.3 + wz * 0.6, (pz - px) * 0.055 + 2.2) - 0.5);
    let cut = (1.0 - smooth(0.012, 0.085, f)) * smooth(4.0, -5.0, px) * smooth(1.0, -5.0, pz);
    h = mix(h, -140.0, cut * 0.97);
    let sea = -30.0 - 160.0 * smooth(0.0, -0.8, land);
    let t = smooth(-0.02, 0.42, land);
    mix(sea, h, t * t * (3.0 - 2.0 * t)) + 4.0
}
/// What is dug out: the gorge, the mine, and the ways to both mouths of the tunnel. `soft` leaves the walls to the rain.
fn dig(h: f32, x: f32, z: f32, soft: bool) -> f32 {
    let mut h = h;
    let mut near = (1e9, 0.0);
    for k in 0..48 {
        if x < 4.0 || x > 10.5 || z < -19.0 || z > -10.0 {
            break;
        }
        let (a, b) = (gorge(k as f32 / 8.0), gorge((k + 1) as f32 / 8.0));
        let (d, t) = beside(x, z, (a.0, a.1), (b.0, b.1));
        if d < near.0 {
            near = (d, mix(a.2, b.2, t));
        }
    }
    if near.0 < 1.4 {
        let rough = (noise2(x * 5.0 + 3.0, z * 5.0) - 0.5) * 0.05 + (noise2(x * 13.0, z * 13.0 + 7.0) - 0.5) * 0.02;
        let out = max(near.0 + rough - if soft { 0.075 } else { 0.060 }, 0.0) * 1000.0;
        // Steep above the bed, less so higher up.
        h = min(h, near.1 + min(out * 2.1, 170.0 + out * 0.9));
    }
    // The basin is deep enough for a lake.
    let basin = smooth(0.1, 0.6, x) * smooth(6.32, 6.0, x) * smooth(-15.4, -14.8, z) * smooth(-10.3, -10.8, z);
    h -= if soft { 0.0 } else { 52.0 * basin * smooth(650.0, 575.0, h) };
    let mut h = pit(h, x, z, (MINE.0, MINE.1), 520.0);
    let (a, b) = (TUBE_A, TUBE_B);
    let l = ((b.0 - a.0) * (b.0 - a.0) + (b.2 - a.2) * (b.2 - a.2)).sqrt();
    let (ux, uz) = ((b.0 - a.0) / l, (b.2 - a.2) / l);
    for (q, s) in [(a, -1.0f32), (b, 1.0)] {
        // Outwards from each mouth, and a little way in, so that the mouth stands free.
        let (px, pz) = (q.0 * 0.001, q.2 * 0.001);
        let (d, _) = beside(x, z, (px - ux * s * 0.03, pz - uz * s * 0.03), (px + ux * s * 0.75, pz + uz * s * 0.75));
        h = min(h, q.1 - 5.0 + max(d - 0.075, 0.0) * 1000.0 * 1.6);
    }
    h
}

fn main() {
    let cell = CELL / 1000.0;
    let place = |i: usize| (i as f32 - (N / 2) as f32) * cell;
    let mut q = vec![[0.0f32; 2]; N * N];
    for j in 0..N {
        for i in 0..N {
            let (x, z) = (place(i), place(j));
            let mut h = raw(x, z);
            for q in &PLACES {
                h = level(h, x, z, q);
            }
            // Heights in cells, so that slopes are slopes.
            q[j * N + i][0] = dig(bed(h, x, z), x, z, true) / CELL;
        }
    }
    let brush = Brush::new();
    let mut land = Field { n: N, q: &mut q };
    land.rain(&mut Rng::new(77), 2_600_000, 72, &brush);
    land.slide(10, 1.25);
    land.rain(&mut Rng::new(77), 500_000, 72, &brush);
    let mut out: Vec<u8> = Vec::with_capacity(N * N * 3);
    let (mut lo, mut hi) = (1e9f32, -1e9f32);
    for j in 0..N {
        for i in 0..N {
            let [h, flow] = land.q[j * N + i];
            let mut h = h * CELL;
            let (x, z) = (place(i), place(j));
            for q in &PLACES {
                h = level(h, x, z, &again(q));
            }
            h = dig(bed(h, x, z), x, z, false);
            (lo, hi) = (min(lo, h), max(hi, h));
            let v = clamp((h + LOW) / HIGH * 65535.0, 0.0, 65535.0) as u32;
            let f = clamp(gpu::gpu_log2(1.0 + flow) * 26.0, 0.0, 255.0) as u32;
            out.extend_from_slice(&[(v >> 8) as u8, v as u8, f as u8]);
        }
    }
    println!("heights {} to {}", lo, hi);
    std::fs::File::create("/tmp/ace/land.raw").unwrap().write_all(&out).unwrap();
}

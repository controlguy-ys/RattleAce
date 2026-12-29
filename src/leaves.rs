//! Woods that stand up from the ground. Close to the eye trees are things of their own; from there on the ray goes down
//! through a layer of crowns that are only worked out where it passes.

use crate::World;
use crate::land::*;
use crate::math::*;

/// How high the crowns reach.
const HIGH: f32 = 11.0;

/// What a ray met in the layer: how far away, how the crown faces there, and how high up in the layer that is. `lift` is
/// below nought where it came down to the ground. `part` says how much of a wood there is at all.
#[derive(Clone, Copy)]
pub struct Crown {
    pub t: f32,
    pub n: V3,
    pub lift: f32,
    pub part: f32,
    pub pick: u32,
}

/// The highest crown over a place: how high, from none to one, the way to its middle, and which one it is.
#[inline(always)]
fn crown(x: f32, z: f32, firs: f32, n4: u32) -> (f32, f32, f32, u32) {
    let (u, v) = (x * 0.125, z * 0.125);
    let (iu, iv) = ((u - 0.5).floor(), (v - 0.5).floor());
    let (mut best, mut tx, mut tz, mut pick) = (0.0, 0.0, 0.0, 0u32);
    let mut i = 0;
    while i < n4 {
        let (gx, gz) = (iu + (i & 1) as f32, iv + (i >> 1) as f32);
        let q = hash2(gx as i32, gz as i32);
        let (ex, ez) = (gx + 0.15 + (q & 255) as i32 as f32 * 0.0027 - u, gz + 0.15 + (q >> 8 & 255) as i32 as f32 * 0.0027 - v);
        let r2 = ex * ex + ez * ez;
        // Old ones tower over the rest, young ones hardly reach the light, and here and there one is gone.
        let age = (q >> 16 & 255) as i32 as f32 * 0.0039;
        let top = if q >> 8 & 15 == 0 { 0.10 } else { 0.42 + 0.58 * age * (1.4 - 0.4 * age) };
        // A dome, or a cone where firs grow.
        let h = top - if (q >> 24) as i32 as f32 * 0.0039 < firs { r2.sqrt() * (1.75 - 0.55 * age) } else { r2 * (2.05 - 0.95 * age) };
        if h > best {
            (best, tx, tz, pick) = (h, ex, ez, q);
        }
        i += 1;
    }
    (best, tx, tz, pick)
}

/// Follows the ray from `o` along `d`, which meets the ground `t` away, through the crowns above that place.
#[inline(always)]
pub fn canopy(w: &World, o: V3, d: V3, t: f32, fine: f32, r: f32, small: bool) -> Crown {
    let none = Crown { t, n: UP, lift: -1.0, part: 0.0, pick: 0 };
    let land = &w.land;
    let c = &land.chart;
    let size = t * fine;
    let near = if small { smooth(50.0, 170.0, t) } else { smooth(130.0, 320.0, t) };
    if size > 3.4 || near <= 0.0 || c.dry > 0.6 {
        return none;
    }
    let (x, y, z) = (o.x + d.x * t, o.y + d.y * t + t * t * ROUND, o.z + d.z * t);
    let thick = growth(land, x, z);
    if thick < 0.40 || y < 8.0 {
        return none;
    }
    let n = upward(land, x, z, 20.0);
    let steep = 1.0 - n.y;
    let up = if c.real != 0 { y + c.cold + 250.0 } else { y };
    // The same rule as for the color of the ground.
    let level = smooth(0.030, 0.010, steep) * smooth(190.0, 130.0, y) * smooth(3.0, 9.0, y);
    let mut part = near * smooth(0.515, 0.565, thick - level * 0.13 + smooth(0.02, 0.12, steep) * 0.10) * smooth(1200.0, 900.0, up) * smooth(0.25, 0.15, steep) * smooth(8.0, 18.0, y) * smooth(3.4, 2.2, size) * (1.0 - c.dry);
    if part > 0.0 && c.real != 0 {
        // In a park the map knows better than the picture of the town, which is coarse.
        part *= if max(abs(x), abs(z)) < TOWN - 8.0 { smooth(0.5, 0.1, paved(land, x, z).0) } else { smooth(0.12, 0.05, wetness(land, x, z)) };
    }
    let mut k = 0;
    while k < w.live.n8 && part > 0.0 {
        let q = &c.places[k as usize];
        if q.long > 0.0 {
            let (dx, dz) = (x - q.x * 1000.0, z - q.z * 1000.0);
            let r = (q.long + q.wide) * 1000.0 + 60.0;
            if dx * dx + dz * dz < r * r {
                let (s, e) = (crate::gpu::gpu_sin(q.turn), crate::gpu::gpu_cos(q.turn));
                part *= smooth(0.0, 60.0, max(abs(dx * s - dz * e) - q.long * 1000.0, abs(dx * e + dz * s) - q.wide * 1000.0));
            }
        }
        k += 1;
    }
    if part <= 0.03 {
        return none;
    }
    let firs = smooth(350.0, 750.0, up);
    let high = HIGH * part;
    // How fast the ray comes down to the ground, for each metre of its way.
    let fall = max(-d.dot(n) / n.y, 0.075);
    let long = min(high / fall, 125.0);
    let step = long * (1.0 / 9.0);
    let mut i = 0;
    while i < w.live.n8 as i32 + 1 {
        let s = t - long + step * (i as f32 + r);
        let (h, _, _, _) = crown(o.x + d.x * s, o.z + d.z * s, firs, w.live.n4);
        if h * high > (t - s) * fall {
            let (mut a, mut b) = (s - step, s);
            let mut j = 0;
            while j < 2 {
                let m = (a + b) * 0.5;
                let (h, _, _, _) = crown(o.x + d.x * m, o.z + d.z * m, firs, w.live.n4);
                if h * high > (t - m) * fall { b = m } else { a = m }
                j += 1;
            }
            let (h, ex, ez, pick) = crown(o.x + d.x * b, o.z + d.z * b, firs, w.live.n4);
            let lean = (n + v3(-ex, 0.0, -ez) * 2.3).norm();
            return Crown { t: max(b, 1.0), n: lean, lift: h, part, pick };
        }
        i += 1;
    }
    Crown { part, ..none }
}

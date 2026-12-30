//! The second half of the picture: clouds and smoke over it, all light put together, and then what a camera does:
//! gathering over time, halos, exposure and film.

use crate::World;
use crate::cloud;
use crate::frame::*;
use crate::gpu::*;
use crate::kern::*;
use crate::math::*;
use crate::smoke;

pub mod puff {
    pub const SMOKE: u32 = 0;
    pub const FIRE: u32 = 1;
    pub const SPARK: u32 = 2;
    /// The flame behind an engine.
    pub const FLAME: u32 = 3;
    pub const GLOW: u32 = 4;
    pub const TRACER: u32 = 5;
    pub const VAPOR: u32 = 6;
    pub const RING: u32 = 7;
    /// A stretch of a smoke trail.
    pub const TRAIL: u32 = 8;
    /// Mist that is drawn out along the air, soft all around.
    pub const MIST: u32 = 9;
}

/// Clouds for one point of every four.
pub fn clouds(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let cw = (l.w + 1) >> 1;
    if x >= cw || y >= (l.h + 1) >> 1 {
        return;
    }
    // While time stands still, the turns must not go along with the shifts within a point, or they show as a grid.
    let turn = if l.show[crate::flock::show::STILL] > 0.5 { hash2(l.count as i32, 5) >> 7 } else { l.count };
    let (ex, ey) = (min(fl(x * 2 + (turn & 1)), fl(l.w - 1)), min(fl(y * 2 + (turn >> 1 & 1)), fl(l.h - 1)));
    let i = (ey as i32 as u32 * l.w + ex as i32 as u32) as usize;
    let q = p.seen[i];
    let t = if q[3] & 15 == VOID { 90000.0 } else { f32::from_bits(q[0]) };
    let d = ray(l, ex + 0.5 + l.jx, ey + 0.5 + l.jy);
    let (r, _) = dice(x, y, l.count, 5);
    let (c, left, far) = cloud::follow(w, d, t, r, l.n16 * if l.mode & 2 != 0 { 4 } else { 6 });
    let (a, b) = between(l, p, ex, ey, min(far, 60000.0));
    let c = c * b + a * (1.0 - left);
    let e = put(c, left);
    p.cloud[(y * cw + x) as usize] = [e[0], e[1], far.to_bits(), t.to_bits()];
}
/// Clouds of the last pictures, moved to where they are now.
pub fn drift(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let (cw, ch) = ((l.w + 1) >> 1, (l.h + 1) >> 1);
    if x >= cw || y >= ch {
        return;
    }
    let (now, old) = ((l.count & 1) as usize, (l.count + 1 & 1) as usize);
    let i = y * cw + x;
    let here = p.cloud[i as usize];
    let (c, left) = get([here[0], here[1]]);
    let (mut lo, mut hi, mut lo_a, mut hi_a) = (c, c, left, left);
    let mut far = f32::from_bits(here[2]);
    // Points that look at the aircraft know nothing of the clouds behind it, and the other way round.
    let t = f32::from_bits(here[3]);
    let same = |q: u32| abs(gpu_log2(max(f32::from_bits(q), 0.05) / max(t, 0.05))) < 1.6;
    let mut k = 0;
    while k < 9 {
        let (ex, ey) = (x as i32 + k % 3 - 1, y as i32 + k / 3 - 1);
        k += 1;
        if ex < 0 || ey < 0 || ex >= cw as i32 || ey >= ch as i32 {
            continue;
        }
        let e = p.cloud[(ey as u32 * cw + ex as u32) as usize];
        if !same(e[3]) {
            continue;
        }
        let (c, a) = get([e[0], e[1]]);
        lo = min3(lo, c);
        hi = max3(hi, c);
        lo_a = min(lo_a, a);
        hi_a = max(hi_a, a);
        far = min(far, f32::from_bits(e[2]));
    }
    let mut out = [here[0], here[1]];
    if l.mode & 17 == 0 {
        let d = ray(l, fl(x) * 2.0 + 1.0, fl(y) * 2.0 + 1.0);
        let (px, py) = if t < 300.0 {
            // In front of something near: it goes along with that.
            let m = p.move_[(min(fl(y * 2), fl(l.h - 1)) as i32 as u32 * l.w + min(fl(x * 2), fl(l.w - 1)) as i32 as u32) as usize];
            (fl(x) * 2.0 + 1.0 + gpu_half_a(m), fl(y) * 2.0 + 1.0 + gpu_half_b(m))
        } else {
            before(l, d * min(far, 50000.0) + l.step)
        };
        let (fx, fy) = (px * 0.5 - 0.5, py * 0.5 - 0.5);
        let rush = abs(fx - fl(x)) + abs(fy - fl(y));
        let fresh = 0.11 + min(rush * 0.012, 0.24);
        if fx >= 0.0 && fy >= 0.0 && fx < fl(cw) - 1.0 && fy < fl(ch) - 1.0 {
            let (ix, iy) = (fx.floor(), fy.floor());
            let (u, v) = (fx - ix, fy - iy);
            // A curve through four points each way keeps edges that a straight mix would wash out.
            let four = |t: f32| (t * (-0.5 + t * (1.0 - 0.5 * t)), 1.0 + t * t * (-2.5 + 1.5 * t), t * (0.5 + t * (2.0 - 1.5 * t)), t * t * (-0.5 + 0.5 * t));
            let (wx, wy) = (four(u), four(v));
            let pick = |q: (f32, f32, f32, f32), k: i32| if k == 0 { q.0 } else if k == 1 { q.1 } else if k == 2 { q.2 } else { q.3 };
            let (mut h, mut g, mut sum) = (ZERO, 0.0, 0.0);
            let mut k = 0;
            while k < 16 {
                let (i, j) = (k & 3, k >> 2);
                k += 1;
                let q = p.drift[old][(clamp_i(iy as i32 + j - 1, 0, ch as i32 - 1) as u32 * cw + clamp_i(ix as i32 + i - 1, 0, cw as i32 - 1) as u32) as usize];
                if same(q[3]) {
                    let s = pick(wx, i) * pick(wy, j);
                    let (c, a) = get([q[0], q[1]]);
                    h = h + c * s;
                    g += a * s;
                    sum += s;
                }
            }
            let known = sum > 0.35;
            let k = if known { 1.0 / sum } else { 1.0 };
            let (h, g) = if known { (h * k, g * k) } else { (c, left) };
            let room = (hi - lo) * 0.20;
            let h = max3(min3(h, hi + room), lo - room);
            let g = clamp(g, lo_a - 0.03, hi_a + 0.03);
            out = put(max3(mix3(h, c, fresh), ZERO), sat(mix(g, left, fresh)));
        }
    }
    p.drift[now][i as usize] = [out[0], out[1], here[2], here[3]];
}

// ---------------------------------------------------------------- smoke, sparks and flames
/// A corner of one of the squares that they are drawn on.
pub fn puff_corner(w: &World, at: u32, nth: u32) {
    let l = &w.live;
    let q = &l.puffs[nth as usize];
    let k = at % 6;
    let (u, v) = (if k == 1 || k == 2 || k == 4 { 1.0 } else { -1.0 }, if k == 2 || k == 4 || k == 5 { 1.0 } else { -1.0 });
    let long = q.kind == puff::SPARK || q.kind == puff::FLAME || q.kind == puff::TRACER || q.kind == puff::TRAIL || q.kind == puff::MIST;
    let mut p = q.p;
    let mut size = q.size;
    let least = l.tall / fl(l.h) * 1.3;
    let mut fade = 1.0;
    if q.kind == puff::FLAME {
        // A frame around the whole flame, also when it is seen from its end.
        let axis = (q.to - q.p).norm();
        let e = mix3(q.p, q.to, v * 0.5 + 0.5);
        let d = e.norm();
        let side = axis.cross(d);
        let side = if side.dot(side) < 1e-4 { l.cam.x } else { side.norm() };
        let up = side.cross(d).norm();
        let up = if up.dot(axis) < 0.0 { -up } else { up };
        p = e + side * (u * size) + up * (v * size);
    } else if long {
        let axis = (q.to - q.p).norm();
        let e = mix3(q.p, q.to, v * 0.5 + 0.5);
        let far = max(-l.cam.z.dot(e), 0.1);
        // Never thinner than a point, but then fainter.
        let s = max(size, least * far);
        fade = size / s;
        size = s;
        let side = axis.cross(e).norm();
        let over = if q.kind == puff::TRAIL { size * 0.5 } else if q.kind == puff::MIST { 0.0 } else { size };
        p = e + side * (u * size) + axis * (v * over);
    } else {
        let far = max(-l.cam.z.dot(q.p), 0.1);
        let s = max(size, least * far);
        if q.kind == puff::GLOW {
            fade = (size / s) * (size / s);
            size = s;
        }
        // Smoke is solid enough to be seen from all around, so it does not turn with the eye.
        let spin = if q.kind == puff::SMOKE || q.kind == puff::FIRE { 0.0 } else { q.spin };
        let (c, s) = (gpu_cos(spin), gpu_sin(spin));
        p = q.p + l.cam.x * ((u * c - v * s) * size) + l.cam.y * ((u * s + v * c) * size);
    }
    let z = -l.cam.z.dot(p);
    let (x, y) = (l.cam.x.dot(p) / l.wide, l.cam.y.dot(p) / l.tall);
    // Everything lies at the same depth for the card; hiding is worked out for every point.
    gpu_out(0, x - 2.0 * l.jx / fl(l.w) * z);
    gpu_out(1, y + 2.0 * l.jy / fl(l.h) * z);
    gpu_out(2, z * 0.5);
    gpu_out(3, z);
    gpu_out(4, u);
    gpu_out(5, v);
    gpu_out(6, fl(q.kind));
    gpu_out(7, q.seed);
    // Mist and trails are dimmer under a cloud, and dimmer still inside one.
    let shade = if q.kind == puff::TRAIL || q.kind == puff::MIST || q.kind == puff::VAPOR { 0.34 + 0.66 * cloud::overcast(w, l.cam.t + q.p) } else { 1.0 };
    gpu_out(8, q.color.x * shade);
    gpu_out(9, q.color.y * shade);
    gpu_out(10, q.color.z * shade);
    gpu_out(11, q.alpha * fade);
    gpu_out(12, p.len());
    gpu_out(13, q.size);
    gpu_out(14, q.heat);
    // Some need more than fits here, and look themselves up by their number.
    gpu_out(15, if q.kind == puff::VAPOR || q.kind == puff::MIST { (q.to - q.p).len() } else { fl(nth) });
}
/// The color of something as hot as `t`, from dull red to white.
#[inline(always)]
pub fn ember(t: f32) -> V3 {
    let t = max(t, 0.0);
    v3(t * 2.4, t * t * 1.15, t * t * t * 0.62)
}
/// The jet behind a burner, followed through its volume: a blue sheath, a hot core, and shock diamonds where the
/// flow is squeezed again and again.
#[inline(always)]
fn flame(w: &World, x: f32, y: f32, nth: u32, scene: f32, c: V3) -> [u32; 2] {
    let l = &w.live;
    let q = &l.puffs[nth as usize];
    let d = ray(l, x + l.jx, y + l.jy);
    let axis = q.to - q.p;
    let long = axis.len();
    let axis = axis * (1.0 / long);
    let wide = q.size * 0.56;
    // Where the ray is inside a pipe around it.
    let (da, pa) = (d.dot(axis), q.p.dot(axis));
    let (dp, pp) = (d - axis * da, q.p - axis * pa);
    let (a, b) = (max(dp.dot(dp), 1e-6), dp.dot(pp));
    let e = b * b - a * (pp.dot(pp) - wide * wide * 1.32);
    if e <= 0.0 {
        return [0, 0];
    }
    let e = e.sqrt();
    let di = if abs(da) < 1e-4 { 1e4 } else { 1.0 / da };
    let (z0, z1) = (pa * di, (pa + long) * di);
    let near = max(max((b - e) / a, min(z0, z1)), 0.05);
    let end = min(min((b + e) / a, max(z0, z1)), scene);
    if near >= end {
        return [0, 0];
    }
    let n = 18;
    let dt = (end - near) / n as f32;
    let (r, _) = dice(x as i32 as u32, y as i32 as u32, l.count, 11);
    let mut sum = ZERO;
    let mut k = 0;
    while k < n {
        let t = near + dt * (k as f32 + r);
        k += 1;
        let o = d * t - q.p;
        let z = o.dot(axis);
        let s = z / long;
        let off = (o - axis * z).len() / wide;
        let (g, m) = cloud::noise(w, o.x * 0.055 + q.seed, z * 0.030 - l.time * 3.1, o.y * 0.055 + o.z * 0.03);
        let off = off * (1.0 + (m - 0.5) * 0.9 * s);
        let cell = z / (wide * 2.15) * (1.0 + 0.35 * s);
        let f = cell - cell.floor();
        // The edge swells between the shocks.
        let rim = off / ((1.0 - 0.42 * s) * (1.0 + 0.07 * gpu_sin(f * PI) * (1.0 - s)));
        if rim < 1.12 {
            let skin = smooth(1.12, 0.78, rim);
            let fade = 1.0 - smooth(0.10, 0.95, s + (g - 0.5) * 0.30);
            let blue = v3(0.16, 0.30, 1.0) * (skin * (0.25 + 0.75 * rim * rim) * (1.0 - smooth(0.0, 0.50, s)) * 0.42);
            let hot = c * (gpu_exp(-rim * rim * 2.6) * fade * (0.30 + 0.55 * g) * (0.55 + 0.9 * smooth(0.0, 0.25, s)));
            let gem = sat(1.0 - abs(f - 0.5) * 2.1 - off * 1.75);
            let gem = gem * (1.0 - smooth(0.05, 0.72, s)) * smooth(0.0, 0.03, s);
            sum = sum + (blue + hot + v3(1.0, 0.66, 0.36) * (gem * 5.5)) * fade;
        }
    }
    let k = sum * (dt / wide * q.heat * q.alpha * 0.62);
    // What is very bright does not get brighter without end.
    let k = k * (1.0 / (1.0 + luma(k) * 0.030));
    put(k, sat(luma(k) * 0.05) * 0.35)
}
/// One point of a square, dimmed by the clouds in front of it.
pub fn puff_point(w: &World, p: &Pix, x: f32, y: f32, u: f32, v: f32, kind: f32, seed: f32, r: f32, g: f32, b: f32, alpha: f32, far: f32, size: f32, heat: f32, long: f32) -> [u32; 2] {
    let l = &w.live;
    let ball = kind < 1.5;
    let (x, y) = if ball { (min(x.floor() * 2.0 + 1.0, fl(l.w) - 0.5), min(y.floor() * 2.0 + 1.0, fl(l.h) - 0.5)) } else { (x, y) };
    let (c, a) = get(puff_light(w, p, x, y, u, v, kind, seed, r, g, b, alpha, far, size, heat, long));
    let q = p.drift[(l.count & 1) as usize][((y as i32 as u32 >> 1) * ((l.w + 1) >> 1) + (x as i32 as u32 >> 1)) as usize];
    let (_, left) = get([q[0], q[1]]);
    let k = mix(1.0, left, smooth(1.2, 2.2, far / max(f32::from_bits(q[2]), 1.0)) * smooth(120.0, 320.0, far));
    if ball {
        // The air before it.
        let (e, t) = between(l, p, x, y, far);
        return put((c * t + e * a) * k, a * k);
    }
    put(c * k, a * k)
}
/// One point of a square: light in three numbers and how much it covers, as half floats.
#[inline(always)]
fn puff_light(w: &World, p: &Pix, x: f32, y: f32, u: f32, v: f32, kind: f32, seed: f32, r: f32, g: f32, b: f32, alpha: f32, far: f32, size: f32, heat: f32, long: f32) -> [u32; 2] {
    let l = &w.live;
    let i = (y as i32 as u32 * l.w + x as i32 as u32) as usize;
    let q = p.seen[i];
    let scene = if q[3] & 15 == VOID { 1e6 } else { f32::from_bits(q[0]) };
    let kind = (kind + 0.5) as i32 as u32;
    let c = v3(r, g, b);
    if far > scene + size {
        return [0, 0];
    }
    let round = u * u + v * v;
    if kind == puff::SPARK || kind == puff::TRACER {
        if far > scene {
            return [0, 0];
        }
        let s = max(1.0 - u * u, 0.0);
        let s = s * s * smooth(1.0, 0.5, abs(v)) * if kind == puff::TRACER { 0.35 + 0.65 * smooth(-1.0, 1.0, v) } else { 1.0 };
        return put(c * (s * alpha), 0.0);
    }
    if kind == puff::GLOW {
        if far > scene {
            return [0, 0];
        }
        let s = max(1.0 - round, 0.0);
        return put(c * ((s * s * s * 0.25 + smooth(0.10, 0.0, round)) * alpha), 0.0);
    }
    if kind == puff::RING {
        let s = round.sqrt();
        let e = smooth(0.80, 0.95, s) * smooth(1.0, 0.95, s) * alpha * smooth(0.0, size * 0.2, scene - far);
        return put(l.sunny * (0.10 * e), e * 0.4);
    }
    if kind == puff::FLAME {
        return flame(w, x, y, (long + 0.5) as i32 as u32, scene, c);
    }
    let nth = (long + 0.5) as i32 as u32;
    if kind == puff::SMOKE || kind == puff::FIRE {
        return smoke::billow(w, x, y, u, v, nth, scene, far, size, alpha, heat, c);
    }
    let soft = sat((scene - far) / (size * 0.45) + 0.55);
    let near = smooth(0.4, 5.0, far);
    let trail = kind == puff::TRAIL;
    let across = if trail { u * u } else { round };
    let (mut long, mut lit) = (long, 1.0);
    if trail {
        // It is round, and brighter on the side of the sun.
        let q = &l.puffs[nth as usize];
        let e = q.to - q.p;
        long = e.len();
        let side = e.cross(q.p).norm();
        lit = 0.70 + 0.55 * (side.dot(l.sun) * u + l.cam.z.dot(l.sun) * max(1.0 - across, 0.0).sqrt());
    }
    let along = v * 0.5 * long / size;
    // Stretches of a trail lie over each other at their ends, where each fades as the next one grows.
    let ends = if trail { sat((1.0 - abs(v)) * (long * 0.5 / size + 0.5)) } else { 1.0 };
    let (n, m) = cloud::noise(w, u * 0.11 + seed, along * 0.11 + seed * 1.7, seed * 0.7 + l.time * 0.006);
    let edge = max(1.0 - across, 0.0);
    let k = sat(edge * 1.5 - (1.0 - m) * 0.9 * (1.0 - edge * 0.4)) * (0.5 + 0.8 * n);
    let a = sat(k * alpha) * ends * soft * near * if trail { 1.0 } else { edge * edge };
    put(c * (a * lit * (0.62 + 0.38 * n)), a)
}

// ---------------------------------------------------------------- all together
pub fn compose(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let i = (y * l.w + x) as usize;
    let s = seen(w, p, x, y);
    let g = p.glass[i];
    let glass = g[0] != 0;
    let v = -s.d;
    let mut c = ZERO;
    let light = l.sunny * gpu_half_a(p.sun[i]);
    let q = p.calm[1][i];
    let (soft, _) = get([q[0], q[1]]);
    let (shine, _) = get([q[2], q[3]]);
    let sky = if s.kind == VOID { s.d } else { mirror(s.d, s.n) };
    if s.kind == VOID {
        c = heaven(l, p, s.d);
        if l.dull > 0.0 {
            // No blue is left behind rain clouds.
            let g = l.sky_side * 0.55 + l.sky_up * 0.30;
            c = mix3(c, g, 0.86 * l.dull);
        }
        let k = cloud::veil(w, s.d);
        let to = s.d.dot(l.sun);
        c = mix3(c, l.sunny * (0.10 + 0.10 * smooth(0.6, 1.0, to)) + l.sky_up * 0.45, k);
        let disc = smooth(0.9999855, 0.9999905, to);
        let near = max(to, 0.0);
        let halo = gpu_pow(near, 1800.0) * 0.55 + gpu_pow(near, 180.0) * 0.045;
        c = c + l.sunny * ((disc * 900.0 + halo) * (1.0 - 0.75 * k) * (1.0 - 0.98 * l.dull));
    } else if s.kind == SEA {
        let cv = max(v.dot(s.n), 0.01);
        let sg = s.rough * s.rough * 0.7;
        let k = 1.0 - min(cv, 1.0);
        let f = 0.02 + 0.98 * gpu_pow(k, 5.0 * gpu_exp(-2.69 * sg)) / (1.0 + 22.7 * sg * sg.sqrt());
        let back = light * (max(l.sun.y, 0.0) * 0.9) + l.sky_up * 1.6;
        c = s.color * back * (1.0 - f) + if glass { around(p, v3(sky.x, abs(sky.y), sky.z)) } else { shine } * f;
        let hv = (v + l.sun).norm();
        let fh = 0.02 + 0.98 * gpu_pow(1.0 - sat(hv.dot(v)), 5.0);
        c = c + light * min(glint(s.n, v, l.sun, max(s.rough * s.rough, 0.004)) * fh, 80.0);
        let foam = 1.0 - s.open;
        c = mix3(c, (light * (max(l.sun.y, 0.05) / PI) + l.sky_up * 0.9) * 0.72, foam);
    } else {
        let f0 = mix3(v3(0.04, 0.04, 0.04), s.color, s.metal);
        let nl = max(s.n.dot(l.sun), 0.0);
        let cv = max(v.dot(s.n), 0.0);
        let own = if s.kind == THING || l.show[crate::flock::show::STILL] > 0.5 { soft } else { mix3(l.sky_low, l.sky_up, s.n.y * 0.5 + 0.5) * s.open };
        c = s.color * (1.0 - s.metal) * (light * (nl / PI) + own);
        let f = fresnel(f0, cv, s.rough);
        if s.kind == THING {
            // Behind glass nothing is followed further. Inside the mountain there is no sky to be seen in a wall.
            let m = if glass { around(p, sky) * (0.6 * (1.0 - 0.97 * l.indoors)) } else { shine };
            c = c + m * f * (1.0 - 0.35 * s.rough);
        } else if s.rough < 0.5 {
            c = c + around(p, v3(sky.x, abs(sky.y), sky.z)) * f * (1.0 - s.rough * 2.0);
        }
        let a = max(s.rough * s.rough, 0.003);
        c = c + light * f0 * min(glint(s.n, v, l.sun, a), 90.0);
        c = c + s.color * s.glow;
        if l.mode & 4 != 0 && s.t < 2.2 {
            // Flood lamps under the shield, and eyes that open for what is dark.
            c = c + s.color * (l.sky_up * 0.24 + l.sunny * 0.012 + v3(0.05, 0.05, 0.048));
        }
        // Flashes of guns and explosions, and the glow of the burners on what is near.
        let mut k = 0;
        while k < 2 {
            let (at, e) = if k == 0 { (l.flash, l.flash_c) } else { (l.flash2, l.flash2_c) };
            k += 1;
            let to = at - s.p;
            let r2 = to.dot(to);
            c = c + s.color * e * (max(s.n.dot(to), 0.0) / ((r2 + 4.0) * (r2 + 1.0).sqrt()));
        }
    }
    if s.kind != VOID {
        let (a, t) = between(l, p, fl(x) + 0.5, fl(y) + 0.5, s.t);
        // Under rain clouds the air is gray and not blue.
        let k = luma(a);
        let a = mix3(a, v3(k * 0.96, k, k * 1.05), 0.75 * l.dull);
        c = c * t + a;
    }
    // Clouds, from the four nearest of their coarser points that see as far as this one does.
    let cw = (l.w + 1) >> 1;
    let (fx, fy) = ((fl(x) + 0.5) * 0.5 - 0.5, (fl(y) + 0.5) * 0.5 - 0.5);
    let (ix, iy) = (max(fx.floor(), 0.0), max(fy.floor(), 0.0));
    let (mut e, mut left, mut sum) = (ZERO, 0.0, 0.0);
    let (mut smoke, mut thick) = (ZERO, 0.0);
    let t = if s.kind == VOID { 90000.0 } else { s.t };
    let mut far = 60000.0;
    let mut k = 0u32;
    while k < 4 {
        let (ex, ey) = (min(ix + fl(k & 1), fl(cw - 1)), min(iy + fl(k >> 1), fl(((l.h + 1) >> 1) - 1)));
        let q = p.drift[(l.count & 1) as usize][(ey as i32 as u32 * cw + ex as i32 as u32) as usize];
        let (c, a) = get([q[0], q[1]]);
        let near = abs(gpu_log2(max(f32::from_bits(q[3]), 0.05) / max(t, 0.05)));
        let s = (max(1.0 - abs(fx - ex), 0.02) * max(1.0 - abs(fy - ey), 0.02)) / (0.02 + near);
        e = e + c * s;
        left += a * s;
        let (ex, ey) = (ex as i32 as u32, ey as i32 as u32);
        smoke = smoke + v3(gpu_glow(4, ex, ey), gpu_glow(5, ex, ey), gpu_glow(6, ex, ey)) * s;
        thick += gpu_glow(7, ex, ey) * s;
        sum += s;
        far = min(far, f32::from_bits(q[2]));
        k += 1;
    }
    let k = 1.0 / sum;
    left *= k;
    c = c * left + e * k;
    if l.night > 0.0 {
        let (a, clear) = smog(w, s.d, t);
        c = c * clear + a;
    }
    if left < 0.55 && far < t && t > 300.0 {
        // What moves here is the cloud, not what lies behind it.
        let (px, py) = before(l, s.d * far + l.step);
        p.move_[i] = gpu_half(clamp(px - fl(x) - 0.5 - l.jx, -4000.0, 4000.0), clamp(py - fl(y) - 0.5 - l.jy, -4000.0, 4000.0));
    }
    c = c * (1.0 - sat(thick * k)) + smoke * k;
    let a = gpu_glow(3, x, y);
    c = c * (1.0 - sat(a)) + v3(gpu_glow(0, x, y), gpu_glow(1, x, y), gpu_glow(2, x, y));
    if glass {
        let n = unfold2(g[1]);
        let k = 1.0 - sat(v.dot(n));
        let f0 = if l.mode & 4 != 0 { 0.035 } else { 0.10 };
        let f = f0 + (1.0 - f0) * k * k * k * k * k;
        let tint = if l.mode & 4 != 0 { v3(0.965, 0.975, 0.970) } else { v3(0.66, 0.68, 0.64) };
        // At night the lamps of the panel would fill the canopy, so its glass is coated.
        c = c * tint * (1.0 - f) + shine * (f * if l.mode & 4 != 0 { 1.0 - 0.85 * l.night } else { 1.0 });
        let hv = (v + l.sun).norm();
        let nh = sat(abs(n.dot(hv)));
        c = c + l.sunny * (gpu_pow(nh, 2600.0) * 26.0 * if l.mode & 4 != 0 { 0.12 } else { 1.0 });
    }
    p.color[i] = put(max3(c, ZERO), far);
}
/// The breath of the city at night: mist between its towers that takes on the colors of the signs. Gives its light
/// and what it lets through, along `d` for `far` metres.
#[inline(always)]
fn smog(w: &World, d: V3, far: f32) -> (V3, f32) {
    let l = &w.live;
    let real = w.land.chart.real;
    let o = l.cam.t - if real != 0 { ZERO } else { v3(1600.0, 0.0, 12000.0) };
    let a = max(d.x * d.x + d.z * d.z, 1e-6);
    let b = o.x * d.x + o.z * d.z;
    let q = b * b - a * (o.x * o.x + o.z * o.z - 5000.0 * 5000.0);
    if q <= 0.0 {
        return (ZERO, 1.0);
    }
    let q = q.sqrt();
    let (t0, t1) = (max((-b - q) / a, 0.0), min((-b + q) / a, far));
    if t1 <= t0 {
        return (ZERO, 1.0);
    }
    const H: f32 = 260.0;
    let (y0, y1) = (max(o.y + d.y * t0, 0.0), max(o.y + d.y * t1, 0.0));
    let (e0, e1) = (gpu_exp(-y0 / H), gpu_exp(-y1 / H));
    let long = if abs(y1 - y0) < 2.0 { e0 * (t1 - t0) } else { (e0 - e1) * H * (t1 - t0) / (y1 - y0) };
    // It thins out towards its rim, so that it never looks like a jar.
    let long = long * smooth(0.0, 0.75, q * q / (a * 25_000_000.0));
    let clear = gpu_exp(-long * (1.0 / 3400.0) * l.night);
    // Where most of it is: near the lower end.
    let m = if y0 < y1 { t0 + (t1 - t0) * 0.25 } else { t0 + (t1 - t0) * 0.75 };
    let m = min(m, t0 + 2200.0);
    let p = l.cam.t + d * m;
    let (n1, n2) = cloud::noise(w, p.x * (1.0 / 5200.0), 0.3, p.z * (1.0 / 5200.0));
    let hue = smooth(0.36, 0.64, n1 * 0.6 + n2 * 0.4);
    let c = mix3(v3(0.030, 0.085, 0.125), v3(0.130, 0.035, 0.115), hue);
    // Real towns have warm lamps, and small ones hardly any mist.
    let c = if real != 0 { v3(0.095, 0.062, 0.036) * min(real as i32 as f32 * (1.0 / 9000.0), 1.0) } else { c };
    (c * ((1.0 - clear) * l.night), clear)
}
#[inline(always)]
fn unfold2(q: u32) -> V3 {
    crate::mesh::unfold(q)
}

// ---------------------------------------------------------------- the camera
#[inline(always)]
fn tame(c: V3) -> V3 {
    c * (1.0 / (1.0 + luma(c)))
}
#[inline(always)]
fn wild(c: V3) -> V3 {
    c * (1.0 / max(1.0 - luma(c), 1e-3))
}
#[inline(always)]
fn split(c: V3) -> V3 {
    v3(c.x * 0.25 + c.y * 0.5 + c.z * 0.25, c.x * 0.5 - c.z * 0.5, -c.x * 0.25 + c.y * 0.5 - c.z * 0.25)
}
#[inline(always)]
fn join(c: V3) -> V3 {
    let t = c.x - c.z;
    v3(t + c.y, c.x + c.z, t - c.y)
}
/// A finished point, gathered over many pictures that each looked a little beside the last.
pub fn steady(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let (now, old) = ((l.count & 1) as usize, (l.count + 1 & 1) as usize);
    let (kx, ky) = (fl(l.w) / fl(l.ow), fl(l.h) / fl(l.oh));
    let (ux, uy) = ((fl(x) + 0.5) * kx, (fl(y) + 0.5) * ky);
    let (cx, cy) = ((ux - l.jx).floor() as i32, (uy - l.jy).floor() as i32);
    let ex = state_exposure(p);
    // The fewer points were followed, the closer one has to lie to count for a point of the picture.
    let sharp = 1.66 / (kx * kx);
    let (mut sum, mut total, mut mean, mut var, mut best) = (ZERO, 0.0, ZERO, ZERO, 1e9);
    let mut at = 0usize;
    let mut top = 0.0;
    let mut k = 0;
    while k < 9 {
        let gx = clamp_i(cx + k % 3 - 1, 0, l.w as i32 - 1);
        let gy = clamp_i(cy + k / 3 - 1, 0, l.h as i32 - 1);
        k += 1;
        let j = (gy as u32 * l.w + gx as u32) as usize;
        let c = split(tame(get(p.color[j]).0 * ex));
        let (dx, dy) = (gx as f32 + 0.5 + l.jx - ux, gy as f32 + 0.5 + l.jy - uy);
        let s = gpu_exp(-sharp * (dx * dx + dy * dy)) + 1e-4;
        sum = sum + c * s;
        total += s;
        top = max(top, s);
        mean = mean + c;
        var = var + c * c;
        let q = p.seen[j];
        let t = if q[3] & 15 == VOID { 1e8 } else { f32::from_bits(q[0]) };
        if t < best {
            (best, at) = (t, j);
        }
        if k == 1 && t >= best {
            at = j;
        }
    }
    let c = sum * (1.0 / total);
    let mean = mean * (1.0 / 9.0);
    let var = var * (1.0 / 9.0) - mean * mean;
    let dev = v3(max(var.x, 0.0).sqrt(), max(var.y, 0.0).sqrt(), max(var.z, 0.0).sqrt()) * 1.30 + v3(0.0015, 0.0010, 0.0010);
    let m = p.move_[at];
    let (mx, my) = (gpu_half_a(m), gpu_half_b(m));
    let (hx, hy) = ((ux + mx) / kx - 0.5, (uy + my) / ky - 0.5);
    let mut out = c;
    if l.mode & 1 == 0 && hx > 0.0 && hy > 0.0 && hx < fl(l.ow - 1) && hy < fl(l.oh - 1) {
        let (fx, fy) = (hx.floor(), hy.floor());
        let (a, b) = (hx - fx, hy - fy);
        let four = |t: f32| (t * (-0.5 + t * (1.0 - 0.5 * t)), 1.0 + t * t * (-2.5 + 1.5 * t), t * (0.5 + t * (2.0 - 1.5 * t)), t * t * (-0.5 + 0.5 * t));
        let (wx, wy) = (four(a), four(b));
        let pick = |q: (f32, f32, f32, f32), k: i32| if k == 0 { q.0 } else if k == 1 { q.1 } else if k == 2 { q.2 } else { q.3 };
        let mut h = ZERO;
        let mut k = 0;
        while k < 16 {
            let (i, j) = (k & 3, k >> 2);
            let gx = clamp_i(fx as i32 + i - 1, 0, l.ow as i32 - 1);
            let gy = clamp_i(fy as i32 + j - 1, 0, l.oh as i32 - 1);
            k += 1;
            let q = p.whole[old][(gy as u32 * l.ow + gx as u32) as usize];
            h = h + get(q).0 * (pick(wx, i) * pick(wy, j));
        }
        let h = split(h);
        // What the last pictures showed has to fit in with what is there now.
        let e = h - mean;
        let r = max(max(abs(e.x) / dev.x, abs(e.y) / dev.y), abs(e.z) / dev.z);
        let h = if r > 1.0 { mean + e * (1.0 / r) } else { h };
        let speed = (mx * mx + my * my).sqrt();
        let s = clamp(0.055 + 0.0022 * speed, 0.055, 0.16) * mix(0.20, 1.0, top * top);
        // What something nearer hid a moment ago has no past of its own, only that of what was before it.
        let (gx, gy) = (clamp((hx + 0.5) * kx, 0.0, fl(l.w - 1)), clamp((hy + 0.5) * ky, 0.0, fl(l.h - 1)));
        let near = f32::from_bits(p.was[old][(gy as i32 as u32 * l.w + gx as i32 as u32) as usize][0]);
        let s = if l.mode & 16 == 0 && near < best * 0.80 { 0.45 } else { s };
        out = mix3(h, c, s);
    }
    p.whole[now][(y * l.ow + x) as usize] = put(max3(join(out), ZERO), 1.0);
}
#[inline(always)]
fn clamp_i(x: i32, a: i32, b: i32) -> i32 {
    if x < a { a } else if x > b { b } else { x }
}
/// History is kept as the eye saw it when it was made, so that a flash does not flicker on.
#[inline(always)]
fn state_exposure(p: &Pix) -> f32 {
    p.state[1]
}

/// Size and place of a halo picture: `k` 0 is half as large as the finished one.
#[inline(always)]
fn level(l: &Live, k: u32) -> (u32, u32, u32) {
    let (mut at, mut i, mut w, mut h) = (0, 0, l.ow >> 1, l.oh >> 1);
    while i < k {
        at += w * h;
        (w, h) = (w >> 1, h >> 1);
        i += 1;
    }
    (w, h, at)
}
pub fn shrink(w: &World, p: &mut Pix, x: u32, y: u32, k: u32) {
    let l = &w.live;
    let (ww, hh, at) = level(l, k);
    if x >= ww || y >= hh {
        return;
    }
    let (sw, sh, from) = if k == 0 { (l.ow, l.oh, 0) } else { level(l, k - 1) };
    let mut c = ZERO;
    let mut n = 0;
    while n < 16 {
        let (i, j) = (n & 3, n >> 2);
        let s = (if i == 1 || i == 2 { 0.375 } else { 0.125 }) * if j == 1 || j == 2 { 0.375 } else { 0.125 };
        let gx = clamp_i(x as i32 * 2 + i - 1, 0, sw as i32 - 1) as u32;
        let gy = clamp_i(y as i32 * 2 + j - 1, 0, sh as i32 - 1) as u32;
        n += 1;
        let q = (gy * sw + gx) as usize;
        let e = if k == 0 { wild(get(p.whole[(l.count & 1) as usize][q]).0) } else { get(p.halo[from as usize + q]).0 };
        c = c + e * s;
    }
    p.halo[(at + y * ww + x) as usize] = put(c, 1.0);
}
pub fn spread(w: &World, p: &mut Pix, x: u32, y: u32, k: u32) {
    let l = &w.live;
    let (ww, hh, at) = level(l, k);
    if x >= ww || y >= hh {
        return;
    }
    let (sw, sh, from) = level(l, k + 1);
    let c = tent(p, (fl(x) + 0.5) * 0.5 - 0.5, (fl(y) + 0.5) * 0.5 - 0.5, sw, sh, from);
    let i = (at + y * ww + x) as usize;
    p.halo[i] = put(mix3(get(p.halo[i]).0, c, 0.62), 1.0);
}
#[inline(always)]
fn tent(p: &Pix, x: f32, y: f32, w: u32, h: u32, from: u32) -> V3 {
    let (i, j) = (clamp(x.floor(), 0.0, fl(w - 2)), clamp(y.floor(), 0.0, fl(h - 2)));
    let (u, v) = (sat(x - i), sat(y - j));
    let k = from + j as i32 as u32 * w + i as i32 as u32;
    let at = |k: u32| get(p.halo[k as usize]).0;
    mix3(mix3(at(k), at(k + 1), u), mix3(at(k + w), at(k + w + 1), u), v)
}
/// Sets the exposure as an eye would, from the middle of the picture more than from its edges.
pub fn meter(w: &World, p: &mut Pix, x: u32, y: u32) {
    if x + y > 0 {
        return;
    }
    let l = &w.live;
    let (ww, hh, at) = level(l, 4);
    let (mut sum, mut total) = (0.0, 0.0);
    let old = if p.state[1] > 0.0 { p.state[1] } else { 0.3 };
    let mut j = 0;
    while j < hh {
        let mut i = 0;
        while i < ww {
            let (u, v) = (fl(i) / fl(ww) * 2.0 - 1.0, fl(j) / fl(hh) * 2.0 - 1.0);
            let s = gpu_exp(-1.6 * (u * u + v * v)) * if l.mode & 4 != 0 && v > 0.1 { 0.35 } else { 1.0 };
            let c = luma(get(p.halo[(at + j * ww + i) as usize]).0) / old;
            sum += gpu_log2(clamp(c, 0.004, 60.0)) * s;
            total += s;
            i += 1;
        }
        j += 1;
    }
    let mean = gpu_exp2(sum / total);
    // Snow is to stay bright, and dusk dark.
    let want = clamp(0.315 / gpu_pow(mean, 0.86), 0.05, 3.2);
    let e = if l.mode & 1 != 0 || p.state[2] < 20.0 { want } else { old * gpu_pow(want / old, 1.0 - gpu_exp(-l.dt * 1.8)) };
    p.state[1] = e;
    p.state[2] += 1.0;
    // How much of the sun is to be seen: neither behind the aircraft, nor a mountain, nor a cloud.
    let mut free = 0.0;
    if l.sun_on > 0.5 && max(abs(l.sun_at[0]), abs(l.sun_at[1])) < 1.02 {
        let mut k = 0u32;
        while k < 16 {
            let (dx, dy) = ((fl(k & 3) - 1.5) * 0.0045, (fl(k >> 2) - 1.5) * 0.0045);
            let (x, y) = ((l.sun_at[0] + dx / l.wide) * 0.5 + 0.5, (l.sun_at[1] + dy / l.tall) * 0.5 + 0.5);
            k += 1;
            if x < 0.0 || y < 0.0 || x >= 1.0 || y >= 1.0 {
                continue;
            }
            let (i, j) = ((x * fl(l.w)) as i32 as u32, (y * fl(l.h)) as i32 as u32);
            if p.seen[(j * l.w + i) as usize][3] & 15 == VOID {
                let q = p.drift[(l.count & 1) as usize][((j >> 1) * ((l.w + 1) >> 1) + (i >> 1)) as usize];
                free += get([q[0], q[1]]).1 * (1.0 / 16.0);
            }
        }
    }
    p.state[4] = if l.mode & 1 != 0 { free } else { p.state[4] + (free - p.state[4]) * min(l.dt * 11.0, 1.0) };
}
/// The film: from light to numbers for a screen, after Hill's fit of the ACES curve.
#[inline(always)]
fn film(c: V3) -> V3 {
    let a = v3(c.x * 0.59719 + c.y * 0.35458 + c.z * 0.04823, c.x * 0.07600 + c.y * 0.90834 + c.z * 0.01566, c.x * 0.02840 + c.y * 0.13383 + c.z * 0.83777);
    let f = |x: f32| (x * (x + 0.0245786) - 0.000090537) / (x * (0.983729 * x + 0.4329510) + 0.238081);
    let b = v3(f(a.x), f(a.y), f(a.z));
    v3(b.x * 1.60475 - b.y * 0.53108 - b.z * 0.07367, -b.x * 0.10208 + b.y * 1.10813 - b.z * 0.00605, -b.x * 0.00327 - b.y * 0.07276 + b.z * 1.07602)
}
/// How far the hot air behind the engines bends the view at a point of the finished picture, in points.
#[inline(always)]
fn shimmer(w: &World, p: &Pix, x: u32, y: u32) -> (f32, f32) {
    let l = &w.live;
    if l.hot <= 0.02 {
        return (0.0, 0.0);
    }
    let (px, py) = ((fl(x) + 0.5) * fl(l.w) / fl(l.ow), (fl(y) + 0.5) * fl(l.h) / fl(l.oh));
    let d = ray(l, px, py);
    let a = l.hot_to;
    let b = d.dot(a);
    let (mut sx, mut sy) = (0.0, 0.0);
    let mut k = 0;
    while k < 2 {
        let at = l.hot_at[k as usize];
        k += 1;
        // Where the ray comes nearest to the middle of the jet.
        let (c, e) = (at.dot(d), at.dot(a));
        let s = clamp((b * c - e) / max(1.0 - b * b, 1e-3), 0.0, 34.0);
        let t = c + s * b;
        let o = d * t - at;
        let off = (o - a * s).len();
        let wide = 0.62 + s * 0.055;
        if t > 0.5 && off < wide * 1.4 {
            let q = p.seen[(py as i32 as u32 * l.w + px as i32 as u32) as usize];
            if q[3] & 15 == VOID || f32::from_bits(q[0]) > t {
                let (m, n) = cloud::noise(w, o.x * 0.045 + fl(k as u32) * 0.31, o.y * 0.045 + o.z * 0.012, s * 0.020 - l.time * 1.9);
                let k = l.hot * smooth(wide * 1.4, wide * 0.4, off) * smooth(0.0, 1.2, s) * gpu_exp(-s * 0.085) * 0.30 / (t * l.tall) * fl(l.oh) * 0.5;
                sx += (m - 0.45) * k;
                sy += (n - 0.70) * k;
            }
        }
    }
    (sx, sy)
}
/// Water on the glass before the eye, or on the lens: how far a drop bends the view there, in points of the finished
/// picture, and how much of a drop there is. A drop shows what is around it small and upside down.
#[inline(always)]
fn drops(w: &World, p: &Pix, x: u32, y: u32) -> (f32, f32, f32) {
    let l = &w.live;
    if l.rain <= 0.02 || l.snow > 0.5 {
        return (0.0, 0.0, 0.0);
    }
    let pit = l.mode & 4 != 0;
    let (px, py) = ((fl(x) + 0.5) * fl(l.w) / fl(l.ow), (fl(y) + 0.5) * fl(l.h) / fl(l.oh));
    let d = ray(l, px, py);
    let b = if pit { l.base.back(d) } else { ZERO };
    let (mut gx, mut gy) = (0.0, 0.0);
    // How large a cell is in points.
    let mut unit = 1.0;
    let k = if pit { 17.0 } else { 8.5 };
    if pit {
        if p.glass[(py as i32 as u32 * l.w + px as i32 as u32) as usize][0] == 0 || b.z > 0.3 {
            return (0.0, 0.0, 0.0);
        }
        let s = 1.0 / (1.0 - b.z);
        (gx, gy) = (b.x * s * k, b.y * s * k);
        unit = fl(l.oh) / (l.tall * k * 1.0);
    } else {
        (gx, gy) = ((px / fl(l.w) * 2.0 - 1.0) * l.wide / l.tall * k * 0.5, (py / fl(l.h) * 2.0 - 1.0) * k * 0.5);
        unit = fl(l.oh) / k;
    }
    let (mut sx, mut sy, mut much) = (0.0, 0.0, 0.0);
    let mut n = 0;
    while n < 2 {
        let e = if n == 0 { 1.0 } else { 2.3 };
        let (mut qx, mut qy) = (gx * e + fl(n) * 3.7, gy * e + fl(n) * 9.1);
        // On the canopy the wind drives them outwards from the nose, on the lens they creep down.
        let (cx, cy) = (qx.floor(), qy.floor());
        let h = hash2(cx as i32 + 311 * n as i32, cy as i32);
        let born = fract(unit_of(h) + l.time * (0.35 + 0.5 * unit_of(h >> 5)));
        let turn = hash2((h >> 3) as i32, (unit_of(h) + l.time * (0.35 + 0.5 * unit_of(h >> 5))).floor() as i32);
        n += 1;
        if unit_of(turn) > (if pit { 0.62 } else { 0.13 }) * l.rain {
            continue;
        }
        let r = (0.14 + 0.24 * unit_of(turn >> 4)) * smooth(0.0, 0.08, born) * smooth(1.0, 0.7, born);
        let (ox, oy) = (0.36 + 0.28 * unit_of(turn >> 7), 0.36 + 0.28 * unit_of(turn >> 11));
        (qx, qy) = (qx - cx - ox, qy - cy - oy);
        let mut across = qx;
        let mut along = qy;
        if pit {
            let g = max((gx * gx + gy * gy).sqrt(), 0.3);
            let (ux, uy) = (gx / g, gy / g);
            along = qx * ux + qy * uy;
            across = qx * uy - qy * ux;
            along *= 0.62;
        } else {
            along = qy * if qy < 0.0 { 0.7 } else { 1.0 };
        }
        let o = (across * across + along * along).sqrt() / max(r, 1e-3);
        if o < 1.0 {
            let m = smooth(1.0, 0.72, o);
            // Steeper towards the edge.
            let bend = (1.0 + 2.2 * o * o) * unit / e * 1.7;
            sx = -qx * bend;
            sy = -qy * bend * if pit { -1.0 } else { 1.0 };
            much = m;
        }
    }
    (sx, sy, much)
}
#[inline(always)]
fn unit_of(h: u32) -> f32 {
    (h & 1023) as i32 as f32 * (1.0 / 1023.0)
}
/// What a lens makes of the sun: a glow, a star, and pale rings on the other side of the middle.
#[inline(always)]
fn glare(l: &Live, u: f32, v: f32, free: f32) -> V3 {
    if l.sun_on < 0.5 || free < 0.004 {
        return ZERO;
    }
    let a = l.wide / l.tall;
    let (dx, dy) = ((u - l.sun_at[0]) * a, v - l.sun_at[1]);
    let r2 = dx * dx + dy * dy;
    let r = r2.sqrt() + 1e-4;
    let (cx, cy) = (dx / r, dy / r);
    // Six long rays and six short ones between them, by the cosine of three and six times the angle.
    let (c2, s2) = (cx * cx - cy * cy, 2.0 * cx * cy);
    let (c4, s4) = (c2 * c2 - s2 * s2, 2.0 * c2 * s2);
    let c6 = c4 * c2 - s4 * s2;
    let k = abs(c6);
    let ray = gpu_pow(k, 26.0 + 260.0 * r) * (0.030 / (r + 0.025)) * gpu_exp(-r * 3.4);
    let glow = 0.0055 / (r2 + 0.0035) + 0.055 * gpu_exp(-r * 2.6);
    let halo = smooth(0.030, 0.0, abs(r - 0.52)) * 0.020;
    let mut c = v3(1.0, 0.93, 0.80) * (glow + ray) + v3(1.0, 0.72, 0.48) * halo;
    let mut n = 0;
    while n < 4 {
        let (at, wide) = if n == 0 { (-0.42, 0.10) } else if n == 1 { (-0.80, 0.055) } else if n == 2 { (0.48, 0.035) } else { (-1.25, 0.20) };
        let (ex, ey) = (u * a - l.sun_at[0] * a * at, v - l.sun_at[1] * at);
        let e = (ex * ex + ey * ey).sqrt() / wide;
        let s = smooth(1.0, 0.86, e) * (0.35 + 0.65 * e * e) * 0.030;
        c = c + if n == 0 { v3(0.45, 1.0, 0.70) } else if n == 1 { v3(1.0, 0.62, 0.30) } else if n == 2 { v3(0.50, 0.70, 1.0) } else { v3(0.42, 0.52, 0.95) } * s;
        n += 1;
    }
    c * (free * smooth(-0.02, 0.10, l.sun.y))
}
/// How far what is seen at a point of the finished picture has moved since the last one, in points.
#[inline(always)]
fn moved(l: &Live, p: &Pix, x: f32, y: f32) -> (f32, f32) {
    let (kx, ky) = (fl(l.w) / fl(l.ow), fl(l.h) / fl(l.oh));
    let (i, j) = (clamp(x * kx, 0.0, fl(l.w) - 1.0) as i32 as u32, clamp(y * ky, 0.0, fl(l.h) - 1.0) as i32 as u32);
    let m = p.move_[(j * l.w + i) as usize];
    (gpu_half_a(m) / kx, gpu_half_b(m) / ky)
}
pub fn develop(w: &World, p: &mut Pix, x: u32, y: u32) {
    let l = &w.live;
    let now = (l.count & 1) as usize;
    let at = |x: i32, y: i32| get(p.whole[now][(clamp_i(y, 0, l.oh as i32 - 1) as u32 * l.ow + clamp_i(x, 0, l.ow as i32 - 1) as u32) as usize]).0;
    let (u, v) = ((fl(x) + 0.5) / fl(l.ow) * 2.0 - 1.0, (fl(y) + 0.5) / fl(l.oh) * 2.0 - 1.0);
    let (xi, yi) = (x as i32, y as i32);
    let e = at(xi, yi);
    // Brings back the crispness that gathering takes away.
    let (a, b, c, d) = (at(xi - 1, yi), at(xi + 1, yi), at(xi, yi - 1), at(xi, yi + 1));
    let (lo, hi) = (min3(min3(a, b), min3(c, min3(d, e))), max3(max3(a, b), max3(c, max3(d, e))));
    let s = e + (e * 4.0 - a - b - c - d) * (0.17 + 0.35 * max(0.85 - fl(l.w) / fl(l.ow), 0.0));
    let mut s = max3(min3(s, hi), lo);
    // What rushed by while the shutter was open is drawn out along its way. What stood still, like the player's own
    // aircraft, neither smears nor lends its color to what lies behind it.
    if l.blur > 0.0 && l.mode & 1 == 0 {
        let (mx, my) = moved(l, p, fl(x) + 0.5, fl(y) + 0.5);
        let long = (mx * mx + my * my).sqrt();
        if long > 2.5 {
            // Half of the time between two pictures, as long as they come sixty times a second.
            let open = 0.55 * l.blur * clamp(0.0167 / max(l.dt, 0.004), 0.3, 2.0);
            let most = fl(l.oh) * 0.045;
            let k = min(open, most / long);
            let (sx, sy) = (mx * k, my * k);
            let (r, _) = dice(x, y, l.count, 7);
            let n = if l.mode & 2 != 0 { 4 } else { 8 };
            let (mut sum, mut total) = (s, 1.0);
            let mut i = 0;
            while i < n {
                let t = (i as f32 + r) / n as f32 - 0.5;
                i += 1;
                let (ex, ey) = (fl(x) + 0.5 + sx * t, fl(y) + 0.5 + sy * t);
                if ex < 0.0 || ey < 0.0 || ex >= fl(l.ow) || ey >= fl(l.oh) {
                    continue;
                }
                let (qx, qy) = moved(l, p, ex, ey);
                let g = smooth(0.25, 0.70, (qx * qx + qy * qy).sqrt() / long);
                sum = sum + at(ex as i32, ey as i32) * g;
                total += g;
            }
            s = sum * (1.0 / total);
        }
    }
    let (sx, sy) = shimmer(w, p, x, y);
    let (dx, dy, much) = drops(w, p, x, y);
    if abs(sx) + abs(sy) > 0.05 || much > 0.0 {
        let drop = much > 0.0;
        let (fx, fy) = (fl(x) + if drop { dx } else { sx }, fl(y) + if drop { dy } else { sy });
        let (ix, iy) = (fx.floor(), fy.floor());
        let (i, j) = (ix as i32, iy as i32);
        let e = mix3(mix3(at(i, j), at(i + 1, j), fx - ix), mix3(at(i, j + 1), at(i + 1, j + 1), fx - ix), fy - iy);
        s = if drop { mix3(s, e * 0.96 + v3(0.010, 0.012, 0.014), much * 0.90) } else { e };
    }
    let mut c = wild(s);
    let (hw, hh, h0) = level(l, 0);
    let halo = tent(p, (fl(x) + 0.5) * 0.5 - 0.5, (fl(y) + 0.5) * 0.5 - 0.5, hw, hh, h0);
    c = mix3(c, halo, 0.055 + 0.10 * l.red);
    let r = u * u + v * v;
    c = c * (1.0 - 0.20 * r * smooth(0.0, 1.6, r)) * (gpu_exp2(l.bias) * 1.12);
    // Too much load drains color first and then sight, from the edges inwards.
    let g = l.gray;
    let k = luma(c);
    c = mix3(c, v3(k, k, k), sat(g * 1.6));
    c = c * (1.0 - sat((g - 0.35) * 1.9) * smooth(1.25 - g * 1.25, 1.9 - g * 1.1, r + 0.25));
    c = mix3(c, v3(k * 0.9 + 0.05, k * 0.05, k * 0.04), l.red * 0.8);
    if l.grade == 1 {
        // The camera in the nose of a missile sees in shades of gray, with lines.
        let q = k * 1.25 * (0.93 + 0.07 * gpu_sin(fl(y) * 2.1));
        c = v3(q * 0.93, q, q * 0.95);
    }
    // Under a clear sky colors are full, and lights stand out hard from shadows.
    let hard = (1.0 - l.dull) * (1.0 - l.night) * (1.0 - l.indoors);
    let k = luma(c);
    let c = max3(mix3(v3(k, k, k), c, 1.0 + 0.12 * hard), ZERO);
    let c = c * mix(1.0, gpu_pow(max(luma(c), 1e-4) * (1.0 / 0.20), 0.10), hard);
    let c = c + glare(l, u, v, p.state[4]) * (1.0 - 0.6 * g);
    let c = film(c * 0.92);
    let n = hash2((x + l.count * 101) as i32, y as i32);
    let grain = ((n & 1023) as i32 as f32 * (1.0 / 1023.0) - 0.5) * if l.grade == 1 { 0.055 } else { 0.014 };
    let q = |v: f32| gpu_pow(sat(v), 1.0 / 2.2) + grain;
    let f = 1.0 - l.fade;
    p.show[(y * l.ow + x) as usize] = pack(v3(q(c.x), q(c.y), q(c.z)) * f);
}
/// A point of the screen, which may be larger than the picture.
pub fn show(w: &World, p: &Pix, x: f32, y: f32) -> u32 {
    let l = &w.live;
    let (x, y) = (clamp(x - 0.5, 0.0, fl(l.ow) - 1.001), clamp(y - 0.5, 0.0, fl(l.oh) - 1.001));
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let k = j as i32 as u32 * l.ow + i as i32 as u32;
    let r = if u + v < 0.004 { 0 } else { 1 };
    let at = |k: u32| unpack(p.show[k as usize]);
    pack(mix3(mix3(at(k), at(k + r), u), mix3(at(k + l.ow * r), at(k + l.ow * r + r), u), v))
}

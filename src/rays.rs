//! Follows a ray through the things of the world and their triangles.

use crate::frame::*;
use crate::gpu::*;
use crate::math::*;
use crate::mesh::*;

/// What a ray met: how far away, where on which triangle, and which thing. Glass on the way is told apart.
#[derive(Clone, Copy)]
pub struct Hit {
    pub t: f32,
    pub u: f32,
    pub v: f32,
    pub tri: u32,
    pub id: u32,
    pub gt: f32,
    pub gtri: u32,
    pub gid: u32,
    pub gu: f32,
    pub gv: f32,
}

#[inline(always)]
pub fn enter(lo: V3, hi: V3, o: V3, inv: V3, t: f32) -> f32 {
    let (ax, bx) = ((lo.x - o.x) * inv.x, (hi.x - o.x) * inv.x);
    let (ay, by) = ((lo.y - o.y) * inv.y, (hi.y - o.y) * inv.y);
    let (az, bz) = ((lo.z - o.z) * inv.z, (hi.z - o.z) * inv.z);
    let near = max(max(min(ax, bx), min(ay, by)), max(min(az, bz), 0.0));
    let far = min(min(max(ax, bx), max(ay, by)), min(max(az, bz), t));
    if near <= far { near } else { 1e30 }
}
#[inline(always)]
pub fn over(d: V3) -> V3 {
    let q = |x: f32| 1.0 / if abs(x) < 1e-9 { if x < 0.0 { -1e-9 } else { 1e-9 } } else { x };
    v3(q(d.x), q(d.y), q(d.z))
}

/// Follows a ray from `o` along `d` to the nearest thing, or with `any` to whatever is in the way. Things with
/// one of the flags in `skip` are passed through. There is one stack: a mark on it tells where a thing ends.
#[inline(always)]
pub fn walk(shapes: &Shapes, live: &Live, o: V3, d: V3, far: f32, any: bool, skip: u32) -> Hit {
    let mut hit = Hit { t: far, u: 0.0, v: 0.0, tri: 0, id: NONE, gt: 1e30, gtri: 0, gid: NONE, gu: 0.0, gv: 0.0 };
    let (bo, bd) = (live.base.back(o), live.base.back(d));
    let (mut ro, mut rd, mut inv) = (bo, bd, over(bd));
    let world = inv;
    let mut top = 0u32;
    let mut floor = 0u32;
    let mut inside = false;
    let mut thing = 0u32;
    let mut at = 0u32;
    let mut steps = 0;
    loop {
        steps += 1;
        if steps > 600 {
            break;
        }
        if at & LEAF == 0 {
            let n = if inside { &shapes.nodes[at as usize] } else { &live.nodes[at as usize] };
            let (a, b) = (enter(n.lo0, n.hi0, ro, inv, hit.t), enter(n.lo1, n.hi1, ro, inv, hit.t));
            if a < 1e30 || b < 1e30 {
                if a < 1e30 && b < 1e30 {
                    let first = a <= b;
                    gpu_push(top, if first { n.in1 } else { n.in0 });
                    top += 1;
                    at = if first { n.in0 } else { n.in1 };
                } else {
                    at = if a < 1e30 { n.in0 } else { n.in1 };
                }
                continue;
            }
        } else if !inside {
            let first = at & 0x3ffffff;
            let q = &live.things[first as usize];
            if q.flags & skip == 0 {
                let (rx, ry, rz) = (v3(q.rx[0], q.rx[1], q.rx[2]), v3(q.ry[0], q.ry[1], q.ry[2]), v3(q.rz[0], q.rz[1], q.rz[2]));
                ro = v3(rx.dot(o) + q.rx[3], ry.dot(o) + q.ry[3], rz.dot(o) + q.rz[3]);
                rd = v3(rx.dot(d), ry.dot(d), rz.dot(d));
                inv = over(rd);
                thing = first;
                floor = top;
                at = q.root;
                inside = true;
                continue;
            }
        } else {
            let (first, n) = (at & 0x3ffffff, at >> 26 & 31);
            for k in first..first + n {
                let t = &shapes.tris[k as usize];
                let q = rd.cross(t.f);
                let det = t.e.dot(q);
                if abs(det) < 1e-14 {
                    continue;
                }
                let k1 = 1.0 / det;
                let s = ro - t.p;
                let u = s.dot(q) * k1;
                let r = s.cross(t.e);
                let v = rd.dot(r) * k1;
                let z = t.f.dot(r) * k1;
                if u < 0.0 || v < 0.0 || u + v > 1.0 || z <= 0.0 || z >= hit.t {
                    continue;
                }
                if t.mat == mat::GLASS || t.mat == mat::HUD {
                    if !any && z < hit.gt {
                        (hit.gt, hit.gtri, hit.gid, hit.gu, hit.gv) = (z, k, thing, u, v);
                    }
                    continue;
                }
                if t.mat == mat::LEAF {
                    // Bunches of leaves with gaps between them, more of those where the crown turns away.
                    let q = (ro + rd * z) * 2.3;
                    let (i, j, l) = (q.x.floor(), q.y.floor(), q.z.floor());
                    let h = hash2(i as i32 ^ (l as i32) << 8, j as i32);
                    let c = v3(q.x - i - 0.32 - (h & 255) as i32 as f32 * 0.0014, q.y - j - 0.32 - (h >> 8 & 255) as i32 as f32 * 0.0014, q.z - l - 0.32 - (h >> 16 & 255) as i32 as f32 * 0.0014);
                    let m = t.e.cross(t.f);
                    let face = det * det / (m.dot(m) * rd.dot(rd));
                    if c.dot(c) > 0.07 + 0.25 * min(face * 1.8, 1.0) {
                        continue;
                    }
                }
                (hit.t, hit.u, hit.v, hit.tri, hit.id) = (z, u, v, k, thing);
            }
            if any && hit.id != NONE {
                break;
            }
        }
        if inside && top == floor {
            inside = false;
            (ro, rd, inv) = (bo, bd, world);
        }
        if top == 0 {
            break;
        }
        top -= 1;
        at = gpu_pop(top);
    }
    hit
}

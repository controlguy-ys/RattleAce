//! Shapes: triangles gathered from surfaces, boxes, turned parts and plates, each mesh with a tree of boxes
//! over it for rays.

use crate::gpu::*;
use crate::math::*;

pub const MAX_TRIS: usize = 1_180_000;
pub const MAX_NODES: usize = 390_000;
pub const MAX_MESHES: usize = 328;
pub const SOUP: usize = 200_000;
pub const LEAF: u32 = 0x8000_0000;
pub const NONE: u32 = 0xffff_ffff;

/// What a surface is made of.
pub mod mat {
    pub const PAINT: u32 = 0;
    pub const METAL: u32 = 1;
    pub const GLASS: u32 = 2;
    pub const RUBBER: u32 = 3;
    pub const PLASTIC: u32 = 4;
    /// Printed from the picture of the cockpit.
    pub const LABEL: u32 = 5;
    pub const SCREEN: u32 = 6;
    pub const LAMP: u32 = 7;
    pub const CLOTH: u32 = 8;
    pub const STONE: u32 = 9;
    pub const HOUSE: u32 = 10;
    pub const ROAD: u32 = 11;
    /// The inside of a jet pipe, which glows with the burner.
    pub const PIPE: u32 = 12;
    pub const MIRROR: u32 = 13;
    pub const HULL: u32 = 14;
    /// The glass that the head-up display shines on.
    pub const HUD: u32 = 15;
    pub const SKIN2: u32 = 16;
    /// Walls all of glass.
    pub const TOWER: u32 = 17;
    /// Signs and screens that shine.
    pub const SIGN: u32 = 18;
    /// The ground between the houses of the city.
    pub const STREET: u32 = 19;
    /// The lake in the mountains.
    pub const WATER: u32 = 20;
    /// The paint of the enemy's leaders.
    pub const SKIN3: u32 = 21;
    /// Those of friends who fly other types.
    pub const SKIN4: u32 = 22;
    /// Riveted plates of ships and trains, and the skin of great aircraft.
    pub const STEEL: u32 = 29;
    pub const ALLOY: u32 = 30;
    /// Leaves and needles, with gaps between them that rays go through.
    pub const LEAF: u32 = 31;
    /// Steel and stone of great bridges and towers, which stand in light at night.
    pub const WORK: u32 = 32;
    /// Whose paint goes with each kind of aircraft that is in the air.
    pub const SKINS: [u32; 10] = [PAINT, SKIN2, SKIN3, SKIN4, 23, 24, 25, 26, 27, 28];
}

#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Node {
    pub lo0: V3,
    pub in0: u32,
    pub hi0: V3,
    pub pad0: u32,
    pub lo1: V3,
    pub in1: u32,
    pub hi1: V3,
    pub pad1: u32,
}
/// A corner and the two edges from it.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Tri {
    pub p: V3,
    pub mat: u32,
    pub e: V3,
    pub pad: u32,
    pub f: V3,
    pub pad2: u32,
}
/// Normals and picture places of the corners, and the color.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Face {
    pub n: [u32; 3],
    pub color: u32,
    pub uv: [u32; 3],
    pub mat: u32,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Corner {
    pub p: V3,
    pub n: V3,
    pub u: f32,
    pub v: f32,
}
#[inline(always)]
pub fn corner(p: V3, n: V3, u: f32, v: f32) -> Corner {
    Corner { p, n, u, v }
}

#[repr(C, align(16))]
pub struct Shapes {
    pub nodes: [Node; MAX_NODES],
    pub tris: [Tri; MAX_TRIS],
    pub faces: [Face; MAX_TRIS],
}
/// What only the processor needs of the shapes, and room to make them in.
#[repr(C)]
pub struct Bench {
    pub root: [u32; MAX_MESHES],
    /// The first triangle of each, and how many it has.
    pub first: [u32; MAX_MESHES],
    pub tris: [u32; MAX_MESHES],
    pub lo: [V3; MAX_MESHES],
    pub hi: [V3; MAX_MESHES],
    pub nnodes: usize,
    pub ntris: usize,
    pub nmesh: usize,
    /// How much there was when all that is the same on every island was done, and when the island was.
    pub marks: [(usize, usize); 2],
    pub soup: [[Corner; 3]; SOUP],
    pub ink: [[u32; 2]; SOUP],
    pub n: usize,
    /// What the next triangles are made of, and where they go.
    pub mat: u32,
    pub color: u32,
    pub m: M34,
    /// Also adds every triangle mirrored in x.
    pub twin: bool,
    pub sort: Sorter,
}

#[repr(C)]
pub struct Sorter {
    pub lo: [V3; SOUP],
    pub hi: [V3; SOUP],
    pub order: [u32; SOUP],
    pub other: [u32; SOUP],
    pub todo: [[u32; 4]; 256],
}
const FAR3: V3 = V3 { x: 1e9, y: 1e9, z: 1e9 };
fn area(lo: V3, hi: V3) -> f32 {
    let d = hi - lo;
    if d.x < 0.0 { 0.0 } else { d.x * d.y + d.y * d.z + d.z * d.x }
}
fn axis_of(p: V3, k: usize) -> f32 {
    if k == 0 { p.x } else if k == 1 { p.y } else { p.z }
}
const BINS: usize = 12;

impl Sorter {
    pub fn bounds(&self, first: usize, n: usize) -> (V3, V3) {
        let (mut lo, mut hi) = (FAR3, -FAR3);
        for k in &self.order[first..first + n] {
            lo = min3(lo, self.lo[*k as usize]);
            hi = max3(hi, self.hi[*k as usize]);
        }
        (lo, hi)
    }
    /// Splits a stretch of the order in two where rays will have the least to test.
    fn split(&mut self, first: usize, n: usize) -> usize {
        let (mut lo, mut hi) = (FAR3, -FAR3);
        for k in &self.order[first..first + n] {
            let c = (self.lo[*k as usize] + self.hi[*k as usize]) * 0.5;
            lo = min3(lo, c);
            hi = max3(hi, c);
        }
        let mut best = (1e30, 0, 0);
        for axis in 0..3 {
            let (a, b) = (axis_of(lo, axis), axis_of(hi, axis));
            if b - a < 1e-6 {
                continue;
            }
            let k = BINS as f32 * 0.9999 / (b - a);
            let mut bins = [(FAR3, -FAR3, 0u32); BINS];
            for q in &self.order[first..first + n] {
                let (l, h) = (self.lo[*q as usize], self.hi[*q as usize]);
                let i = ((axis_of(l + h, axis) * 0.5 - a) * k) as i32 as usize;
                let e = &mut bins[i.min(BINS - 1)];
                *e = (min3(e.0, l), max3(e.1, h), e.2 + 1);
            }
            let mut right = [0.0f32; BINS];
            let (mut l, mut h, mut c) = (FAR3, -FAR3, 0);
            for i in (1..BINS).rev() {
                l = min3(l, bins[i].0);
                h = max3(h, bins[i].1);
                c += bins[i].2;
                right[i] = area(l, h) * c as f32;
            }
            let (mut l, mut h, mut c) = (FAR3, -FAR3, 0);
            for i in 0..BINS - 1 {
                l = min3(l, bins[i].0);
                h = max3(h, bins[i].1);
                c += bins[i].2;
                if c == 0 || c == n as u32 {
                    continue;
                }
                let cost = area(l, h) * c as f32 + right[i + 1];
                if cost < best.0 {
                    best = (cost, axis, i + 1);
                }
            }
        }
        if best.0 >= 1e30 {
            return n / 2;
        }
        let (a, b) = (axis_of(lo, best.1), axis_of(hi, best.1));
        let k = BINS as f32 * 0.9999 / (b - a);
        let (mut i, mut j) = (0, 0);
        for q in first..first + n {
            let v = self.order[q];
            let c = ((axis_of(self.lo[v as usize] + self.hi[v as usize], best.1) * 0.5 - a) * k) as i32 as usize;
            if c.min(BINS - 1) < best.2 {
                self.order[first + i] = v;
                i += 1;
            } else {
                self.other[j] = v;
                j += 1;
            }
        }
        for q in 0..j {
            self.order[first + i + q] = self.other[q];
        }
        i
    }
    /// Makes a tree over `order[..n]`. Leaves hold up to `most`, counted from `base`. Gives its root.
    pub fn tree(&mut self, nodes: &mut [Node], used: &mut usize, n: usize, most: usize, base: u32) -> u32 {
        let leaf = |first: usize, n: usize| LEAF | (n as u32) << 26 | (base + first as u32);
        let root = *used as u32;
        *used += 1;
        // An empty side is a point so far away that no ray gets there.
        let blank = Node { lo0: FAR3, in0: NONE, hi0: FAR3, pad0: 0, lo1: FAR3, in1: NONE, hi1: FAR3, pad1: 0 };
        nodes[root as usize] = blank;
        if n <= most {
            if n > 0 {
                let (lo, hi) = self.bounds(0, n);
                nodes[root as usize] = Node { lo0: lo, hi0: hi, in0: leaf(0, n), ..blank };
            }
            return root;
        }
        self.todo[0] = [0, n as u32, root, 0];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let [first, n, node, _] = self.todo[top];
            let (first, n) = (first as usize, n as usize);
            let left = self.split(first, n);
            for (side, at, count) in [(0, first, left), (1, first + left, n - left)] {
                let (lo, hi) = self.bounds(at, count);
                let inside = if count <= most {
                    leaf(at, count)
                } else {
                    let k = *used;
                    *used += 1;
                    nodes[k] = blank;
                    self.todo[top] = [at as u32, count as u32, k as u32, 0];
                    top += 1;
                    k as u32
                };
                let q = &mut nodes[node as usize];
                if side == 0 {
                    (q.lo0, q.hi0, q.in0) = (lo, hi, inside);
                } else {
                    (q.lo1, q.hi1, q.in1) = (lo, hi, inside);
                }
            }
        }
        root
    }
}

/// A direction in 32 bits, and back.
#[inline(always)]
pub fn fold(n: V3) -> u32 {
    let k = 1.0 / (abs(n.x) + abs(n.y) + abs(n.z) + 1e-9);
    let (mut x, mut z) = (n.x * k, n.z * k);
    if n.y < 0.0 {
        let (a, b) = ((1.0 - abs(z)) * if x < 0.0 { -1.0 } else { 1.0 }, (1.0 - abs(x)) * if z < 0.0 { -1.0 } else { 1.0 });
        (x, z) = (a, b);
    }
    ((x * 0.5 + 0.5) * 65535.0 + 0.5) as i32 as u32 | (((z * 0.5 + 0.5) * 65535.0 + 0.5) as i32 as u32) << 16
}
#[inline(always)]
pub fn unfold(q: u32) -> V3 {
    let x = (q & 0xffff) as i32 as f32 * (2.0 / 65535.0) - 1.0;
    let z = (q >> 16) as i32 as f32 * (2.0 / 65535.0) - 1.0;
    let y = 1.0 - abs(x) - abs(z);
    let t = max(-y, 0.0);
    v3(x + if x >= 0.0 { -t } else { t }, y, z + if z >= 0.0 { -t } else { t }).norm()
}

impl Bench {
    pub fn begin(&mut self) {
        self.n = 0;
        self.m = IDENT;
        self.twin = false;
        self.mat = mat::PAINT;
        self.color = 0x808080;
    }
    pub fn ink(&mut self, m: u32, color: u32) {
        self.mat = m;
        self.color = hex(color);
    }
    pub fn at(&mut self, m: M34) {
        self.m = m;
    }
    /// Makes everything of this mesh so many times as large.
    pub fn grow(&mut self, k: f32) {
        for t in self.soup[..self.n].iter_mut() {
            for c in t.iter_mut() {
                c.p = c.p * k;
            }
        }
    }
    pub fn tri(&mut self, a: Corner, b: Corner, c: Corner) {
        let m = self.m;
        for side in 0..1 + self.twin as usize {
            if self.n >= SOUP {
                return;
            }
            let go = |q: Corner| {
                let (mut p, mut n) = (m.point(q.p), m.dir(q.n).norm());
                if side == 1 {
                    p.x = -p.x;
                    n.x = -n.x;
                }
                Corner { p, n, u: q.u, v: q.v }
            };
            let t = [go(a), go(b), go(c)];
            if (t[1].p - t[0].p).cross(t[2].p - t[0].p).len() < 1e-9 {
                continue;
            }
            self.soup[self.n] = t;
            self.ink[self.n] = [self.color, self.mat];
            self.n += 1;
        }
    }
    pub fn quad(&mut self, a: Corner, b: Corner, c: Corner, d: Corner) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }
    /// A flat four-sided face through points in order.
    pub fn flat(&mut self, a: V3, b: V3, c: V3, d: V3) {
        let n = (b - a).cross(d - a).norm();
        self.quad(corner(a, n, 0.0, 0.0), corner(b, n, 1.0, 0.0), corner(c, n, 1.0, 1.0), corner(d, n, 0.0, 1.0));
    }
    /// The same with places in a picture: `at` holds left, top, right and bottom.
    pub fn card(&mut self, a: V3, b: V3, c: V3, d: V3, at: [f32; 4]) {
        let n = (b - a).cross(d - a).norm();
        self.quad(corner(a, n, at[0], at[3]), corner(b, n, at[2], at[3]), corner(c, n, at[2], at[1]), corner(d, n, at[0], at[1]));
    }
    /// A smooth surface over a grid of points. `f` gives a point for whole steps, also one beyond the edges.
    pub fn sheet(&mut self, nu: i32, nv: i32, flip: bool, f: impl Fn(i32, i32) -> V3, uv: impl Fn(V3) -> (f32, f32)) {
        let at = |i: i32, j: i32| {
            let p = f(i, j);
            let (a, b) = (f(i + 1, j) - f(i - 1, j), f(i, j + 1) - f(i, j - 1));
            let mut n = a.cross(b);
            if n.dot(n) < 1e-16 {
                n = (f(i + 1, j + 1) - f(i - 1, j - 1)).cross(f(i - 1, j + 1) - f(i + 1, j - 1));
            }
            let n = n.norm();
            let (u, v) = uv(p);
            corner(p, if flip { -n } else { n }, u, v)
        };
        for i in 0..nu {
            for j in 0..nv {
                self.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            }
        }
    }
    /// A box with cut edges.
    pub fn block(&mut self, c: V3, h: V3, cut: f32) {
        let k = min(cut, min(h.x, min(h.y, h.z)) * 0.98);
        let i = h - v3(k, k, k);
        let ax = [v3(1.0, 0.0, 0.0), UP, v3(0.0, 0.0, 1.0)];
        for a in 0..3 {
            for s in [-1.0f32, 1.0] {
                let (n, u, v) = (ax[a] * s, ax[(a + 1) % 3], ax[(a + 2) % 3]);
                let (o, hu, hv) = (c + n * axis_of(h, a), axis_of(i, (a + 1) % 3), axis_of(i, (a + 2) % 3));
                let q = |x: f32, y: f32| corner(o + u * (hu * x) + v * (hv * y), n, x * 0.5 + 0.5, y * 0.5 + 0.5);
                self.quad(q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0));
            }
        }
        if k < 1e-5 {
            return;
        }
        for a in 0..3 {
            let (w, u, v) = (ax[a], ax[(a + 1) % 3], ax[(a + 2) % 3]);
            let (hw, iu, iv) = (axis_of(i, a), axis_of(i, (a + 1) % 3), axis_of(i, (a + 2) % 3));
            for su in [-1.0f32, 1.0] {
                for sv in [-1.0f32, 1.0] {
                    let e = c + u * (iu * su) + v * (iv * sv);
                    let (p, q) = (e + u * (k * su), e + v * (k * sv));
                    let (nu, nv) = (u * su, v * sv);
                    self.quad(corner(p - w * hw, nu, 0.0, 0.0), corner(p + w * hw, nu, 1.0, 0.0), corner(q + w * hw, nv, 1.0, 1.0), corner(q - w * hw, nv, 0.0, 1.0));
                    if a == 0 {
                        for sw in [-1.0f32, 1.0] {
                            let g = e + w * (hw * sw);
                            self.tri(corner(g + u * (k * su), nu, 0.0, 0.0), corner(g + v * (k * sv), nv, 1.0, 0.0), corner(g + w * (k * sw), w * sw, 0.0, 1.0));
                        }
                    }
                }
            }
        }
    }
    /// A shape turned on a lathe about z. `r` lists radius and place along z.
    pub fn lathe(&mut self, r: &[(f32, f32)], sides: i32, hard: bool) {
        for k in 0..r.len() - 1 {
            let (a, b) = (r[k], r[k + 1]);
            if abs(a.0 - b.0) + abs(a.1 - b.1) < 1e-6 {
                continue;
            }
            let slope = |a: (f32, f32), b: (f32, f32)| {
                let l = ((b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1)).sqrt() + 1e-9;
                ((b.1 - a.1) / l, -(b.0 - a.0) / l)
            };
            let own = slope(a, b);
            let near = |o: (f32, f32)| {
                let d = own.0 * o.0 + own.1 * o.1;
                if hard || d < 0.6 { own } else { ((own.0 + o.0) * 0.5, (own.1 + o.1) * 0.5) }
            };
            let na = if k > 0 { near(slope(r[k - 1], a)) } else { own };
            let nb = if k + 2 < r.len() { near(slope(b, r[k + 2])) } else { own };
            for i in 0..sides {
                let g = |i: i32, q: (f32, f32), n: (f32, f32), v: f32| {
                    let t = TAU * i as f32 / sides as f32;
                    let (s, c) = (sin(t), cos(t));
                    corner(v3(c * q.0, s * q.0, q.1), v3(c * n.0, s * n.0, n.1), i as f32 / sides as f32, v)
                };
                self.quad(g(i, a, na, 0.0), g(i + 1, a, na, 0.0), g(i + 1, b, nb, 1.0), g(i, b, nb, 1.0));
            }
        }
    }
    /// A rod from one point to another.
    pub fn rod(&mut self, a: V3, b: V3, ra: f32, rb: f32, sides: i32) {
        let old = self.m;
        let l = (b - a).len();
        let d = (b - a) * (1.0 / l);
        let side = if abs(d.y) > 0.9 { v3(1.0, 0.0, 0.0) } else { UP };
        let mut m = M34::facing(-d, side);
        m.t = a;
        self.m = old.then(&m);
        self.lathe(&[(0.0, 0.0), (ra, 0.0), (rb, l), (0.0, l)], sides, false);
        self.m = old;
    }
    /// A tube through points, with a radius for each.
    pub fn tube(&mut self, p: &[(V3, f32)], sides: i32) {
        let n = p.len() as i32;
        let way = |i: i32| (p[(i + 1).min(n - 1) as usize].0 - p[(i - 1).max(0) as usize].0).norm();
        // Sides are counted from the axis that the tube runs along the least, so that it never twists.
        let mut along = ZERO;
        for k in 0..n {
            let d = way(k);
            along = along + v3(abs(d.x), abs(d.y), abs(d.z));
        }
        let side = if along.x <= along.y && along.x <= along.z { v3(1.0, 0.0, 0.0) } else if along.y <= along.z { UP } else { v3(0.0, 0.0, 1.0) };
        let ring = |i: i32, j: i32| {
            let k = i.clamp(0, n - 1);
            let d = way(k);
            let u = side.cross(d).norm();
            let v = d.cross(u);
            let t = TAU * j as f32 / sides as f32;
            p[k as usize].0 + (u * cos(t) + v * sin(t)) * p[k as usize].1 + d * (i - k) as f32 * 0.01
        };
        self.sheet(n - 1, sides, false, ring, |_| (0.0, 0.0));
        for e in [0, n - 1] {
            let c = p[e as usize].0;
            let d = way(e) * if e == 0 { -1.0 } else { 1.0 };
            for j in 0..sides {
                self.tri(corner(c, d, 0.0, 0.0), corner(ring(e, j), d, 0.0, 0.0), corner(ring(e, j + 1), d, 0.0, 0.0));
            }
        }
    }
    /// A ball, stretched by `r`.
    pub fn ball(&mut self, c: V3, r: V3, n: i32) {
        let g = |i: i32, j: i32| {
            let (a, b) = (PI * clamp(i as f32 / n as f32, 0.002, 0.998), TAU * j as f32 / (n * 2) as f32);
            c + v3(sin(a) * cos(b) * r.x, cos(a) * r.y, sin(a) * sin(b) * r.z)
        };
        self.sheet(n, n * 2, true, g, |_| (0.0, 0.0));
    }
    /// A plate with the outline `o` in the plane of `u` and `v`, `h` thick to each side of `c`, with cut edges.
    pub fn plate(&mut self, c: V3, u: V3, v: V3, o: &[(f32, f32)], h: f32, cut: f32) {
        let w = u.cross(v).norm();
        let n = o.len();
        let mut mid = (0.0, 0.0);
        for q in o {
            mid = (mid.0 + q.0 / n as f32, mid.1 + q.1 / n as f32);
        }
        let p = |k: usize, inset: f32, z: f32| {
            let q = o[k % n];
            let (dx, dy) = (mid.0 - q.0, mid.1 - q.1);
            let l = (dx * dx + dy * dy).sqrt() + 1e-9;
            c + u * (q.0 + dx / l * inset) + v * (q.1 + dy / l * inset) + w * z
        };
        for k in 0..n {
            let a = p(k + 1, 0.0, 0.0) - p(k, 0.0, 0.0);
            let mut out = a.cross(w).norm();
            if out.dot(c + u * mid.0 + v * mid.1 - p(k, 0.0, 0.0)) > 0.0 {
                out = -out;
            }
            for s in [-1.0f32, 1.0] {
                let f = w * s;
                let m = c + u * mid.0 + v * mid.1 + w * (h * s);
                let uv = |k: usize| (o[k % n].0, o[k % n].1);
                let (a, b) = (uv(k), uv(k + 1));
                self.tri(corner(m, f, mid.0, mid.1), corner(p(k, cut, h * s), f, a.0, a.1), corner(p(k + 1, cut, h * s), f, b.0, b.1));
                self.quad(corner(p(k, cut, h * s), f, 0.0, 0.0), corner(p(k + 1, cut, h * s), f, 1.0, 0.0), corner(p(k + 1, 0.0, (h - cut) * s), out, 1.0, 1.0), corner(p(k, 0.0, (h - cut) * s), out, 0.0, 1.0));
            }
            let g = h - cut;
            self.quad(corner(p(k, 0.0, -g), out, 0.0, 0.0), corner(p(k + 1, 0.0, -g), out, 1.0, 0.0), corner(p(k + 1, 0.0, g), out, 1.0, 1.0), corner(p(k, 0.0, g), out, 0.0, 1.0));
        }
    }
    /// Ends a mesh: sorts its triangles into a tree. Gives its number.
    pub fn finish(&mut self, s: &mut Shapes, id: usize) {
        let n = self.n.min(MAX_TRIS - self.ntris);
        for k in 0..n {
            let t = &self.soup[k];
            self.sort.lo[k] = min3(t[0].p, min3(t[1].p, t[2].p));
            self.sort.hi[k] = max3(t[0].p, max3(t[1].p, t[2].p));
            self.sort.order[k] = k as u32;
        }
        let base = self.ntris as u32;
        self.root[id] = self.sort.tree(&mut s.nodes, &mut self.nnodes, n, 4, base);
        (self.lo[id], self.hi[id]) = self.sort.bounds(0, n);
        for k in 0..n {
            let from = self.sort.order[k] as usize;
            let (t, ink) = (&self.soup[from], self.ink[from]);
            let to = base as usize + k;
            s.tris[to] = Tri { p: t[0].p, mat: ink[1], e: t[1].p - t[0].p, pad: 0, f: t[2].p - t[0].p, pad2: 0 };
            s.faces[to] = Face {
                n: [fold(t[0].n), fold(t[1].n), fold(t[2].n)],
                color: ink[0],
                uv: [gpu_half(t[0].u, t[0].v), gpu_half(t[1].u, t[1].v), gpu_half(t[2].u, t[2].v)],
                mat: ink[1],
            };
        }
        (self.first[id], self.tris[id]) = (base, n as u32);
        self.ntris += n;
        self.nmesh = self.nmesh.max(id + 1);
    }
}

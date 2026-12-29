//! Flight from forces. Every wing is cut into strips; each meets the air at its own angle and speed, which
//! includes the turning of the aircraft and the wash of the wings ahead. Nothing turns the aircraft but
//! the air on its surfaces, and a flight computer moves those as its pilot asks.
//!
//! Body axes: x to the right, y up, z to the tail. A turn about +x lifts the nose, about +y brings it to the
//! left, about +z rolls to the left.

use crate::gpu::*;
use crate::hangar::{Spec, plan, spec};
use crate::math::*;

pub const G: f32 = 9.81;
/// The numbers below are those of the F/A-18E. Other types weigh and lift more or less than it.
const MASS: f32 = 17600.0;
const TURN: V3 = V3 { x: 215_000.0, y: 245_000.0, z: 38_000.0 };
/// Where it balances. Every type has its own place for that, but its strips lie around it as they do here.
pub const CG: V3 = V3 { x: 0.0, y: 0.0, z: 1.30 };
pub const STRIPS: usize = 17;

/// What a strip is.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Strip {
    /// Its place, and the way its lift points when the air comes from ahead.
    pub at: V3,
    pub up: V3,
    pub area: f32,
    /// Lift for each radian, the angle where the flow lets go, drag without lift, and drag from lift.
    pub slope: f32,
    pub hold: f32,
    pub drag: f32,
    pub bend: f32,
    // What the air does there now.
    pub angle: f32,
    pub lift: f32,
    pub force: V3,
    pub swirl: f32,
    pub torn: f32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Craft {
    /// Its type, as a number in the hangar.
    pub kind: u32,
    pub p: V3,
    pub v: V3,
    pub b: M34,
    /// Turning about the body's axes, radians a second.
    pub w: V3,
    pub wdot: V3,
    // What the pilot does: stick back, stick right, right pedal, throttle.
    pub pull: f32,
    pub bank: f32,
    pub pedal: f32,
    pub throttle: f32,
    pub loose: f32,
    /// How far the limits are open for a high-g turn: more load, and a little more angle.
    pub sharp: f32,
    /// How far the wings have let go for good, below which speed they do, and to which side it falls then.
    pub stall: f32,
    pub slowest: f32,
    pub tip: f32,
    // Where surfaces are, in radians. Trailing edge down is positive; right, then left.
    pub slat: f32,
    pub flap: [f32; 2],
    pub ail: [f32; 2],
    pub tail: [f32; 2],
    pub rud: [f32; 2],
    pub brake: f32,
    pub gear: f32,
    /// How far wings that swing are swept back.
    pub sweep: f32,
    pub brake_on: bool,
    pub gear_down: bool,
    // Engines: speed of the core and burner, and how far the nozzles are open.
    pub core: f32,
    pub burn: f32,
    pub nozzle: f32,
    // The flow.
    pub alpha: f32,
    pub beta: f32,
    pub mach: f32,
    pub press: f32,
    pub load: f32,
    pub side_load: f32,
    pub wash: f32,
    pub buffet: f32,
    pub thrust: f32,
    pub drag: f32,
    pub speed: f32,
    pub ground: bool,
    pub gust: V3,
    pub time: f32,
    pub crash: f32,
    pub strips: [Strip; STRIPS],
}

/// Density of the air and the speed of sound, `h` metres up.
pub fn air(h: f32) -> (f32, f32) {
    let h = clamp(h, 0.0, 20000.0);
    if h < 11000.0 {
        let t = 288.15 - 0.0065 * h;
        (1.225 * gpu_pow(t / 288.15, 4.2559), (401.8 * t).sqrt())
    } else {
        (0.3639 * gpu_exp(-(h - 11000.0) / 6341.6), 295.07)
    }
}
/// How lift grows with speed until the air can no longer make way, and shrinks behind the shock.
fn squeeze(m: f32) -> f32 {
    if m < 0.88 {
        1.0 / (1.0 - m * m).max(0.2256).sqrt() * 0.5 + 0.5
    } else if m < 1.15 {
        mix(1.553, 1.36, (m - 0.88) / 0.27)
    } else {
        1.36 * 0.568 / max(m * m - 1.0, 0.3225).sqrt()
    }
}
/// Drag that shocks add.
fn shock(m: f32) -> f32 {
    0.021 * smooth(0.86, 1.06, m) * (1.0 - 0.45 * smooth(1.15, 2.2, m))
}

/// Lift to the side for each radian of slip that a full pedal adds, as an area in square metres.
const FLANK: f32 = 46.0;

impl Craft {
    pub fn spec(&self) -> &'static Spec {
        spec(self.kind)
    }
    /// How much more its wings lift for its weight than those of the F/A-18E.
    pub fn light(&self) -> f32 {
        let s = self.spec();
        s.wing * MASS / s.mass
    }
    /// The speed below which the wings no longer carry it: more in thin air, less with flaps out for landing, and less
    /// for those whose nozzles hold the nose.
    fn least(&self, rho: f32) -> f32 {
        let sp = self.spec();
        let v = 76.0 * (1.225 / rho / (self.light() * sp.angle / 0.46)).sqrt();
        v * mix(1.0, 0.76, self.gear) * if plan(self.kind).vector { 0.88 } else { 1.0 }
    }
    /// Lets the wings go when it is too slow, and catches them again with speed to spare.
    fn lose(&mut self, rho: f32, dt: f32) {
        self.slowest = self.least(rho);
        let k = self.speed / self.slowest;
        if self.ground {
            self.stall = 0.0;
        } else if k < 1.0 {
            if self.stall <= 0.0 {
                // One wing goes first: the lower one, or either.
                self.tip = if self.b.x.y > 0.02 { 1.0 } else if self.b.x.y < -0.02 { -1.0 } else if (self.time * 7.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
            }
            self.stall = min(self.stall + dt * 1.5, 1.0);
        } else if k > 1.28 || self.stall < 0.25 {
            self.stall = max(self.stall - dt * 1.4, 0.0);
        }
    }

    pub fn place(&mut self, p: V3, heading: f32, speed: f32) {
        let kind = self.kind;
        *self = Craft { ..unsafe { std::mem::zeroed() } };
        self.kind = kind;
        self.p = p;
        self.b = M34::yaw(-heading, ZERO);
        self.v = -self.b.z * speed;
        self.speed = speed;
        self.throttle = 0.6;
        self.core = 0.6;
        let up = UP;
        let one = |at: V3, up: V3, area: f32, slope: f32, hold: f32, drag: f32, bend: f32| Strip { at, up, area, slope, hold, drag, bend, angle: 0.0, lift: 0.0, force: ZERO, swirl: 0.0, torn: 0.0 };
        for side in 0..2 {
            let s = if side == 0 { 1.0 } else { -1.0 };
            for k in 0..5 {
                // From root to tip.
                let t = (k as f32 + 0.5) / 5.0;
                let x = mix(1.9, 6.75, t);
                let (l, e) = (mix(-1.7, 2.75, t), mix(5.1, 4.95, t));
                let c = e - l;
                self.strips[side * 5 + k] = one(v3(x * s, 0.02 - 0.045 * (x - 1.9), l + c * 0.27), v3(0.045 * s, 0.999, 0.0), c * 0.97, 3.05 - 0.35 * t, 0.42 - 0.05 * t, 0.0060, 0.50);
            }
            self.strips[10 + side] = one(v3(3.3 * s, -0.25, 7.55), up, 5.0, 3.3, 0.40, 0.0065, 0.16);
            self.strips[12 + side] = one(v3((1.55 + 0.33) * s, 1.65, 6.75), v3(-0.971 * s, 0.24, 0.0), 5.6, 2.9, 0.42, 0.0065, 0.18);
        }
        // The body and its strakes: they lift to steep angles, on the swirls that leave their edges.
        self.strips[14] = one(v3(0.0, 0.0, -1.05), up, 15.0, 1.6, 0.80, 0.0, 0.55);
        // Its flank.
        self.strips[15] = one(v3(0.0, 0.0, -2.1), v3(-1.0, 0.0, 0.0), 17.0, 1.15, 0.9, 0.0, 0.5);
        self.strips[16] = one(v3(0.0, 0.0, 3.2), up, 9.0, 0.9, 0.7, 0.0, 0.5);
        let wing = self.spec().wing;
        for s in self.strips.iter_mut() {
            s.area *= wing;
        }
    }

    /// The angle by which the surface at strip `k` turns the air, and drag that this costs.
    fn camber(&self, k: usize) -> (f32, f32) {
        match k {
            0..=9 => {
                let (side, n) = (k / 5, k % 5);
                // The flap takes in the first strips and the aileron the others.
                let d = if n < 2 { self.flap[side] } else if n == 2 { (self.flap[side] + self.ail[side]) * 0.5 } else if n == 3 { self.ail[side] } else { self.ail[side] * 0.4 };
                (0.50 * d - 0.06 * self.slat, 0.050 * d * d)
            }
            10 | 11 => (self.tail[k - 10], 0.0),
            // A positive rudder turns its edge to the left, which pushes the tail to the right.
            12 => (-0.58 * self.rud[0], 0.05 * self.rud[0] * self.rud[0]),
            13 => (0.58 * self.rud[1], 0.05 * self.rud[1] * self.rud[1]),
            _ => (0.0, 0.0),
        }
    }

    /// Sums what the air does to all strips. Gives force and moment about the balance point, in body axes.
    fn flow(&mut self, wind: V3, dt: f32) -> (V3, V3) {
        let (rho, sound) = air(self.p.y);
        let air_v = self.b.back(self.v - wind);
        let speed = max(air_v.len(), 0.1);
        self.speed = speed;
        self.mach = speed / sound;
        self.press = 0.5 * rho * speed * speed;
        self.alpha = gpu_atan2(-air_v.y, -air_v.z);
        self.beta = asin(air_v.x / speed);
        let sp = self.spec();
        // Wings that are swept back feel less of the speed, and lift less.
        let swell = squeeze(self.mach) * (1.0 - 0.18 * self.sweep);
        let wave = shock(self.mach) * sp.slick * (1.0 - 0.30 * self.sweep);
        let (mut force, mut moment) = (ZERO, ZERO);
        let (mut lifting, mut torn, mut dragging) = (0.0, 0.0, 0.0);
        for k in 0..STRIPS {
            let s = self.strips[k];
            let r = s.at - CG;
            let u = air_v + self.w.cross(r);
            let q = u.dot(u);
            if q < 1.0 {
                self.strips[k].force = ZERO;
                continue;
            }
            let way = u * (1.0 / q.sqrt());
            let mut a = gpu_atan2(-u.dot(s.up), max(-u.z, 0.05 * q.sqrt()));
            let (turn, cost) = self.camber(k);
            if k == 10 || k == 11 {
                a -= self.wash;
            }
            // A control surface shifts the lift, but does not put off the moment when the flow lets go.
            let eff = a + turn;
            let hold = s.hold + if k < 10 { 0.42 * self.slat } else { 0.0 };
            let let_go = smooth(hold * 0.86, hold * 1.45, abs(eff));
            let bound = s.slope * swell * eff;
            let plate = 1.15 * gpu_sin(2.0 * eff);
            let lift = mix(bound, plate, let_go) * if k < 10 { 1.0 - 0.60 * self.stall } else { 1.0 };
            let sa = gpu_sin(eff);
            let drag = s.drag + s.bend * min(abs(lift * eff), lift * lift) * (1.0 - let_go) + let_go * 1.75 * sa * sa + cost + if k < 10 { wave * 1.3 } else { 0.0 };
            let up = (s.up - way * s.up.dot(way)).norm();
            let press = 0.5 * rho * q * s.area;
            let f = up * (press * lift) - way * (press * drag);
            let e = &mut self.strips[k];
            e.angle = eff;
            e.lift = lift;
            e.torn = let_go;
            e.force = f;
            e.swirl = 0.5 * q.sqrt() * lift;
            force = force + f;
            moment = moment + r.cross(f);
            if k < 10 {
                lifting += lift * s.area;
                torn += let_go * 0.1;
            }
            dragging += press * drag;
        }
        // The wings press the air down, and the tail flies in that a moment later.
        let wash = 0.30 * lifting / (48.0 * sp.wing) * 0.62;
        self.wash += (wash - self.wash) * min(dt * speed / 7.0, 1.0);
        // The body, the brake and the wheels hold it back.
        let body = 0.92 * sp.slick + wave * 40.0 + 3.6 * self.brake + 2.4 * self.gear;
        let b = air_v * (-0.5 * rho * speed * body);
        force = force + b;
        dragging += 0.5 * rho * speed * speed * body;
        moment = moment + v3(0.0, 0.9, -0.2).cross(air_v * (-0.5 * rho * speed * 3.6 * self.brake)) * 0.25;
        // With a pedal down the body holds more to the side than a real one would, so that the path follows the nose.
        force.x -= self.press * FLANK * sp.wing * self.beta * abs(self.pedal);
        self.drag = dragging;
        // It begins to shake before it lets go.
        let warn = if self.ground { 0.0 } else { max(0.45 * smooth(1.16, 1.0, self.speed / max(self.slowest, 1.0)), 0.8 * self.stall) };
        self.buffet = max(max(smooth(0.05, 0.6, torn), warn * 2.0), 0.55 * smooth(0.93, 0.985, self.mach) * smooth(1.06, 0.99, self.mach)) * smooth(2000.0, 9000.0, self.press) + 0.20 * self.brake * smooth(4000.0, 20000.0, self.press);
        (force, moment)
    }

    /// The flight computer: from the stick to the surfaces. It measures how the aircraft answers, and moves each
    /// surface by as much as is missing.
    fn compute(&mut self, dt: f32, level: bool) {
        let v = max(self.speed, 40.0);
        let up = self.b.y.y;
        let q = self.press;
        // How much load the pilot asks for, and no more than the wings can give without letting go.
        let sp = self.spec();
        let heavy = sp.mass / MASS;
        let most = mix(sp.load, sp.load + 4.0, self.sharp);
        // Without air over them the surfaces do little.
        let hold = 1.0 - 0.88 * self.stall;
        let (pull, stick) = (self.pull * hold, self.bank * hold);
        let ask = if pull >= 0.0 { pull * (most - 1.0) } else { pull * 3.6 };
        let want = ask + if level { up } else { 0.0 };
        let steady = G / v * (self.load - up);
        let limit = mix(mix(sp.angle, sp.angle + 0.08, self.sharp), 1.25, self.loose);
        let mut pitch = G / v * (want - up) + clamp((want - self.load) * 0.075, -0.5, 0.5);
        pitch = min(pitch, steady + (limit - self.alpha) * 3.0);
        pitch = max(pitch, steady + (-0.20 - self.alpha) * 3.0);
        if self.loose > 0.05 && self.pull > 0.0 {
            pitch = mix(pitch, self.pull * (1.35 + 2.0 * (sp.angle - 0.46)), self.loose);
        }
        let quick = clamp(q / 9000.0, 0.25, 1.0) * (1.0 - 0.55 * smooth(0.25, 0.6, self.alpha));
        let roll = stick * sp.roll * quick * (1.0 - 0.25 * self.sweep);
        // It rolls about the way it flies, so that the angle to the air does not turn into a slip.
        let (ca, sa) = (gpu_cos(self.alpha), gpu_sin(self.alpha));
        // The pedals ask for a slip, less of it the harder the air is, so that the load stays near two g. The
        // turn that comes with it is added.
        let slip = self.beta + self.pedal * min(0.175, 4_650.0 * heavy / sp.wing / max(q, 1.0));
        let yaw = -slip * 2.6 - G / v * self.side_load * abs(self.pedal) - roll * sa - G / v * self.b.x.y * -1.0 * 0.0;
        let to = v3(pitch, yaw + G / v * -self.b.x.y * ca * -1.0 * 0.0, -roll * ca);
        let accel = v3((to.x - self.w.x) * 5.5, (to.y - self.w.y) * 3.6, (to.z - self.w.z) * 9.0);
        let miss = v3(accel.x - self.wdot.x, accel.y - self.wdot.y, accel.z - self.wdot.z);
        let k = squeeze(self.mach);
        let qq = max(q, 700.0) * sp.wing / heavy;
        // What one radian of each surface does to the turning.
        let by_tail = -qq * 10.0 * 3.3 * k * 6.25 / TURN.x;
        let by_rud = qq * 11.2 * 2.9 * k * 0.58 * 5.45 / TURN.y;
        let by_ail = qq * k * (0.5 * 3.8 * (3.9 * 4.3 * 0.5 + 3.3 * 5.3 + 2.6 * 6.26 * 0.4) * 2.0 + 0.45 * 3.9 * 11.4 * 2.7 * 2.0 * 0.5 + 0.22 * 3.3 * 5.0 * 3.3 * 2.0) / TURN.z;
        let gain = if self.ground { 0.0 } else { min(dt * 26.0, 0.6) };
        let step = |x: f32, by: f32| clamp(x / by * gain, -0.10, 0.10);
        if self.ground {
            // On its wheels the surfaces follow the stick alone, but the ailerons also keep the wings level.
            let k = min(dt * 8.0, 1.0);
            // The rudders give way at speed and hold back a turn that gets too quick.
            let quick = smooth(20.0, 55.0, self.speed);
            let turn = clamp(-self.pedal * 0.45 * (1.0 - 0.7 * quick) - (self.w.y + self.pedal * 2.6 / v) * 2.0 * quick, -0.45, 0.45);
            let bank = clamp(self.bank + clamp(self.b.x.y * 4.0 + self.w.z * 1.2, -1.0, 1.0) * smooth(25.0, 50.0, self.speed), -1.0, 1.0);
            for s in 0..2 {
                self.tail[s] += (-self.pull * 0.40 - self.tail[s]) * k;
                self.rud[s] += (turn - self.rud[s]) * k;
                self.ail[s] += (bank * if s == 0 { -0.35 } else { 0.35 } - self.ail[s]) * k;
            }
        }
        // Common and opposed parts, kept from step to step in the surfaces themselves.
        let mut both = (self.tail[0] + self.tail[1]) * 0.5 + step(miss.x, by_tail);
        both = clamp(both, -0.50, 0.32);
        let mut turn = (self.rud[0] + self.rud[1]) * 0.5 + step(miss.y, by_rud);
        turn = clamp(turn, -0.50, 0.50);
        // A left roll (+z) needs more lift on the right.
        let mut split = (self.ail[0] - self.ail[1]) * 0.5 + step(miss.z, by_ail);
        split = clamp(split, -0.44, 0.44);
        let fast = |now: f32, to: f32, rate: f32| toward(now, to, rate * dt);
        self.tail[0] = fast(self.tail[0], both + split * 0.22, 1.75);
        self.tail[1] = fast(self.tail[1], both - split * 0.22, 1.75);
        // Under the brake the rudders also spread a little.
        let toe = 0.20 * self.brake * smooth(30000.0, 9000.0, q);
        self.rud[0] = fast(self.rud[0], turn, 2.2);
        self.rud[1] = fast(self.rud[1], turn, 2.2);
        let _ = toe;
        self.ail[0] = fast(self.ail[0], split, 2.4);
        self.ail[1] = fast(self.ail[1], -split, 2.4);
        // Flaps come down when it is slow or turns hard. The front edge bends with the angle of the air.
        let slow = smooth(9500.0, 3500.0, q) * mix(0.35, 0.62, self.gear);
        let hard = 0.26 * smooth(0.10, 0.30, self.alpha) * smooth(0.95, 0.75, self.mach);
        let base = max(slow, hard);
        self.flap[0] = fast(self.flap[0], clamp(base + split * 0.45, -0.35, 0.65), 1.2);
        self.flap[1] = fast(self.flap[1], clamp(base - split * 0.45, -0.35, 0.65), 1.2);
        let nose = clamp(self.alpha * 1.35 + 0.02, -0.03, 0.50) * smooth(1.25, 0.90, self.mach);
        self.slat = fast(self.slat, nose, 0.9);
        if plan(self.kind).swing > 0.0 {
            self.sweep = fast(self.sweep, smooth(0.55, 1.05, self.mach), 0.30);
        }
        self.brake = fast(self.brake, if self.brake_on { 1.0 } else { 0.0 }, 1.8);
        self.gear = fast(self.gear, if self.gear_down { 1.0 } else { 0.0 }, 0.30);
    }

    /// One short step of time. `floor` is the height of the ground and `level` whether the computer holds the nose.
    pub fn step(&mut self, dt: f32, wind: V3, floor: f32, level: bool) {
        self.time += dt;
        self.compute(dt, level);
        // Engines need time to speed up; the burner lights when the core is fast.
        let dry = min(self.throttle / 0.80, 1.0);
        self.core += clamp(dry - self.core, -0.45 * dt, 0.38 * dt);
        let wet = if self.throttle > 0.80 { (self.throttle - 0.80) / 0.20 } else { 0.0 };
        let lit = if self.core > 0.93 { wet } else { 0.0 };
        self.burn += clamp(lit - self.burn, -2.5 * dt, 1.7 * dt);
        let open = max(self.burn, 0.55 * (1.0 - smooth(0.2, 0.7, self.core)));
        self.nozzle += clamp(open - self.nozzle, -1.8 * dt, 1.8 * dt);
        let (rho, _) = air(self.p.y);
        let thin = gpu_pow(rho / 1.225, 0.72);
        let ram = 1.0 + 0.32 * smooth(0.4, 1.7, self.mach) - 0.10 * smooth(0.0, 0.35, self.mach);
        let sp = self.spec();
        // Inlets made for great speed go on pressing the air together. Past the greatest one the shock leaves its place.
        let ram = ram + sp.ram * smooth(1.05, 2.5, self.mach);
        let give = 1.0 - 0.8 * smooth(sp.top * 0.985, sp.top * 1.04, self.mach);
        self.thrust = (sp.dry * (0.06 + 0.94 * self.core * self.core) + (sp.wet - sp.dry) * self.burn) * thin * ram * give;
        let heavy = sp.mass / MASS;

        self.lose(rho, dt);
        let (mut force, mut moment) = self.flow(wind, dt);
        force = force + v3(0.0, 0.0, -self.thrust);
        self.load = force.y / (sp.mass * G);
        self.side_load = force.x / (sp.mass * G);
        // Flow that breaks away shakes the wings, not only the picture.
        if self.buffet > 0.02 {
            let t = self.time * 61.0;
            moment = moment + v3(gpu_sin(t * 1.3), 0.4 * gpu_sin(t * 0.9 + 1.0), 0.8 * gpu_sin(t * 1.9 + 2.0)) * (self.buffet * 26_000.0 * heavy);
        }
        // Close to the ground the wings ride on a cushion.
        let up = self.p.y - floor;
        if up < 14.0 {
            force.y += force.y.max(0.0) * 0.16 * (1.0 - max(up, 0.0) / 14.0);
        }
        self.wheels(floor, heavy, &mut force, &mut moment);
        let inert = TURN * heavy;
        let spin = v3(inert.x * self.w.x, inert.y * self.w.y, inert.z * self.w.z);
        let t = moment - self.w.cross(spin);
        let accel = v3(t.x / inert.x, t.y / inert.y, t.z / inert.z);
        // The computer reads its gyros through a filter.
        self.wdot = self.wdot + (accel - self.wdot) * min(dt * 60.0, 1.0);
        self.w = self.w + accel * dt;
        if self.stall > 0.0 {
            // The nose falls towards the ground, whatever the stick says, and the wings rock on the way.
            let down = self.b.back(-UP);
            let fall = smooth(-0.80, -0.35, -self.b.z.y);
            let rock = self.tip * 1.1 * gpu_sin(self.time * 2.3) * fall;
            let to = v3(down.y * 0.95 * fall, -down.x * 0.80 * fall, rock);
            let k = min(self.stall * 3.2 * dt, 0.5);
            self.w = self.w + (to - self.w) * k;
        }
        let most = 6.5;
        self.w = v3(clamp(self.w.x, -most, most), clamp(self.w.y, -most, most), clamp(self.w.z, -most, most));
        let a = self.b.dir(force) * (1.0 / sp.mass) - UP * G;
        self.v = self.v + a * dt;
        self.p = self.p + self.v * dt;
        let l = self.w.len();
        if l > 1e-6 {
            // Turning about axes of its own, so the turn comes first.
            let r = M34::about(self.w * (1.0 / l), l * dt);
            self.b = M34 { x: self.b.dir(r.x), y: self.b.dir(r.y), z: self.b.dir(r.z), t: ZERO }.square();
        }
    }

    fn wheels(&mut self, floor: f32, heavy: f32, force: &mut V3, moment: &mut V3) {
        self.ground = false;
        if self.gear < 0.95 {
            return;
        }
        for (k, at) in [v3(0.0, -2.32, -5.2), v3(1.75, -2.32, 2.5), v3(-1.75, -2.32, 2.5)].iter().enumerate() {
            let r = *at - CG;
            let deep = floor - (self.p + self.b.dir(*at)).y;
            if deep <= 0.0 {
                continue;
            }
            self.ground = true;
            let v = self.v + self.b.dir(self.w.cross(r));
            let press = clamp(deep * if k == 0 { 420_000.0 } else { 900_000.0 } - v.y * if k == 0 { 45_000.0 } else { 80_000.0 }, 0.0, 900_000.0) * heavy;
            let mut f = v3(0.0, press, 0.0);
            let l = self.b.back(v);
            // Wheels roll ahead and hold to the side. The brake slows them. The front one turns with the pedals,
            // less the faster it goes, so that the aircraft does not lean over.
            let most = min(0.55, 20.0 / max(l.z * l.z, 1.0));
            let turn = if k == 0 { clamp(self.pedal + self.bank * 0.5, -1.0, 1.0) * most } else { 0.0 };
            let (ct, st) = (gpu_cos(turn), gpu_sin(turn));
            let hold = clamp(-(l.x * ct + l.z * st) * 60_000.0 * heavy, -press * 0.5, press * 0.5);
            let roll = -l.z * 1.0;
            let stop = clamp(roll * 20_000.0, -1.0, 1.0) * press * (0.018 + if self.brake_on { 0.42 } else { 0.0 });
            f = f + (self.b.x * ct + self.b.z * st) * hold + self.b.z * stop;
            let body = self.b.back(f);
            *force = *force + body;
            *moment = *moment + r.cross(body);
        }
    }
    pub fn heading(&self) -> f32 {
        let f = -self.b.z;
        atan2(f.x, -f.z)
    }
}

/// The speed that all wing strips together add to the air at a place, in body axes: each strip sheds a swirl
/// from both its ends that trails away behind it.
pub fn induced(c: &Craft, p: V3) -> V3 {
    let mut sum = ZERO;
    let flow = -c.b.back(c.v).norm();
    for k in 0..12 {
        let s = &c.strips[k];
        let g = s.swirl * if k < 10 { mix(3.6, 1.6, (k % 5) as f32 / 4.0) } else { 2.0 } * 0.5;
        let half = if k < 10 { 0.485 } else { 1.25 };
        let (a, b) = (s.at + v3(half, 0.0, 0.0), s.at - v3(half, 0.0, 0.0));
        // The bound part, then the two that trail.
        sum = sum + line(p, b, a, g);
        sum = sum + ray(p, a, flow, g) - ray(p, b, flow, g);
    }
    sum
}
fn line(p: V3, a: V3, b: V3, g: f32) -> V3 {
    let (r1, r2) = (p - a, p - b);
    let c = r1.cross(r2);
    let d = c.dot(c) + 0.05;
    let (l1, l2) = (r1.len() + 0.05, r2.len() + 0.05);
    c * (g / (4.0 * PI * d) * (b - a).dot(r1 * (1.0 / l1) - r2 * (1.0 / l2)))
}
fn ray(p: V3, a: V3, d: V3, g: f32) -> V3 {
    let r = p - a;
    let c = d.cross(r);
    let l = r.len() + 0.05;
    c * (g / (4.0 * PI) * (1.0 + d.dot(r) / l) / (c.dot(c) + 0.06))
}

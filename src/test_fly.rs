//! Flies without a picture, to see whether the numbers are those of a real aircraft.
mod fly;
mod gpu;
mod hangar;
mod math;
use fly::*;
use math::*;
use gpu::gpu_atan2;
fn show(n: &str, c: &Craft) {
    println!("{:<18} v {:6.1} M {:.2} h {:6.0} a {:5.1} b {:5.2} nz {:5.2} p {:6.1} q {:6.1} r {:5.1} | tail {:5.1}/{:5.1} ail {:5.1} rud {:5.1} flap {:4.1} slat {:4.1} | T {:4.0} D {:4.0} kN pitch {:5.1} bank {:6.1}", n, c.speed, c.mach, c.p.y, c.alpha / DEG, c.beta / DEG, c.load, -c.w.z / DEG, c.w.x / DEG, -c.w.y / DEG, c.tail[0] / DEG, c.tail[1] / DEG, c.ail[0] / DEG, c.rud[0] / DEG, c.flap[0] / DEG, c.slat / DEG, c.thrust / 1000.0, c.drag / 1000.0, asin(-c.b.z.y) / DEG, atan2(-c.b.x.y, c.b.y.y) / DEG);
}
fn run(c: &mut Craft, t: f32, f: impl Fn(&mut Craft)) {
    let n = (t * 240.0) as i32;
    for _ in 0..n {
        f(c);
        c.step(1.0 / 240.0, ZERO, -9999.0, true);
    }
}
fn main() {
    let mut c: Craft = unsafe { std::mem::zeroed() };
    c.kind = hangar::HORNET;
    let new = |c: &mut Craft, h: f32, v: f32, t: f32| {
        c.place(v3(0.0, h, 0.0), 0.0, v);
        c.throttle = t;
        c.core = min(t / 0.8, 1.0);
    };
    new(&mut c, 2000.0, 220.0, 0.55);
    for _ in 0..4 { run(&mut c, 1.0, |_| {}); show("level", &c); }
    run(&mut c, 12.0, |_| {}); show("level 16 s", &c);
    new(&mut c, 2000.0, 260.0, 1.0);
    for _ in 0..5 { run(&mut c, 0.4, |c| c.pull = 1.0); show("full pull", &c); }
    run(&mut c, 4.0, |c| c.pull = 1.0); show("full pull 6 s", &c);
    new(&mut c, 2000.0, 240.0, 0.7);
    for _ in 0..5 { run(&mut c, 0.2, |c| c.bank = 1.0); show("roll right", &c); }
    for _ in 0..3 { run(&mut c, 0.2, |c| c.bank = 0.0); show("let go", &c); }
    new(&mut c, 2000.0, 240.0, 0.7);
    for _ in 0..3 { run(&mut c, 0.6, |c| c.pedal = 1.0); show("right pedal", &c); }
    run(&mut c, 2.0, |c| c.pedal = 0.0); show("pedal off", &c);
    // Pedals at several speeds: slow with high angles, usual, fast and low, fast and high.
    for (h, v, t) in [(1500.0, 110.0, 0.6), (1500.0, 160.0, 0.6), (2000.0, 240.0, 0.7), (300.0, 350.0, 0.95), (9000.0, 420.0, 1.0)] {
        new(&mut c, h, v, t);
        run(&mut c, 2.0, |_| {});
        let head = |c: &Craft| (gpu_atan2(-c.b.z.x, c.b.z.z) / DEG, gpu_atan2(c.v.x, -c.v.z) / DEG);
        for s in 0..8 {
            let on = if s < 5 { 1.0 } else { 0.0 };
            run(&mut c, 0.6, |c| c.pedal = on);
            let (nose, path) = head(&c);
            println!("rudder {:4.0} m/s {:3.1} s  pedal {:3.1}  nose {:5.1} path {:5.1}  slip {:5.1}  turn {:5.1}  roll {:5.1}  side {:5.2} g  rud {:5.1}  nz {:4.2} a {:4.1}", v, 0.6 * (s + 1) as f32, on, nose, path, c.beta / DEG, -c.w.y / DEG, -c.w.z / DEG, c.side_load, c.rud[0] / DEG, c.load, c.alpha / DEG);
        }
    }
    new(&mut c, 1000.0, 200.0, 1.0);
    for _ in 0..4 { run(&mut c, 20.0, |_| {}); show("full power", &c); }
    new(&mut c, 10000.0, 280.0, 1.0);
    for _ in 0..3 { run(&mut c, 40.0, |_| {}); show("full power high", &c); }
    new(&mut c, 2000.0, 180.0, 0.0);
    for _ in 0..5 { run(&mut c, 8.0, |_| {}); show("no power", &c); }
    new(&mut c, 3000.0, 150.0, 0.9);
    for _ in 0..8 { run(&mut c, 0.35, |c| { c.pull = 1.0; c.loose = 1.0; }); show("beyond stall", &c); }
    for _ in 0..4 { run(&mut c, 0.8, |c| { c.pull = 0.0; c.loose = 0.0; }); show("recover", &c); }
    new(&mut c, 2000.0, 230.0, 0.85);
    for _ in 0..6 { run(&mut c, 0.7, |c| { c.pull = 0.8; c.bank = 0.6; }); show("pull and roll", &c); }
    // Take-off run.
    new(&mut c, 2.4, 1.0, 1.0);
    c.gear = 1.0; c.gear_down = true;
    for _ in 0..12 { for _ in 0..240 { c.pull = if c.speed > 70.0 { 0.35 } else { 0.0 }; c.step(1.0 / 240.0, ZERO, 0.0, true); } show(if c.ground { "runway" } else { "in the air" }, &c); }
}

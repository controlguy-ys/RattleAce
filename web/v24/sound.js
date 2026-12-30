// The sound of the game: engines, air, guns, missiles, warnings, what the player is told, and the music. The single sounds are
// carved in synth.js; here they are placed, made to pass by, dulled by distance and glass, and answered by hills and walls.
import { SOUNDS, RATE } from './synth.js';
export function makeSound() {
  let x = null, on = false, seen = 0, vol = { all: .8, music: .55 }, out, music, noise, world, ears, near, tell, echo, street, under, beat = null, T = 0; const { min, max, abs, hypot } = Math, bufs = new Map(), kept = new Map(), waiting = [], go = (p, v, t = .08) => p.setTargetAtTime(v, x.currentTime, t), sat = v => max(0, min(1, v));
  const G = (v, to) => { const g = x.createGain(); g.gain.value = v; if (to) g.connect(to); return g; }, F = (type, f, q, to) => { const b = x.createBiquadFilter(); b.type = type; b.frequency.value = f; b.Q.value = q; b.connect(to); return b; }, O = (type, f, to) => { const o = x.createOscillator(); o.type = type; o.frequency.value = f; o.connect(to); o.start(); return o; };

  // ---- carving, beside the game, as soon as the title stands
  function got(name, a) { kept.set(name, a); if (!x) return; const b = x.createBuffer(1, a.length, RATE); b.copyToChannel(a, 0); bufs.set(name, b); kept.delete(name); for (let k = waiting.length - 1; k >= 0; k--) if (waiting[k].every(n => bufs.has(n))) waiting.splice(k, 1)[0].then_(); }
  const when = (names, f) => { if (names.every(n => bufs.has(n))) f(); else waiting.push(Object.assign([...names], { then_: f })); };
  async function slowly() { for (const n of Object.keys(SOUNDS)) if (!bufs.has(n) && !kept.has(n)) { got(n, SOUNDS[n]()); await new Promise(r => setTimeout(r, 40)); } }
  function carve() { try { const w = new Worker(new URL('./synth.js', import.meta.url), { type: 'module' }); w.onmessage = e => got(...e.data); w.onerror = () => { w.terminate(); slowly(); }; } catch { slowly(); } }

  // ---- the desk
  const hold = {}, E = {};
  // Something that goes on all the time, at first without being heard. `rate` can be turned.
  function going(name, to, rate = 1, at = 0) { const h = { rate, src: null, set(r, t = .1) { h.rate = r; if (h.src) go(h.src.playbackRate, r, t); } }; when([name], () => { const s = x.createBufferSource(); s.buffer = bufs.get(name); s.loop = true; s.playbackRate.value = h.rate; s.connect(to); s.start(0, at % s.buffer.duration); h.src = s; }); return h; }
  function start() {
    if (x) { x.resume(); return; } const C = self.AudioContext ?? self.webkitAudioContext; if (!C) return; x = new C({ latencyHint: 'interactive' });
    const last = G(.94, x.destination), stop = x.createDynamicsCompressor(), glue = x.createDynamicsCompressor(); stop.threshold.value = -3; stop.ratio.value = 20; stop.knee.value = 0; stop.attack.value = .001; stop.release.value = .09; stop.connect(last); glue.threshold.value = -16; glue.ratio.value = 2.6; glue.knee.value = 12; glue.attack.value = .012; glue.release.value = .22; glue.connect(G(.52, stop)); out = G(vol.all, glue); under = G(1, out); music = G(vol.music * .8, under);
    // What is outside reaches the ears through the glass of the cockpit, and for a moment after a hit through cotton.
    near = G(.95, out); ears = F('lowpass', 19000, .4, near); world = G(1, ears); tell = G(.60, out);
    const room = (a, b, v) => { const c = x.createConvolver(), g = G(v, ears); c.normalize = false; c.connect(g); when([a, b], () => { const k = RATE / x.sampleRate, n = Math.floor(bufs.get(a).length / k) - 1, q = x.createBuffer(2, n, x.sampleRate); [a, b].forEach((s, e) => { const l = bufs.get(s).getChannelData(0), d = q.getChannelData(e); for (let i = 0; i < n; i++) { const t = i * k, j = Math.floor(t); d[i] = l[j] + ((l[j + 1] ?? 0) - l[j]) * (t - j); } }); c.buffer = q; }); return [c, g]; }; [echo] = room('open1', 'open2', .55); [E.streetIn, E.streetOut] = room('walls1', 'walls2', 0); street = E.streetIn;
    noise = x.createBuffer(1, x.sampleRate * 2, x.sampleRate); const d = noise.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    for (const [n, a] of [...kept]) got(n, a);
    const side = (v, to) => { const p = x.createStereoPanner(); p.pan.value = v; p.connect(to); return p; };
    // The engines: two halves of the same roar that never meet, a rumble one feels, the crackle of the burner, and the blades.
    E.bus = G(0, under); E.muffle = F('lowpass', 12000, .3, F('highpass', 48, .6, E.bus)); E.roar = G(0, E.muffle); E.roarF = F('lowpass', 1500, .5, E.roar); E.l = going('roar', side(-.55, E.roarF), 1); E.r = going('roar', side(.55, E.roarF), .93, 2.7); E.low = G(0, E.muffle); E.rum = going('rumble', E.low, 1); E.burn = G(0, E.muffle); E.b1 = going('crackle', side(-.4, E.burn), 1); E.b2 = going('crackle', side(.4, E.burn), .9, 2.1);
    E.whine = G(0, E.muffle); E.w1 = O('triangle', 1200, G(.5, E.whine)); E.w2 = O('sine', 2400, G(.34, E.whine)); E.w3 = O('sine', 2413, G(.30, E.whine)); E.w4 = O('sine', 3900, G(.12, E.whine)); E.cabin = G(0, under); going('cabin', E.cabin);
    // The air: along the hull, between walls, rain, a wing that shakes; wheels, the motor of the gear, and one's own breath.
    E.wind = G(0, under); E.windF = F('lowpass', 6000, .3, E.wind); E.wi = going('wind', E.windF, 1); E.rush = G(0, under); E.beat = G(.7, E.rush); E.beatO = O('sine', 4, G(.3, E.beat.gain)); E.ru = going('rush', E.beat, 1); E.rain = G(0, under); E.rainF = F('lowpass', 9000, .4, E.rain); going('rain', E.rainF); E.shake = G(0, under); going('rumble', E.shake, 1.7, 1.3); E.wheel = G(0, under); E.wh = going('wheels', E.wheel, 1); E.gearM = G(0, under); going('motor', E.gearM); E.breath = G(0, near); going('breath', E.breath);
    // Two others who pass close by.
    E.by = [0, 1].map(k => { const g = G(0, side(0, world)), p = x.createStereoPanner(); g.disconnect(); g.connect(p); p.connect(world); g.connect(G(.25, echo)); const f = F('lowpass', 4200, .5, g); return { g, p, f, a: going('roar', f, 1, 1.1 + k * 2), b: going('crackle', G(.45, f), 1, 1.7 + k) }; });
    // Tones that go on while something is true.
    const pulse = (hz, to, deep = 1) => { const a = G(1 - deep / 2, to), l = O('square', hz, F('lowpass', 90, .5, G(deep / 2, a.gain))); void l; return a; }, tone = (cut, f) => { const g = G(0, tell); f(F('lowpass', cut, .5, g)); return g; }, two = (a, b, hz, to) => { const o = O('triangle', (a + b) / 2, to), q = O('square', (a + b) / 2, G(.16, to)), l = O('square', hz, F('lowpass', 160, .5, G((b - a) / 2, o.frequency))); l.connect(G((b - a) / 2, q.frequency)); };
    hold.seek = tone(1900, to => { const p = pulse(4.6, F('bandpass', 760, 1.6, to)); O('sawtooth', 121, p); O('sawtooth', 163.5, G(.6, p)); }); hold.lock = tone(3600, to => { const p = pulse(17, to, .22); O('sine', 1046.5, p); O('sine', 1568, G(.42, p)); O('triangle', 1049, G(.35, p)); }); hold.warn = tone(3800, to => two(1090, 1460, 4.8, pulse(9.6, to, .5))); hold.near = tone(5200, to => two(1500, 2080, 10.5, to));
    hold.stall = tone(1300, to => { const p = pulse(4.2, to); O('sawtooth', 311, p); O('sawtooth', 316, p); O('square', 23, G(.5, to)); }); hold.pull = G(0, tell); going('whoop', hold.pull); on = true;
  }

  // ---- single sounds
  let voices = 0; const told = {};
  function play(name, { v = 1, pan = 0, rate = 1, wait = 0, cut = 0, send = 0, to = world, long = 0 } = {}) {
    const b = bufs.get(name); if (!on || !b || v < .002 || voices > 40 && v < .2) return null; const s = x.createBufferSource(), g = x.createGain(), p = x.createStereoPanner(), t = x.currentTime + wait; told[name] = (told[name] ?? 0) + 1; s.buffer = b; s.playbackRate.value = rate; g.gain.value = v; p.pan.value = max(-.92, min(.92, pan)); let n = s; if (cut) { const f = x.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = max(90, cut); f.Q.value = .4; s.connect(f); n = f; } n.connect(g); g.connect(p); p.connect(to); if (send) { const e = x.createGain(); e.gain.value = send; g.connect(e); e.connect(echo); e.connect(street); s.addEventListener('ended', () => e.disconnect()); }
    voices++; s.onended = () => { voices--; g.disconnect(); p.disconnect(); }; if (long) s.start(t, 0, long); else s.start(t); return s;
  }
  const any = (...l) => l[Math.floor(Math.random() * l.length)], about = (v, k) => v * (1 + (Math.random() - .5) * 2 * k);
  // What is loud pushes the rest aside for a moment.
  function push(deep, t = .5, wait = 0) { const p = under.gain, at = x.currentTime + wait; p.cancelScheduledValues(at); p.setTargetAtTime(1 - deep, at, .012); p.setTargetAtTime(1, at + .10 + t * .25, t); }
  let deaf = 0;
  function event(kind, far, side, size) {
    if (!on) return; const wait = min(far / 1100, 2.4), dull = 17000 / (1 + (far / 520) ** 1.15);
    if (kind === 1) { const v = 1 / (1 + (far / 460) ** 1.25), k = sat((far - 700) / 1900), r = about(1.10 / max(.6, size) ** .42, .07); play(size > 1.5 ? 'blast3' : any('blast1', 'blast2'), { v: min(1.25, v * 1.35 * size ** .6) * (1 - k * .75), pan: side * .8, rate: r, wait, cut: dull, send: .30 }); play(any('far1', 'far2'), { v: min(.9, 1.5 * size ** .7 / (1 + far / 1500)) * (.18 + .82 * k), pan: side * .6, rate: r, wait: wait + .02, cut: 1400 }); if (v * size > .3) push(min(.6, v * size * .6), .7, wait); }
    if (kind === 2) { const own = far < 60, v = own ? .85 : 1 / (1 + (far / 300) ** 1.2); play(any('launch1', 'launch2'), { v, pan: side * .7, rate: about(own ? 1 : .96, .05), wait: own ? 0 : wait * .6, cut: own ? 0 : dull, send: own ? .22 : .35 }); if (own) push(.22, .4); }
    if (kind === 3) { play(any('hurt1', 'hurt2'), { v: 1.1, rate: about(1, .08), to: near, send: .15 }); deaf = 1; push(.55, .8); }
    if (kind === 5) for (let i = 0; i < 6; i++) play(any('flare1', 'flare2'), { v: .62, pan: (i & 1 ? .45 : -.45) + side * .3, rate: about(1, .12), wait: i * .085 + Math.random() * .02, send: .12 });
    if (kind === 7) play(any('spark1', 'spark2', 'spark3'), { v: .30, pan: side * .5, rate: about(1, .16), to: tell });
    if (kind === 8) play(any('pass1', 'pass2'), { v: .8, rate: 1.1, send: .3 });
    if (kind === 9) push(.35, 1);
    if (kind === 13) { const k = 1 / (1 + far / 3600), t = min(far / 340, 9); play(far < 2600 ? 'thunder1' : 'thunder2', { v: 1.1 * k + .12, pan: side * .7, rate: about(1, .08), wait: t, cut: max(260, 9000 / (1 + far / 900)), send: .2 }); if (far < 1500) push(.4, 1.2, t); }
  }
  // What the page tells the player. Bells are heard as steps over D.
  const step = n => 2 ** (n / 12), bells = (l, v = .30, gap = .085) => l.forEach((n, i) => play('chime', { v: v * (1 - i * .06), rate: step(n), wait: i * gap, to: tell })), CLIMB = [0, 3, 5, 7, 10, 12, 15, 17];
  const SAID = {
    tap: () => play('tap', { v: .42, rate: about(1, .03), to: tell }), move: () => play('tap', { v: .20, rate: 1.35, to: tell }), weapon: () => play('flip', { v: .5, rate: about(1, .04), to: tell }), target: () => play('tap', { v: .40, rate: 1.7, to: tell }), order: () => { play('key', { v: .30, rate: 1.15, to: tell }); play('tap', { v: .3, rate: .8, wait: .05, to: tell }); },
    gate: n => bells([CLIMB[n % 8]], .36), good: () => bells([0, 7], .32), found: () => bells([0, 7, 12], .32, .11), side: () => bells([0, 3, 7, 12], .32, .075), under: () => bells([7, 12], .26, .07), bad: () => play('down', { v: .5, to: tell }), kill: () => play('kill', { v: .55, to: tell }), named: () => { play('kill', { v: .6, rate: .89, to: tell }); bells([0, 3, 7, 12, 15], .26, .09); }, won: () => bells([-12, 0, 4, 7, 12, 16], .34, .12), lost: () => { play('down', { v: .55, rate: .8, to: tell }); play('down', { v: .55, rate: .6, wait: .34, to: tell }); },
  };
  const ui = (name, n = 0) => { if (on) SAID[name]?.(n); };
  // A voice on the radio: the key is pressed, a little of the air, and let go again when it has said its words.
  function radio(sec = 2) { play('key', { v: .34, rate: about(1, .04), to: tell }); play('over', { v: .22, wait: sec, to: tell }); }

  // ---- every picture
  const was = { gun: 0, burn: 0, gear: -1, ground: 0, mach: 0, shot: 1e9, last: 1e9 }, met = new Map(); let gunS = null, gunG = null, who = 1;
  function frame(r, info) {
    if (!on) return; const now = x.currentTime, dt = min(.1, max(.001, now - T)); T = now; const live = info.live && r[63] > 0, view = r[25], inside = view === 1, core = r[52], burn = r[8], v = r[0], q = min(1.6, (v / 300) ** 2), g = abs(r[4]), slow = .55 + .45 * min(1, r[55] || 1), k = who * slow;
    deaf = max(0, deaf - dt * .8); go(ears.frequency, (inside ? 3400 : 19000) * (1 - .93 * deaf ** .6) * (1 - .85 * sat(r[50])) + 180, .05); go(near.gain, inside ? 1.05 : .95);
    go(E.bus.gain, live ? view === 4 ? .05 : inside ? .34 : .32 : 0, .15); go(E.muffle.frequency, inside ? 620 : 13000); go(E.roar.gain, (.16 + .74 * core * core) * (1 - .15 * burn)); go(E.roarF.frequency, 380 + 2900 * core * core + 2200 * burn); E.l.set(k * (.72 + .36 * core)); E.r.set(k * (.67 + .34 * core)); go(E.low.gain, .07 + .17 * core + .20 * burn); E.rum.set(k * (.8 + .3 * core)); go(E.burn.gain, 1.25 * burn ** .8); E.b1.set(k); E.b2.set(k * .91);
    go(E.whine.gain, (inside ? .10 : .030) * (.35 + .65 * core) * (1 - .5 * burn)); const n1 = k * (640 + 1150 * core); go(E.w1.frequency, n1, .2); go(E.w2.frequency, n1 * 2.31, .2); go(E.w3.frequency, n1 * 2.31 + 7, .2); go(E.w4.frequency, n1 * 3.87, .2); go(E.cabin.gain, live && inside ? .13 : 0, .2);
    if (live && burn > .04 && was.burn <= .04) { play('light', { v: inside ? .42 : .72, rate: about(k, .04), to: inside ? E.muffle : world, send: inside ? 0 : .2 }); } was.burn = live ? burn : 0;
    go(E.wind.gain, info.live ? (inside ? .10 : .16) * q * (1 + .9 * r[54] + g * .07) : 0); go(E.windF.frequency, inside ? 1500 : 2600 + v * 14); E.wi.set(.62 + v / 520); go(E.shake.gain, live ? r[51] * 1.5 : 0, .05); go(E.rain.gain, info.live ? r[1009] * (inside ? .30 : .16) * (.55 + .45 * min(1, v / 250)) : 0, .3); go(E.rainF.frequency, inside ? 3200 : 9000);
    const low = r[1012] > .5 ? 1 : max(0, 1 - r[2] / 320); go(E.rush.gain, live ? r[1011] * (.10 + .75 * low) * (inside ? .7 : 1) : 0, .12); E.ru.set(.6 + v / 420); go(E.beatO.frequency, r[1012] > .5 ? v / 56 : 2.2 + v / 90); go(E.streetOut.gain, live ? .75 * max(r[1012] > .5 ? 1 : 0, sat(r[1011] * low)) : 0, .3); go(E.breath.gain, live && inside ? .34 * sat((g - 4.6) / 3.4) : 0, .5);
    // The gun: it is there at once, and its barrels run down when it is let go.
    const gun = live && info.gun && r[12] > 0; if (gun && !was.gun) { gunG = G(0, world); gunG.connect(G(.16, echo)); gunG.connect(street); gunG.gain.setTargetAtTime(inside ? .95 : .66, now, .004); was.gun = 1; if (bufs.has('gun')) { gunS = x.createBufferSource(); gunS.buffer = bufs.get('gun'); gunS.loop = true; gunS.playbackRate.value = about(1, .012); gunS.connect(gunG); gunS.start(); } }
    if (!gun && was.gun) { const [s, a] = [gunS, gunG]; a.gain.setTargetAtTime(0, now, .006); try { s?.stop(now + .06); } catch { /* it had not begun */ } setTimeout(() => a.disconnect(), 400); if (live) play('rundown', { v: inside ? .85 : .62, send: .5 }); gunS = gunG = null; was.gun = 0; }
    // Wheels, gear, and the wave that one draws along when faster than sound.
    const down = live && r[53] > .9 && r[2] < 3.1; if (down && !was.ground && v > 32 && was.gear >= 0) play('chirp', { v: min(1, .35 + v / 160 + max(0, -r[56]) * .05), rate: about(1, .06), send: .15 }); was.ground = down; go(E.wheel.gain, down ? .62 * sat(v / 75) : 0, .06); E.wh.set(.55 + v / 95);
    const gear = r[53]; if (live && was.gear >= 0) { const moves = abs(gear - was.gear) > 1e-4; go(E.gearM.gain, moves ? inside ? .20 : .11 : 0, .04); if (was.moves && !moves) play('clunk', { v: inside ? .7 : .42, rate: gear > .5 ? .94 : 1.08, to: near }); was.moves = moves; } else { go(E.gearM.gain, 0); was.moves = false; } was.gear = live ? gear : -1;
    if (r[3] < .97) was.mach = 0; else if (live && r[3] >= 1 && !was.mach) { was.mach = 1; play('boom', { v: inside ? .38 : .7, rate: k, send: .4 }); push(.3, .6); } if (!live) was.mach = 1;
    // Who passes by: two at most, those that are close and fast against us. Coming they sound higher, going away lower.
    const list = []; if (live) for (let i = 0; i < r[119]; i++) { const o = 120 + i * 10, kind = r[o + 4]; if (kind >= 10 && ![19, 21].includes(kind)) continue; const id = r[o + 7], d = r[o + 3], a = [r[o], r[o + 1], r[o + 2]], b = met.get(id); let sp = 0, vr = 0; if (b && now > b.t) { const e = now - b.t; sp = min(900, hypot(a[0] - b.a[0], a[1] - b.a[1], a[2] - b.a[2]) / e); vr = (d - b.d) / e; b.sp += (sp - b.sp) * min(1, e * 8); b.vr += (vr - b.vr) * min(1, e * 8); sp = b.sp; vr = b.vr; } met.set(id, { a, d, t: now, sp, vr }); list.push([1 / (1 + (d / 85) ** 2) * min(1.4, sp / 150), a, d, vr, kind]); } else met.clear();
    list.sort((a, b) => b[0] - a[0]); E.by.forEach((e, i) => { const l = list[i]; if (!l || l[0] < .004) return go(e.g.gain, 0, .1); const [y, a, d, vr, kind] = l, dop = max(.55, min(1.9, 340 / max(180, 340 + vr))) * (kind > 9 ? .6 : 1); go(e.g.gain, min(1.1, y * 1.25), .04); go(e.p.pan, max(-.9, min(.9, (a[0] * r[64] + a[1] * r[65] + a[2] * r[66]) / max(d, 30))), .05); go(e.f.frequency, 900 + 5200 * y); e.a.set(dop, .04); e.b.set(dop, .04); });
    // A missile that misses by little.
    let close = 1e9, sideOf = 0; for (let i = 0; live && i < r[599]; i++) { const o = 600 + i * 5; if (r[o + 2] > .5) continue; const d = hypot(r[o], r[o + 1], r[o + 4]); if (d < close) { close = d; sideOf = (r[o] * r[64] + r[o + 4] * r[65] + r[o + 1] * r[66]) / max(d, 5); } } if (was.shot < 130 && close > was.shot + 2 && now - (was.passed ?? -9) > .5) { was.passed = now; play(any('pass1', 'pass2'), { v: 1 / (1 + was.shot / 60) + .2, pan: sideOf, rate: about(1.35, .08), send: .2 }); } was.shot = close;
    const own = live && (view < 4 || view > 7), sink = -r[56], pull = own && r[53] < .5 && sink > 12 && r[2] < max(60, sink * 4.2), stall = own && r[975] > .15, soon = own && r[1008] > 0 && r[53] < .5 && r[2] > 4 && v < r[1008] * 1.16;
    go(hold.lock.gain, own && r[21] > 0 ? .085 : 0, .012); go(hold.seek.gain, own && r[21] <= 0 && r[22] > .02 ? .20 : 0, .012); go(hold.warn.gain, live && r[24] < 6000 && r[24] >= 1200 ? .13 : 0, .012); go(hold.near.gain, live && r[24] < 1200 ? .17 : 0, .012); go(hold.stall.gain, stall ? .15 : soon && !pull ? .055 : 0, .012); go(hold.pull.gain, pull && !(r[24] < 1200) ? .42 : 0, .02);
    const n = r[49]; if (n < seen) seen = 0; for (let k = max(seen, n - 32); k < n; k++) { const a = 740 + (k & 31) * 5; event(r[a], r[a + 1], r[a + 2], r[a + 3]); info.on?.(r[a], r[a + 1], r[a + 3]); } seen = n;
  }

  // The music: a pulse of low strings, drums and a line above them that grows with the fight.
  const M = { step: 0, next: 0, heat: 0, tune: 0 }, note = n => 440 * 2 ** ((n - 69) / 12);
  const CH = [[38, [62, 65, 69]], [34, [62, 65, 70]], [41, [60, 65, 69]], [36, [60, 64, 67]], [38, [62, 65, 69]], [43, [62, 67, 70]], [34, [62, 65, 70]], [33, [61, 64, 69]]], LEAD = [[74, 6], [77, 2], [76, 4], [74, 4], [72, 6], [74, 2], [70, 8], [69, 6], [72, 2], [77, 4], [76, 4], [74, 6], [76, 2], [73, 8]];
  let lead = []; { let at = 0; for (const [n, l] of LEAD) { lead[at] = [n, l]; at += l * 2; } }
  function string(n, t, d, v, type = 'sawtooth', cut = 1400) { for (const det of [-7, 6]) { const o = x.createOscillator(), g = x.createGain(), f = x.createBiquadFilter(); o.type = type; o.frequency.value = note(n); o.detune.value = det; f.type = 'lowpass'; f.frequency.setValueAtTime(cut * .5, t); f.frequency.linearRampToValueAtTime(cut, t + d * .4); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v, t + Math.min(.09, d * .3)); g.gain.setTargetAtTime(0, t + d * .8, d * .12); o.connect(f); f.connect(g); g.connect(music); o.start(t); o.stop(t + d * 1.5); } }
  function drum(t, f, d, v, n) { const o = x.createOscillator(), g = x.createGain(); o.frequency.setValueAtTime(f, t); o.frequency.exponentialRampToValueAtTime(f * .4, t + d); g.gain.setValueAtTime(v, t); g.gain.exponentialRampToValueAtTime(.0008, t + d); o.connect(g); g.connect(music); o.start(t); o.stop(t + d); if (n) { const s = x.createBufferSource(), h = x.createGain(), q = x.createBiquadFilter(); s.buffer = noise; q.type = 'highpass'; q.frequency.value = 1500; h.gain.setValueAtTime(n, t); h.gain.exponentialRampToValueAtTime(.0008, t + .13); s.connect(q); q.connect(h); h.connect(music); s.start(t, Math.random() * 2, .2); } }
  function tick() {
    if (!on || x.state !== 'running') return; const S = 60 / 138 / 4; if (M.next < x.currentTime) M.next = x.currentTime + .05;
    while (M.next < x.currentTime + .25) { const t = M.next, k = M.step, bar = k >> 4, i = k & 15, [b, ch] = CH[(bar >> 1) % 8], h = M.heat; if (M.tune) { if (h > .3 || i % 4 === 0) string(b + (i % 4 === 2 ? 12 : 0), t, S * .95, .035 + .035 * h, 'sawtooth', 420 + 700 * h); if (i === 0 && bar % 2 === 0) ch.forEach(n => string(n - 12 * (h < .3), t, S * 31, .022 + .012 * h, 'sawtooth', 900 + 900 * h)); if (h > .25) { if (i % 8 === 0) drum(t, 105, .26, .42 * h); if (i === 4 || i === 12) drum(t, 190, .13, .20 * h, .17 * h); if (h > .6 && i % 2 === 0) drum(t, 400, .02, .01, .045); if (bar % 4 === 3 && i > 9) drum(t, 130 + 14 * (i - 9), .16, .22 * h); } const l = lead[k % 128]; if (l && h > .55) string(l[0], t, S * l[1] * 1.9, .040 * h, 'sawtooth', 2300); } M.step++; M.next += S; }
  }
  beat = setInterval(tick, 60); void beat;
  // `craft` makes the engines of heavy types sound lower.
  return { start, frame, ui, radio, carve, craft(t) { who = max(.80, min(1.20, 1.10 - (t.hull - .8) * .42 + (t.pipes === 1 ? .06 : 0))); }, volume(a, m) { vol = { all: a, music: m }; if (x) { go(out.gain, a); go(music.gain, m * .8); } }, mood(tune, heat) { M.tune = tune; M.heat += (heat - M.heat) * .02; }, hush(v) { if (x) v ? x.suspend() : x.resume(); }, get running() { return on; }, get ready() { return bufs.size + kept.size; },
    // For tests: how often each sound was played, how many are heard now, and how loud something that goes on is.
    told, get voices() { return voices; }, get state() { return x?.state; }, level: n => (hold[n] ?? (n === 'by' ? E.by[0].g : E[n]))?.gain.value ?? 0 };
}

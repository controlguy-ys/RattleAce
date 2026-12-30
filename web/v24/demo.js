// The show: what the renderer can do, without a flight. It tells the flock where to be, moves the eye and the sun,
// makes time stand still and takes the picture apart. The work itself is in src/flock.rs and src/deep.rs.
const RAD = Math.PI / 180, mix = (a, b, t) => a + (b - a) * t, sat = t => Math.max(0, Math.min(1, t)), ease = t => { t = sat(t); return t * t * t * (t * (t * 6 - 15) + 10); }, lerp = (a, b, t) => a.map((v, i) => mix(v, b[i], t));
export const PARTS = ['완성', '거리', '표면 방향', '재질 색', '햇빛', '튄 빛 · 광선 1개', '튄 빛 · 정리 후', '거울 빛', '군무 탐색량'];
const hue = (h, s = .75, v = 1) => { const f = n => { const k = (n + h * 6) % 6; return v - v * s * Math.max(0, Math.min(k, 4 - k, 1)); }; return [f(5), f(3), f(1)]; }, ink = c => c.reduce((a, v, i) => a | Math.round(sat(v) * 255) << i * 8, 0) >>> 0;

// ---------------------------------------------------------------- places for all of them
// Each gives x to the right, y up, z back in metres, and a color.
const rnd = i => { let h = Math.imul(i ^ 0x5bd1e995, 0x9e3779b1); h ^= h >>> 15; h = Math.imul(h, 0x85ebca6b); h ^= h >>> 13; return (h >>> 0) / 4294967296; };
const FORMS = {
  carpet: n => i => { const a = i % 512, b = i >> 9, x = (a - 255.5) * 25 + (b & 1) * 12, z = (b - 127.5) * 34; return [x, 90 * Math.sin(x * .0016) * Math.cos(z * .0021) + 26 * Math.sin(x * .006 + z * .004), z, hue(.52 + .16 * Math.sin(x * .0007 + z * .0009))]; },
  // Many thin layers over one another, as wide as the aircraft that they become.
  pack: n => i => { const a = i % 256, b = (i >> 8) % 128, c = i >> 15; return [(a - 127.5) * 19, (c - 1.5) * 90 + 60 * Math.sin(a * .05 + b * .08), (b - 63.5) * 36, hue(.55)]; },
  // A tube with walls that wind, wide enough to fly through.
  tube: n => i => { const u = i / n, z = (u - .5) * 11000, a = i * 2.399963, k = 300 + 70 * Math.sin(a * 3 + z * .003) + 90 * rnd(i) ** 3, s = 160 * Math.sin(z * .0011); return [Math.cos(a) * k + s, Math.sin(a) * k + 90 * Math.sin(z * .0008), z, hue((z / 5200 + .55 + 9) % 1, .8)]; },
  // One aircraft made of all the others, from the triangles of their own shape.
  jet: (n, g) => {
    const f = new Float32Array(g.memory.buffer, g.at(25), 0).constructor, first = g.span(67), many = g.span(66), t = new f(g.memory.buffer, g.at(25) + first * 48, many * 12), sum = new Float64Array(many + 1);
    for (let k = 0; k < many; k++) { const [a, b, c, d, e, h] = [4, 5, 6, 8, 9, 10].map(j => t[k * 12 + j]); sum[k + 1] = sum[k] + Math.hypot(b * h - c * e, c * d - a * h, a * e - b * d); }
    return i => { const at = (i + .5) / n * sum[many]; let lo = 0, hi = many; while (hi - lo > 1) { const m = lo + hi >> 1; if (sum[m] <= at) lo = m; else hi = m; } let u = rnd(i), v = rnd(i + 7919); if (u + v > 1) { u = 1 - u; v = 1 - v; } const q = j => (t[lo * 12 + j] + t[lo * 12 + 4 + j] * u + t[lo * 12 + 8 + j] * v) * 205, [x, y, z] = [q(0), q(1), q(2)]; return [x, y, z, z > 1200 ? hue(.06, .85) : hue(.55 + .07 * Math.sin(z * .002), .55)]; };
  },
  globe: (n, g, land) => i => {
    // Half of them stand on land, and the sea is close enough that the far side does not show through.
    for (let k = 0; ; k++) { const y = 1 - 2 * rnd(i * 31 + k * 977), a = rnd(i * 17 + k * 6151 + 3) * 2 * Math.PI, lat = Math.asin(y) / RAD, lon = a / RAD - 180, dry = land(lat, lon); if (dry !== (i & 1) > 0 && k < 40) continue; const r = Math.sqrt(1 - y * y), R = dry ? 1650 : 1600; return [r * Math.sin(a) * R, y * R, r * Math.cos(a) * R, dry ? (Math.abs(lat) > 66 ? [.9, .95, 1] : hue(.10 + .16 * rnd(i + 5), .75)) : hue(.60, .88, .42)]; }
  },
  word: n => { const c = new OffscreenCanvas(1400, 260), q = c.getContext('2d', { willReadFrequently: true }); q.font = '800 250px "Saira Condensed", sans-serif'; q.textAlign = 'center'; q.textBaseline = 'middle'; q.fillStyle = '#fff'; q.fillText('RATTLER', 700, 140); const d = q.getImageData(0, 0, 1400, 260).data, on = []; for (let k = 0; k < 1400 * 260; k++) if (d[k * 4 + 3] > 128) on.push(k); return i => { const k = on[Math.floor((i + .5) / n * on.length)], x = k % 1400 + rnd(i) - 700, y = 130 - Math.floor(k / 1400) - rnd(i + 11); return [x * 5, y * 5, (rnd(i + 23) - .5) * 170, hue(.02 + .10 * (y + 130) / 260, .9)]; }; },
};

// ---------------------------------------------------------------- the chapters
// `at` is where the middle of the flock begins and `way` where it heads, in degrees. `eye` and `to` are counted from
// the middle, along its own axes. `u` runs from none to one through the chapter, `t` in seconds.
export const CHAPTERS = [
  { id: 'sea', name: '13만 대', long: 17, form: 'carpet', at: [-9000, 1000, 9000], way: 300, fast: 210, sun: [24, 40, 0], eye: u => [-260 + 520 * u, mix(44, 480, ease(u * 1.2 - .2)), mix(2300, 3900, ease(u))], to: u => [0, mix(20, -120, ease(u)), mix(-900, -600, u)], fov: .52, loose: .05 },
  { id: 'jet', name: '하나가 되다', long: 20, cut: true, first: 'pack', form: 'jet', at: [6000, 5300, 14000], way: 300, fast: 210, eye: u => { const a = mix(.5, 2.5, ease(u)), r = mix(4600, 3000, ease(u)); return [Math.sin(a) * r, mix(1300, 500, u), Math.cos(a) * r]; }, to: () => [0, 0, 0], sun: [17, 70, 0], fov: .52 },
  { id: 'free', name: '자유 비행', long: 16, form: 'jet', loose: 1, eye: u => { const a = 2.5 + .9 * u, r = mix(3000, 1050, ease(u)); return [Math.sin(a) * r, mix(500, 90, ease(u)), Math.cos(a) * r]; }, to: () => [0, 60, 0], sun: [12, 82, 0], fov: .55, wide: 430, flow: 120 },
  { id: 'still', name: '시간 정지', long: 12, stop: true, form: 'jet', loose: 1, sun: [12, 82, 0], fov: .55, wide: 430, flow: 120 },
  { id: 'parts', name: '화면 분해', long: 21, cut: true, form: 'carpet', parts: true, at: [1600, 760, 16500], way: 0, fast: 130, eye: u => [mix(-420, 300, u), mix(60, 130, u), mix(1500, 1100, u)], to: u => [mix(-100, 60, u), -60, 200], sun: [26, 120, 0], fov: .55 },
  { id: 'tube', name: '해가 지다', long: 20, cut: true, form: 'tube', glow: .34, at: [-9000, 1050, 12000], way: 300, fast: 190, eye: u => { const z = mix(6400, -4300, u ** .9); return [160 * Math.sin(z * .0011), 90 * Math.sin(z * .0008) + 10, z]; }, to: u => { const z = mix(6400, -4300, u ** .9) - 700; return [160 * Math.sin(z * .0011), 90 * Math.sin(z * .0008), z]; }, sun: [1.5, 300, .8], fov: .72, lean: u => .5 * Math.sin(u * 7) },
  { id: 'globe', name: '지구', long: 21, cut: true, form: 'globe', cover: -.3, glow: .8, spin: -.07, turn: 5.74, hollow: 1650, at: [1600, 2350, 21500], way: 0, fast: 170, sun: [-4, 250, 1], eye: u => { const a = mix(-.5, .55, ease(u)); return [Math.sin(a) * 5200, mix(-1500, 500, ease(u)), Math.cos(a) * 5200]; }, to: u => [0, mix(-250, 0, u), 0], fov: .55 },
  { id: 'word', name: 'RATTLER', long: 20, form: 'word', cover: -.3, glow: .8, spin: 0, sun: [-3, 250, 1], eye: u => { const a = mix(.75, 0, ease(u * 1.3)); return [Math.sin(a) * 6400, mix(350, 0, ease(u * 1.3)), Math.cos(a) * 6400]; }, to: () => [0, 0, 0], fov: .5 },
];

export function makeDemo({ g, card, land, forget, changed = () => {} }) {
  const S = new Float32Array(g.memory.buffer, g.at(63), 48), N = g.span(65), made = new Map(); let at = -1, t = 0, mid = [0, 0, 0], way = 0, was = null, cam = null, frozen = false, waits = false, part = 0, edge = 1, drag = [0, 0], look = [0, 0], form = '', still = 0, paths = 0, stride = 2, spin = 0, all = true, sun = [20, 40, 0], from = null, glow = 0, loose = 0, cover = 0, then = false;
  const goals = k => { let a = made.get(k); if (!a) { a = new Float32Array(N * 4); const u = new Uint32Array(a.buffer), f = FORMS[k](N, g, land); const all = Array.from({ length: N }, (_, i) => f(i)), W = 512;
      // Everybody's number stands for about the same part of every shape, so that from one to the next nobody crosses all the others.
      all.sort((p, q) => p[2] - q[2]); for (let r = 0; r < N; r += W) { const row = all.slice(r, r + W).sort((p, q) => p[0] - q[0]); for (let i = 0; i < W; i++) { const q = row[i], at = (r + i) * 4; a[at] = q[0]; a[at + 1] = q[1]; a[at + 2] = q[2]; u[at + 3] = ink(q[3]); } } made.set(k, a); } return a; };
  const world = p => { const [c, s] = [Math.cos(way * RAD), Math.sin(way * RAD)]; return [p[0] * c - p[2] * s, p[1], p[0] * s + p[2] * c]; };
  const demo = {
    get at() { return at; }, get part() { return part; }, get frozen() { return frozen; }, get still() { return still; }, get paths() { return Math.max(1, Math.round(paths)); }, get count() { return N; }, get tris() { return N * g.span(66); }, get chapter() { return CHAPTERS[at]; }, get all() { return all; },
    // All places for everybody are worked out before it begins, so that no chapter halts.
    async ready(tell = () => {}) { const all = [...new Set(CHAPTERS.flatMap(c => [c.first, c.form]))].filter(Boolean); for (const [i, k] of all.entries()) { goals(k); tell((i + 1) / all.length); await new Promise(r => setTimeout(r)); } },
    go(n, whole = all) {
      // Time can only stop for those who fly, so that chapter begins a little before.
      then = false; if (CHAPTERS[n]?.stop && at !== n - 1) { demo.go(n - 1, whole); t = 6; then = true; return; }
      const c = CHAPTERS[(n + CHAPTERS.length) % CHAPTERS.length], cut = at < 0 || c.cut || n !== at + 1; all = whole; at = (n + CHAPTERS.length) % CHAPTERS.length; t = 0; part = 0; edge = 1; look = [0, 0]; was = cut ? null : cam; from = cut ? null : { sun, glow, loose, cover };
      if (cut) { let k = at; while (!CHAPTERS[k].at) k--; const q = CHAPTERS[k]; mid = [...q.at]; way = q.way; S[3] = 1; card.flock.fresh = true; forget(); spin = c.turn ?? 0; }
      if (form !== c.form && !cut) spin = c.turn ?? 0; if (form !== c.form || cut) { form = cut && c.first || c.form; card.goals(goals(form)); } demo.freeze(!!c.stop, true); card.flock.on = true; changed();
    },
    freeze(on, own = false) { frozen = on; waits = !own; still = 0; if (!on) { if (card.still) forget(); card.still = waits = false; S[35] = 0; } changed(); },
    show(k) { part = k; edge = 1; all = false; changed(); },
    turn(dx, dy) { look[0] -= dx * .005; look[1] = Math.max(-1.2, Math.min(1.2, look[1] + dy * .004)); if (frozen && still > 3) { still = 0; } },
    stop() { at = -1; S.fill(0); card.flock.on = card.still = false; card.part = 0; form = ''; frozen = false; cam = null; },
    // Goes on by `dt` seconds. Gives how much time passes for everybody else.
    frame(dt) {
      const c = CHAPTERS[at]; if (!frozen || !waits) t += dt; if (t > (then ? 11 : c.long)) { if (all || then) demo.go(at + 1); else t = c.long; return demo.frame(0); }
      if (form !== c.form && t > 2) { form = c.form; card.goals(goals(form)); }
      const u = t / c.long, k = Math.max(0, at), flying = !frozen, fast = c.fast ?? CHAPTERS.slice(0, k).reverse().find(q => q.fast)?.fast ?? 200, dir = [Math.sin(way * RAD), 0, -Math.cos(way * RAD)];
      if (flying) { mid = mid.map((v, i) => v + dir[i] * fast * dt); spin += (c.spin ?? 0) * dt; }
      const q = from ? ease(t / 9) : 1; sun = from ? lerp(from.sun, c.sun, ease(t / Math.max(8, c.long * .8))) : c.sun; glow = from ? mix(from.glow, c.glow ?? 0, q) : c.glow ?? 0; loose = from ? mix(from.loose, c.loose ?? 0, sat(t / 2.5)) : c.loose ?? 0;
      cover = from ? mix(from.cover, c.cover ?? 0, sat(t / 6)) : c.cover ?? 0;
      if (c.eye && !(frozen && cam)) { const f = p => world(p); let e = { eye: f(c.eye(u, t)), to: f(c.to(u, t)), fov: c.fov, lean: c.lean?.(u) ?? 0 }; if (was) { const m = ease(t / 5); e = { eye: lerp(was.eye, e.eye, m), to: lerp(was.to, e.to, m), fov: mix(was.fov, e.fov, m), lean: mix(was.lean, e.lean, m) }; } cam = e; }
      // The hand turns the eye about what it looks at.
      let d = cam.eye.map((v, i) => v - cam.to[i]); { const r = Math.hypot(...d), a = Math.atan2(d[0], d[2]) + look[0], b = Math.max(-1.45, Math.min(1.45, Math.asin(d[1] / r) + look[1])); d = [Math.sin(a) * Math.cos(b) * r, Math.sin(b) * r, Math.cos(a) * Math.cos(b) * r]; }
      const eye = d.map((v, i) => mid[i] + cam.to[i] + v); eye[1] = Math.max(eye[1], 25); const a = way * RAD + spin, [x, z] = [[Math.cos(a), 0, Math.sin(a)], [-Math.sin(a), 0, Math.cos(a)]];
      S.set([1, loose, glow, S[3], ...mid, ...dir.map(v => v * fast), ...x, 0, 1, 0, ...z, c.wide ?? 900, c.flow ?? 150], 0); S.set([1, ...eye, ...d.map(v => -v), cam.lean, cam.fov], 24); S.set([1, ...sun, cover], 36); S[42] = form === c.form ? c.hollow ?? 0 : 0;
      if (c.parts) { const n = PARTS.length - 1, v = u * n * 1.02, j = Math.min(n - 1, Math.floor(v)); part = j + 1; edge = ease((v - j) * 2.2); if (v >= n) part = 0; } S[33] = part; S[34] = edge; card.part = part;
      // Points take turns, the more of them the longer a picture takes.
      if (frozen && card.deep) { still++; paths = still === 1 ? 1 : paths + 1 / stride; if (still % 6 === 0 && card.ms.deep > 75 && stride < 8) stride++; card.still = true; S[35] = still; S[41] = stride; } else { card.still = false; S[35] = 0; stride = 2; }
      return frozen ? 0 : dt;
    },
    after() { S[3] = 0; },
  };
  return demo;
}

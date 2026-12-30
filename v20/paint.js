// Paints the pictures that Rattle's surfaces read: the skins of the aircraft, the lettering of the cockpit, and,
// while the game runs, its displays. Lines are drawn here because browsers have fonts.
const PX = 51.2, W = 2048, H = 1024;
const make = (w, h) => { const c = new OffscreenCanvas(w, h), g = c.getContext('2d', { willReadFrequently: true }); return g; };
let seed = 7; const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }, between = (a, b) => a + (b - a) * rnd();

// Colors of each type, in the order of src/hangar.rs: from above, from below, from the side, a darker shade, the nose, the fins where they differ, and an accent.
const LOOKS = [
  { top: '#99a0a4', low: '#b9bfc1', mid: '#a2a9ad', dark: '#8a9196', nose: '#8d9397', fin: '#1f2328', accent: '#d8a21e', how: 'plain' }, { top: '#7a8893', low: '#8e9ba4', mid: '#82909b', dark: '#53667a', nose: '#6a7782', accent: '#2f6fa8', how: 'soft' },
  { top: '#66727a', low: '#9ba5aa', mid: '#8a959b', dark: '#4f5a62', nose: '#5a6368', accent: '#b8402a', how: 'soft' }, { top: '#79838a', low: '#98a1a7', mid: '#8a949b', dark: '#5f6a72', nose: '#6d757b', accent: '#c4501f', how: 'soft' },
  { top: '#8b9297', low: '#9aa1a5', mid: '#8b9297', dark: '#666f77', nose: '#7f868b', accent: '#39464f', how: 'soft' }, { top: '#6f767a', low: '#7a8185', mid: '#72797d', dark: '#8f979b', nose: '#767d81', accent: '#40474b', how: 'edges' },
  { top: '#87958f', low: '#a7b4b8', mid: '#93a19e', dark: '#566a5c', nose: '#5d6d62', accent: '#a8281e', how: 'soft' }, { top: '#8d959a', low: '#b3bbbe', mid: '#979fa4', dark: '#7f878c', nose: '#474d52', accent: '#a8281e', how: 'plain' },
  { top: '#4a5c6c', low: '#a3bccb', mid: '#5c7082', dark: '#37475699', nose: '#d5d9d9', accent: '#c23a24', how: 'soft' }, { top: '#92a3af', low: '#c2ced5', mid: '#a3b3be', dark: '#50667a', nose: '#aab6be', accent: '#1f4f86', how: 'pixel' },
  { top: '#59697a', low: '#8fa0ae', mid: '#7d8c99', dark: '#33424f', nose: '#a3adb4', accent: '#c9a227', how: 'splinter' },
  { top: '#6f7a58', low: '#a9b9c2', mid: '#7d8768', dark: '#4a4434', nose: '#4e5a48', accent: '#c23a24', how: 'soft' }, { top: '#a08a62', low: '#b7c3c9', mid: '#a5946f', dark: '#5d6b45', nose: '#7d8478', accent: '#d8a21e', how: 'soft' },
  { top: '#3a4048', low: '#7f8b94', mid: '#4a525b', dark: '#262b31', nose: '#dfe2e2', fin: '#2a2f36', accent: '#e0523a', how: 'plain' }, { top: '#76848f', low: '#a4b1b9', mid: '#85929b', dark: '#46535f', nose: '#5d6972', accent: '#c9a227', how: 'pixel' },
  { top: '#4f7482', low: '#a6c4cc', mid: '#5f8591', dark: '#2f4a56', nose: '#e3e6e4', accent: '#c23a24', how: 'splinter' }, { top: '#5d666c', low: '#6f787e', mid: '#646d73', dark: '#83909a', nose: '#737c82', accent: '#7fa8c4', how: 'edges' },
  { top: '#4c6170', low: '#7f95a1', mid: '#587080', dark: '#33454f', nose: '#8e9a9f', accent: '#e8e4d2', how: 'soft' },
];
export const fit = T => Math.min(1, 7.4 / (T.tx + .1), 9.85 / Math.max(-T.nose, T.tail, T.ft, T.pz + .9));
function skin(type, foe, T) {
  const P = LOOKS[type], kind = foe ? 1 : 0, F = fit(T); seed = type === 3 ? 11 : type === 10 ? 108 : 11 + type * 97; const c = make(W, H), r = make(W, H), mix = (a, b, t) => a + (b - a) * t;
  r.fillStyle = 'rgb(120,120,120)'; r.fillRect(0, 0, W, H);
  // Each view is drawn in metres; `at` moves into it.
  const views = { top: [0, 384, 768], low: [768, 384, 768], right: [1536, 1.2 * PX * F, 256], left: [1792, 1.2 * PX * F, 256] };
  const at = (v, f, both = true) => { const [x, o, w] = views[v]; for (const g of both ? [c, r] : [c]) { g.save(); g.beginPath(); g.rect(x, 0, w, H); g.clip(); g.translate(x + o, H / 2); g.scale(PX * F, PX * F); f(g, g === c); g.restore(); } };
  const base = { top: P.top, low: P.low, right: P.mid, left: P.mid }, finTop = T.vy + T.vh * Math.cos(T.lean), wing = t => { const x = mix(T.rx, T.tx, t), l = mix(T.rl, T.tl, t), e = mix(T.rt, T.tt, t); return [x, l, e]; };
  for (const v in views) at(v, g => { g.fillStyle = base[v]; g.fillRect(-13, -14, 26, 28); }, false);
  const shape = (g, pts) => { g.beginPath(); pts.forEach(([x, z], i) => i ? g.lineTo(x, z) : g.moveTo(x, z)); g.closePath(); g.fill(); }, blur = 7 * F;
  if (P.how === 'splinter') {
    for (const v of ['top', 'right', 'left']) at(v, g => { for (let i = 0; i < 34; i++) { const x = between(-7, 7), z = between(-10, 10), s = between(1.0, 3.4), a = between(-.7, .7); g.fillStyle = [P.dark, P.mid, '#46586a', '#a9b6bf'][i % 4]; g.save(); g.translate(x, z); g.rotate(a); shape(g, [[-s * .5, -s], [s * .35, -s * .7], [s * .6, s * .5], [-s * .2, s]]); g.restore(); } }, false);
  } else if (P.how === 'pixel') {
    // Patches with stepped edges, dark towards the middle and the leading edges.
    for (const v of ['top', 'right', 'left']) at(v, g => { const q = .34, n = (i, j) => { let h = Math.imul(i * 73856093 ^ j * 19349663, 0x5bd1e995); h ^= h >>> 13; h = Math.imul(h, 0x5bd1e995); return ((h ^ h >>> 15) >>> 0) / 4294967296; }, m = (x, z) => { const i = Math.floor(x), j = Math.floor(z), u = x - i, w = z - j; return mix(mix(n(i, j), n(i + 1, j), u), mix(n(i, j + 1), n(i + 1, j + 1), u), w); }; for (let x = -9; x < 9; x += q) for (let z = -11; z < 11; z += q) { const e = m(x * .42 + 3, z * .30) + (n(Math.round(x / q), Math.round(z / q)) - .5) * .30; if (e > .56) { g.fillStyle = e > .74 ? '#3f5466' : P.dark; g.fillRect(x, z, q + .01, q + .01); } } }, false);
  } else if (P.how === 'edges') {
    // Paler bands along every edge and joint.
    for (const v of ['top', 'low']) at(v, g => { g.strokeStyle = P.dark; g.globalAlpha = .75; g.lineWidth = .26; for (const s of [-1, 1]) { g.beginPath(); [[T.g0x, T.g0z], [T.g1x, T.g1z], [T.rx, T.rl], [T.tx, T.tl], [T.tx, T.tt], [T.rx, T.rt]].forEach(([x, z], i) => i ? g.lineTo(x * s, z) : g.moveTo(x * s, z)); g.stroke(); g.beginPath(); [[T.ex, T.el], [T.fx, T.fl], [T.fx, T.ft], [T.ex, T.et], [T.ex, T.el]].forEach(([x, z], i) => i ? g.lineTo(x * s, z) : g.moveTo(x * s, z)); g.stroke(); } g.lineWidth = .16; for (const z of [-3.4, -.4, 2.6]) { g.beginPath(); g.moveTo(-1.7, z); g.lineTo(-.8, z - .35); g.lineTo(0, z); g.lineTo(.8, z - .35); g.lineTo(1.7, z); g.stroke(); } g.globalAlpha = 1; }, false);
  } else if (P.how === 'soft') {
    // Two soft-edged shades: the darker one over the back, the middle of the wings and the tailplanes.
    const [a, al, ae] = wing(.12), [m, ml, me] = wing(.55), [t, tl, te] = wing(1);
    at('top', g => { g.filter = `blur(${blur}px)`; g.fillStyle = P.dark; for (const s of [-1, 1]) { shape(g, [[a * .42 * s, al - 1.7], [a * s, al - .4], [m * s, ml - .3], [(t + .2) * s, tl - .1], [(t + .2) * s, te + .2], [m * s, mix(ml, me, .8)], [a * s, mix(al, ae, .45)]]); shape(g, [[T.ex * s, T.el], [T.fx * s * 1.03, T.fl], [T.fx * s * 1.03, T.ft + .1], [(T.ex + .3) * s, mix(T.el, T.et, .85)]]); } shape(g, [[-.6, -4], [.6, -4], [1.2, 2], [.9, 8], [-.9, 8], [-1.2, 2]]); g.filter = 'none'; }, false);
    for (const v of ['right', 'left']) at(v, g => { g.filter = `blur(${blur}px)`; g.fillStyle = P.dark; shape(g, [[mix(T.vy, finTop, .34), T.vl], [finTop + .3, T.wl - .5], [finTop + .3, T.wt + .4], [mix(T.vy, finTop, .45), T.vt + .2]]); g.filter = 'none'; }, false);
  }
  if (P.fin) for (const v of ['right', 'left']) at(v, g => { g.fillStyle = P.fin; g.fillRect(T.vy + .55, T.vl - .8, 6, T.wt - T.vl + 2); }, false);
  // Radome, and darker edges of the wings.
  for (const v in views) at(v, (g, color) => { g.fillStyle = color ? P.nose : 'rgb(150,150,150)'; g.fillRect(-3, -14, 7, 14 + T.nose + 1.80); });
  // Panels. A piece of skin is cut in two again and again, seldom in the middle, until the pieces are small enough. `m` lays
  // them along the frames of the wing or the body, so that joints follow its edges. Left and right are alike, as they are built.
  const cut = (g, color, m, u0, u1, v0, v1, least, deep = 9) => {
    const len = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]), um = (u0 + u1) / 2, vm = (v0 + v1) / 2, lu = len(m(u0, vm), m(u1, vm)), lv = len(m(um, v0), m(um, v1)), big = Math.max(lu, lv), [stay, turn, part] = [between(0, 1), between(.65, 1.5), between(.26, .74)];
    if (deep && big > least && (big > least * 3 || stay > .20)) { if (lu * turn > lv) { const u = mix(u0, u1, part); cut(g, color, m, u0, u, v0, v1, least, deep - 1); cut(g, color, m, u, u1, v0, v1, least, deep - 1); } else { const v = mix(v0, v1, part); cut(g, color, m, u0, u1, v0, v, least, deep - 1); cut(g, color, m, u0, u1, v, v1, least, deep - 1); } return; }
    const p = [m(u0, v0), m(u1, v0), m(u1, v1), m(u0, v1)], [tone, ink, rivets, door, x, y, w, h] = [between(-.055, .055), between(.20, .58), between(0, 1), between(0, 1), between(.35, .65), between(.35, .65), between(.22, .5), between(.22, .5)];
    const path = () => { g.beginPath(); p.forEach(([x, z], i) => { if (P.how === 'edges' && i % 2) { const [px, pz] = p[i - 1], n = Math.max(1, Math.round(len(p[i], p[i - 1]) / .34)); for (let k = 1; k <= n; k++) { g.lineTo(px + (x - px) * (k - .5) / n, pz + (z - pz) * (k - .5) / n - .09); g.lineTo(px + (x - px) * k / n, pz + (z - pz) * k / n); } } else i ? g.lineTo(x, z) : g.moveTo(x, z); }); g.closePath(); };
    path(); g.fillStyle = color ? (tone > 0 ? `rgba(255,255,255,${tone})` : `rgba(0,0,0,${-tone * 1.4})`) : `rgba(${tone > 0 ? '255,255,255' : '0,0,0'},${Math.abs(tone) * 2.2})`; g.fill(); if (!color) return;
    const dark = q => kind ? `rgba(12,18,24,${q})` : `rgba(20,24,28,${q})`, o = m(mix(u0, u1, x), mix(v0, v1, y)); g.strokeStyle = dark(ink); g.lineWidth = mix(.011, .019, ink); path(); g.stroke();
    if (rivets < .34) { g.fillStyle = dark(.24); for (let i = 0; i < 4; i++) { const [q, r] = [p[i], p[(i + 1) % 4]], l = len(q, r); for (let s = .07; s < l; s += .095) g.fillRect(mix(q[0], r[0], s / l) + (o[0] - q[0]) * .05, mix(q[1], r[1], s / l) + (o[1] - q[1]) * .05, .014, .014); } }
    const s = Math.min(lu, lv); if (door < .20 && s > .34) { // A hatch with round corners, or the cap of a tank.
      const dw = Math.min(lu * w, .62), dh = Math.min(lv * h, .85); g.strokeStyle = dark(.62); g.lineWidth = .016; g.fillStyle = door < .10 ? 'rgba(255,255,255,.05)' : 'rgba(0,0,0,.07)'; g.beginPath(); g.roundRect(o[0] - dw / 2, o[1] - dh / 2, dw, dh, Math.min(dw, dh) * .28); g.fill(); g.stroke();
    } else if (door > .84 && s > .22) { g.strokeStyle = dark(.55); g.lineWidth = .014; g.beginPath(); g.arc(o[0], o[1], mix(.035, .085, w * 2 - .44), 0, 7); g.stroke(); }
  };
  const [n0, end] = [T.nose + 1.85, Math.max(T.tail, T.pz) + .1], X = T.rx + .1, flat = s => (x, z) => [x * s, z], lie = (s, a, b) => (t, q) => [mix(a[0], b[0], t) * s, mix(mix(a[1], b[1], t), mix(a[2], b[2], t), q)], W0 = [T.rx, T.rl, T.rt], W1 = [T.tx + .05, T.tl, T.tt];
  for (const v of ['top', 'low']) at(v, (g, color) => { for (const s of [-1, 1]) { seed = 40 + (v === 'top') + type * 9; cut(g, color, flat(s), 0, 1.1, n0, end, .95); cut(g, color, flat(s), 1.1, X, -4, T.pz + .6, .80);
    // The wing: what moves in front, the box behind it, and the flaps.
    cut(g, color, lie(s, W0, W1), 0, 1, 0, .15, 2.4, 2); cut(g, color, lie(s, W0, W1), 0, 1, .15, .74, .92); cut(g, color, lie(s, W0, W1), 0, 1, .74, 1, 1.7, 3); cut(g, color, lie(s, [T.ex, T.el, T.et], [T.fx, T.fl, T.ft]), 0, 1, 0, 1, 1.0, 5); } });
  for (const v of ['right', 'left']) at(v, (g, color) => { seed = 77 + type * 5; cut(g, color, flat(1), -1.15, 1.0, n0, end, .85); cut(g, color, lie(1, [Math.min(1.0, T.vy + .3), T.vl, T.vt], [finTop, T.wl, T.wt]), 0, 1, 0, .70, .80); cut(g, color, lie(1, [Math.min(1.0, T.vy + .3), T.vl, T.vt], [finTop, T.wl, T.wt]), 0, 1, .70, 1, 1.5, 2); });
  // Grime that the air has drawn out behind joints, and soot of the gun.
  for (const v in views) at(v, (g, color) => { for (let i = 0; i < 520; i++) { const x = between(-7, 7), z = between(-8, 8.5), l = between(.2, 1.3), a = between(.015, .07), q = g.createLinearGradient(0, z, 0, z + l); const t = color ? '16,15,14' : '255,255,255'; q.addColorStop(0, `rgba(${t},${a * (color ? 1 : 1.8)})`); q.addColorStop(1, `rgba(${t},0)`); g.fillStyle = q; g.fillRect(x, z, between(.02, .10), l); } });
  if (T.seen > .8) at('right', g => { const q = g.createLinearGradient(0, -3.6, 0, -1.0); q.addColorStop(0, 'rgba(10,9,8,.55)'); q.addColorStop(1, 'rgba(10,9,8,0)'); g.fillStyle = q; g.fillRect(.30, -3.6, .35, 2.6); }, false);
  for (const v in views) at(v, (g, color) => { const z = T.pz - 1.75, q = g.createLinearGradient(0, z, 0, z + 2); q.addColorStop(0, 'rgba(48,42,38,0)'); q.addColorStop(1, color ? 'rgba(48,42,38,.55)' : 'rgba(210,210,210,.5)'); g.fillStyle = q; if (v === 'top' || v === 'low') for (const s of T.px ? [-1, 1] : [1]) g.fillRect(s * T.px - .62, z, 1.24, 2.6); else g.fillRect(-1.2, z, 1.5, 2.6); });
  // Marks. The nose is up in these pictures, so words on the sides are turned to read along the body.
  const sign = (g, x, z, s) => { g.save(); g.translate(x, z); g.scale(s, s); g.lineWidth = .11; g.strokeStyle = kind ? 'rgba(150,24,20,.85)' : 'rgba(38,46,54,.85)'; g.beginPath(); g.arc(0, 0, .5, 0, 7); g.stroke(); g.fillStyle = g.strokeStyle; g.beginPath(); if (kind) { for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4 - Math.PI / 8, r = i % 2 ? .13 : .42; g.lineTo(Math.cos(a) * r, Math.sin(a) * r); } } else { g.moveTo(0, -.36); g.lineTo(.32, .20); g.lineTo(-.32, .20); } g.fill(); g.restore(); };
  const [wx, wl, we] = wing(.5), wz = mix(wl, we, .40), big = Math.min(1.35, (we - wl) * .33); at('top', g => { sign(g, -wx, wz, big); g.fillStyle = 'rgba(38,46,54,.75)'; g.font = `700 ${big * .78}px "Saira Condensed", Arial Narrow, sans-serif`; g.textAlign = 'center'; if (!kind) { g.fillText('RT', wx, wz + big * .3); } }, false);
  at('low', g => { sign(g, wx, wz, big); }, false);
  const words = (v, f) => at(v, g => { g.save(); if (v === 'right') { g.rotate(-Math.PI / 2); g.scale(1, 1); f(g, (z, y) => [-z, y], 1); } else { g.rotate(-Math.PI / 2); g.scale(-1, 1); f(g, (z, y) => [z, y], -1); } g.restore(); }, false);
  // On a side view the height runs to the right, so a turn by a quarter puts letters upright.
  const u = .42, fz = mix(mix(T.vl, T.wl, u), mix(T.vt, T.wt, u), .70), fy = mix(T.vy, finTop, u), east = type > 5 && type < 10, ink = P.fin ? 'rgba(226,228,224,.92)' : 'rgba(36,42,48,.9)', size = Math.min(.88, (mix(T.vt, T.wt, u) - mix(T.vl, T.wl, u)) * .29);
  for (const v of ['right', 'left']) words(v, (g, q) => {
    const text = (s, z, y, size, color, weight = 700) => { g.font = `${weight} ${size}px "Saira Condensed", Arial Narrow, sans-serif`; g.fillStyle = color; g.textAlign = 'center'; g.save(); const [a, b] = q(z, y); g.translate(a, b); g.scale(1, -1); g.fillText(s, 0, 0); g.restore(); };
    if (kind) { text(['41', '23', '65', '12', '80', '35', '57', '91', '08', '51', '41'][type], T.nose + 3.35, -.12, .48, 'rgba(180,30,24,.92)'); text('9', fz, fy - .2, size * 1.1, P.fin ? ink : 'rgba(200,160,40,.9)'); return; }
    if (east) { text('07', T.nose + 3.5, -.14, .56, type === 8 ? 'rgba(235,238,238,.9)' : 'rgba(30,60,110,.9)'); text('RT', fz, fy, size, type === 8 ? 'rgba(225,230,232,.85)' : ink); }
    else { text('RT', fz, fy, size, ink); text('07 · 114', fz - .2, fy - size * .42, size * .31, ink); text('114', T.nose + 2.4, -.16, .40, 'rgba(36,42,48,.9)'); }
    text('RESCUE', -4.7, .02, .10, 'rgba(210,175,40,.95)'); text('DANGER  JET INTAKE', -2.0, -.72, .085, 'rgba(170,40,30,.9)'); text('NO STEP', .8, .30, .08, 'rgba(40,46,52,.8)');
  });
  // Color at the tips of the fins.
  for (const v of ['right', 'left']) at(v, g => { g.fillStyle = P.accent; g.fillRect(finTop - .38, T.wl - 2, .20, 7); g.fillStyle = kind ? '#1c242b' : '#23282d'; g.fillRect(finTop - .18, T.wl - 2, 1, 7); if (!kind && !east) { g.fillStyle = P.accent; for (let i = 0; i < 5; i++) shape(g, [[finTop - .74, T.wl - .05 + i * .30], [finTop - .62, T.wl - .21 + i * .30], [finTop - .50, T.wl - .05 + i * .30], [finTop - .62, T.wl + .11 + i * .30]]); } }, false);
  const p = c.getImageData(0, 0, W, H).data, e = r.getImageData(0, 0, W, H).data; for (let i = 3; i < p.length; i += 4) p[i] = e[i - 1]; return p;
}

function pit() {
  seed = 5; const N = 1024, c = make(N, N), l = make(N, N); c.fillStyle = '#3a4044'; c.fillRect(0, 0, N, N); l.fillStyle = '#000'; l.fillRect(0, 0, N, N);
  const S = N / .92, X = u => (u + .46) * S, Y = v => (.30 - v) * S;
  for (let i = 0; i < 9000; i++) { c.fillStyle = `rgba(${rnd() > .5 ? '255,255,255' : '0,0,0'},.05)`; c.fillRect(rnd() * N, rnd() * N, 1.6, 1.6); }
  const text = (s, x, y, size = 9, color = '#d9ddd2', align = 'center') => { for (const g of [c, l]) { g.font = `600 ${size}px "Saira Condensed", Arial Narrow, sans-serif`; g.textAlign = align; g.fillStyle = g === c ? color : '#fff'; g.fillText(s, x, y); } };
  const plate = (x, y, w, h) => { c.fillStyle = 'rgba(255,255,255,.028)'; c.fillRect(x, y, w, h); c.strokeStyle = 'rgba(0,0,0,.65)'; c.lineWidth = 1.6; c.strokeRect(x, y, w, h); c.strokeStyle = 'rgba(255,255,255,.09)'; c.lineWidth = 1; c.strokeRect(x + 1.5, y + 1.5, w - 3, h - 3); for (const [a, b] of [[6, 6], [w - 6, 6], [6, h - 6], [w - 6, h - 6]]) { c.fillStyle = '#15171a'; c.beginPath(); c.arc(x + a, y + b, 3.1, 0, 7); c.fill(); c.strokeStyle = '#565b60'; c.beginPath(); c.moveTo(x + a - 2, y + b - 1); c.lineTo(x + a + 2, y + b + 1); c.stroke(); } };
  plate(X(-.44), Y(.185), X(-.135) - X(-.44), Y(.092) - Y(.185)); plate(X(-.13), Y(.195), X(.13) - X(-.13), Y(.128) - Y(.195)); plate(X(.135), Y(.185), X(.44) - X(.135), Y(.092) - Y(.185));
  plate(X(-.425), Y(.075), X(-.365) - X(-.425), Y(-.115) - Y(.075)); plate(X(.365), Y(.075), X(.425) - X(.365), Y(-.115) - Y(.075));
  ['MASTER', 'NAV', 'ANTI COL', 'HMD', 'IFF', 'DATA', 'TACAN', 'ECM', 'FUEL'].forEach((s, k) => text(s, X(-.110 + .0275 * k), Y(.177), 6.8)); ['ARM', 'ON', 'BRT', 'ON', 'M4', 'LINK', 'T/R', 'XMT', 'NORM'].forEach((s, k) => text(s, X(-.110 + .0275 * k), Y(.137), 6.4));
  ['GEAR', 'HOOK', 'LIGHT', 'JETT'].forEach((s, k) => { text(s, X(-.395), Y(.045 - .04 * k + .019), 7.5); }); ['BATT', 'APU', 'PITOT', 'DEICE'].forEach((s, k) => { text(s, X(.395), Y(.045 - .04 * k + .019), 7.5); });
  text('ADI', X(-.395), Y(.168), 7.5); text('ALT', X(.395), Y(.168), 7.5); text('CAS', X(-.175), Y(.176), 7.5); text('WARN', X(.230), Y(.170), 7.5);
  // Consoles: modules with their names, seen along the length of each.
  for (let n = 0; n < 2; n++) { const x0 = (.02 + .49 * n) * N, w = .47 * N, y0 = .7 * N, h = .10 * N; c.fillStyle = '#4b5256'; c.fillRect(x0, y0, w, h); const names = n ? ['SENSOR', 'STORES', 'CHAFF', 'LIGHTING', 'AIR COND', 'OXYGEN'] : ['FCS GAIN', 'FUEL', 'COMM 1', 'COMM 2', 'EPU', 'TEST']; for (let k = 0; k < 6; k++) { const m = w / 6.32; plate(x0 + k * m + 2, y0 + 2, m - 4, h - 4); text(names[k], x0 + (k + .5) * m, y0 + 11, 8); for (let i = 0; i < 3; i++) text(['OFF', 'STBY', 'ON'][i], x0 + (k + .22 + i * .28) * m, y0 + h - 6, 5.6); } }
  [['ENG L', '#c0291c'], ['ENG R', '#c0291c'], ['HYD', '#c98a12'], ['FCS', '#c98a12'], ['OXY', '#c98a12'], ['CANOPY', '#c0291c']].forEach(([s, q], k) => { const x = (.55 + .07 * k) * N, y = .945 * N; c.fillStyle = '#1b0f0c'; c.fillRect(x, y, .06 * N, .05 * N); c.font = '700 17px "Saira Condensed", Arial Narrow, sans-serif'; c.textAlign = 'center'; c.fillStyle = q; c.globalAlpha = .5; c.fillText(s, x + .03 * N, y + 32); c.globalAlpha = 1; });
  const a = c.getImageData(0, 0, N, N).data, b = l.getImageData(0, 0, N, N).data; for (let i = 3; i < a.length; i += 4) a[i] = 255 - b[i - 3]; return a;
}

const done = new Map(), little = new Map();
// The same picture half as wide and high, for friends who fly other types.
function halve(p) {
  const q = new Uint8Array(W * H); for (let y = 0, o = 0; y < H; y += 2) for (let x = 0; x < W; x += 2) { const a = (y * W + x) * 4, b = a + W * 4; for (let i = 0; i < 4; i++) q[o++] = p[a + i] + p[a + 4 + i] + p[b + i] + p[b + 4 + i] + 2 >> 2; } return q;
}
// Paints the aircraft in the places that `which` names, one bit for each. Gives the stretches of memory that changed.
export function dress(g, which = 7) {
  const most = g.span(46), kinds = new Uint32Array(g.memory.buffer, g.at(37), most), m = new Uint8Array(g.memory.buffer), f = new Float32Array(g.memory.buffer, g.at(33), 12), out = [[g.call('span', 33), 48]];
  for (let k = 3; k < most; k++) if (which >> k & 1 && kinds[k] < 90) { const foe = k <= g.span(49), n = kinds[k], key = n + (foe ? '-' : '+'), T = g.type(n), at = g.span(47) + (k - 3) * W * H; if (!little.has(key)) { little.set(key, halve(done.get(key) ?? skin(n, foe, T))); if (little.size > 9) little.delete(little.keys().next().value); } m.set(little.get(key), g.base + at); f[k] = fit(T); out.push([at, W * H]); }
  for (let k = 0; k < 3; k++) if (which >> k & 1) { const T = g.type(kinds[k]), key = kinds[k] + (k ? '-' : '+'); let p = done.get(key); if (!p) { p = skin(kinds[k], k > 0, T); done.set(key, p); if (done.size > 4) done.delete(done.keys().next().value); } m.set(p, g.at(6) + k * W * H * 4); f[k] = fit(T); out.push([g.call('span', 6) + k * W * H * 4, W * H * 4]); }
  return out;
}
export async function paint(g) {
  try { await Promise.race([document.fonts.load('600 20px "Saira Condensed"', 'RESCUE 07'), new Promise(r => setTimeout(r, 1500))]); } catch { /* another font will do */ }
  new Uint8Array(g.memory.buffer).set(pit(), g.at(7));
}

// The displays: 1024 by 512, with three square pages, a line of text and three round instruments.
export function displays(g) {
  const c = make(1024, 512), Q = 341, F = '"Saira Condensed", Arial Narrow, sans-serif', G = '#46f08a', B = '#5cc8ff', A = '#ffb84a', R = '#ff5a48', D = '#1d5a3c';
  const text = (s, x, y, size = 15, color = G, align = 'left', weight = 600) => { c.font = `${weight} ${size}px ${F}`; c.textAlign = align; c.fillStyle = color; c.fillText(s, x, y); };
  const line = (p, color = G, w = 1.6, close) => { c.strokeStyle = color; c.lineWidth = w; c.beginPath(); p.forEach(([x, y], i) => i ? c.lineTo(x, y) : c.moveTo(x, y)); if (close) c.closePath(); c.stroke(); };
  const page = (n, f) => { c.save(); c.beginPath(); c.rect(n * Q, 0, Q, Q); c.clip(); c.translate(n * Q, 0); f(); c.restore(); };
  return function draw(r, info) {
    c.fillStyle = '#020504'; c.fillRect(0, 0, 1024, 512); const deg = v => v * 57.2958;
    page(0, () => { // What is around, seen from above.
      const h = r[6] / 57.2958, range = 16000, k = 138 / range, X = Q / 2, Y = 214; for (const q of [.5, 1]) { c.strokeStyle = D; c.lineWidth = 1.4; c.beginPath(); c.arc(X, Y, 138 * q, 0, 7); c.stroke(); } line([[X, Y - 138], [X, Y + 138]], D, 1); line([[X - 138, Y], [X + 138, Y]], D, 1);
      for (let a = 0; a < 360; a += 30) { const t = a / 57.2958 - h; text(a % 90 ? String(a / 10) : 'NESW'[a / 90], X + Math.sin(t) * 151, Y - Math.cos(t) * 151 + 5, a % 90 ? 12 : 16, a % 90 ? '#2f9a63' : G, 'center'); }
      line([[X, Y - 9], [X + 7, Y + 8], [X, Y + 3], [X - 7, Y + 8]], '#fff', 1.8, true); const ca = Math.cos(-h), sa = Math.sin(-h);
      for (const t of info.targets) { const x = t.wx * ca - t.wz * sa, z = t.wx * sa + t.wz * ca, d = Math.hypot(x, z); if (d > range) continue; const px = X + x * k, py = Y + z * k, q = t.heading - h; c.save(); c.translate(px, py); if (t.kind < 10) { c.rotate(q); line([[0, -7], [5, 6], [-5, 6]], t.side ? R : B, 2, true); } else { c.fillStyle = t.goal ? R : A; c.fillRect(-4, -4, 8, 8); } c.restore(); if (t.now) { c.strokeStyle = '#fff'; c.lineWidth = 1.5; c.strokeRect(px - 11, py - 11, 22, 22); } }
      for (const s of info.shots) { const x = s.x * ca - s.z * sa, z = s.x * sa + s.z * ca; c.fillStyle = s.mine ? '#fff' : R; c.beginPath(); c.arc(X + x * k, Y + z * k, 2.6, 0, 7); c.fill(); }
      text('SA', 12, 24, 19); text('16 KM', Q - 12, 24, 16, G, 'right'); text('HDG ' + String(Math.round((r[6] + 360) % 360)).padStart(3, '0'), Q / 2, 24, 18, '#fff', 'center');
    });
    page(1, () => { // The flight control page: every surface where it really stands.
      text('FCS', 12, 24, 19); text('AOA ' + r[5].toFixed(1), Q - 12, 24, 16, r[5] > 24 ? R : G, 'right'); const T = g.type(r[972]), X = Q / 2, Y = 168, s = 13.2 / T.size, mid = (T.nose + Math.max(T.ft, T.tail)) / 2, P = p => p.map(([x, z]) => [X + x * s, Y + (z - mid) * s - 8]), twist = T.swing * Math.min(1, Math.max(0, (r[3] - .55) / .5)), turn = (x, z) => { if (!T.swing) return [x, z]; const q = Math.abs(x), a = T.rx + .25, b = T.rl + (T.rt - T.rl) * .42, c = Math.cos(twist), k = Math.sin(twist); return [Math.sign(x) * (a + (q - a) * c - (z - b) * k), b + (q - a) * k + (z - b) * c]; }, W = (t, c) => { const x = T.rx + (T.tx - T.rx) * t, l = T.rl + (T.tl - T.rl) * t, e = T.rt + (T.tt - T.rt) * t; return [x, l + (e - l) * c]; }, w = (q, t, c) => { const [x, z] = W(t, c); return turn(x * q, z); };
      { const half = [[0, T.nose], [.6, -7], [T.g0x, T.g0z], [T.g1x, T.g1z], [T.g2x, T.g2z], w(1, 0, 0), w(1, 1, 0), w(1, 1, 1), w(1, 0, 1), [Math.max(T.px + .5, .7), T.rt + .1], [Math.max(T.px + .5, .7), T.pz]]; line(P([...half, ...half.slice(1).reverse().map(([x, z]) => [-x, z])]), '#2f9a63', 1.6, true); }
      const face = (p, a, most) => { const v = Math.max(-1, Math.min(1, a / most)), q = P(p); c.fillStyle = v > 0 ? `rgba(70,240,138,${.12 + .75 * v})` : `rgba(92,200,255,${.12 - .75 * v})`; c.beginPath(); q.forEach(([x, y], i) => i ? c.lineTo(x, y) : c.moveTo(x, y)); c.closePath(); c.fill(); line(q, G, 1.2, true); };
      const S = r.subarray(98, 111); for (const [q, i] of [[1, 0], [-1, 1]]) { const f0 = .03, f1 = (T.flap - T.rx) / (T.tx - T.rx), f2 = (T.ail - T.rx) / (T.tx - T.rx); face([w(q, f0, .76), w(q, f1, .76), w(q, f1, 1), w(q, f0, 1)], S[4 + i], .6); face([w(q, f1 + .02, .76), w(q, f2, .76), w(q, f2, 1), w(q, f1 + .02, 1)], S[2 + i], .44); face([[T.ex * q, T.el], [T.fx * q, T.fl], [T.fx * q, T.ft], [T.ex * q, T.et]], S[i], .4); if (T.fins === 2 || q === 1) { const x = T.fins === 2 ? T.vx : -.12, y = T.vt - (T.vt - T.vl) * .32; face([[x * q, y], [(x + .4) * q, y + .15], [(x + .5) * q, T.vt + .3], [(x + .1) * q, T.vt + .3]], S[6] * -q, .4); } face([w(q, f0, 0), w(q, .99, 0), w(q, .99, .16), w(q, f0, .13)], S[7], .5); }
      const row = (n, a, b, y) => { text(n, 14, y, 14, '#2f9a63'); text(deg(a).toFixed(0).padStart(3), 118, y, 15, G, 'right'); if (b !== null) text(deg(b).toFixed(0).padStart(3), 158, y, 15, G, 'right'); };
      row('STAB', S[1], S[0], 292); row('AIL', S[3], S[2], 309); row('FLAP', S[5], S[4], 326); text('RUD', 190, 292, 14, '#2f9a63'); text(deg(S[6]).toFixed(0), 270, 292, 15, G, 'right'); text('LEF', 190, 309, 14, '#2f9a63'); text(deg(S[7]).toFixed(0), 270, 309, 15, G, 'right'); text('BRK', 190, 326, 14, '#2f9a63'); text((S[8] * 100).toFixed(0), 270, 326, 15, G, 'right');
    });
    page(2, () => { // Engines and stores.
      text('ENG', 12, 24, 19); const dial = (x, v, n, hot) => { const y = 104, a0 = 2.3, a1 = a0 + 4.9; c.lineWidth = 9; c.strokeStyle = '#12301f'; c.beginPath(); c.arc(x, y, 50, a0, a1); c.stroke(); c.strokeStyle = hot ? A : G; c.beginPath(); c.arc(x, y, 50, a0, a0 + (a1 - a0) * Math.max(.01, Math.min(1, v))); c.stroke(); text((v * 100).toFixed(0), x, y + 9, 27, '#fff', 'center'); text(n, x, y + 32, 13, '#2f9a63', 'center'); };
      if (g.type(r[972]).pipes === 1) dial(170, r[52] * .98 + .01, 'RPM', r[8] > .02); else { dial(92, r[52] * .98 + .01, 'RPM L', r[8] > .02); dial(248, r[52] * .985 + .01, 'RPM R', r[8] > .02); } if (r[8] > .02) text('A/B ' + (r[8] * 100).toFixed(0), Q / 2, 66, 18, A, 'center');
      text('STORES', 12, 196, 15, '#2f9a63'); line([[20, 236], [Q - 20, 236]], '#2f9a63', 1.4); [[70, r[15]], [270, r[16]]].forEach(([x, t]) => { c.fillStyle = t > 0 ? '#12301f' : G; c.fillRect(x - 4, 240, 8, 34); line([[x - 4, 240], [x + 4, 240], [x + 4, 274], [x - 4, 274]], G, 1.2, true); }); [[120, r[17]], [220, r[18]], [30, r[19]], [310, r[20]]].forEach(([x, t]) => { c.fillStyle = t > 0 ? '#12301f' : B; c.fillRect(x - 3, 240, 6, 28); line([[x - 3, 240], [x + 3, 240], [x + 3, 268], [x - 3, 268]], B, 1.2, true); });
      text('SRM ' + r[10], 14, 304, 17, r[14] ? G : '#fff'); text('MRM ' + r[11], 128, 304, 17, r[14] ? '#fff' : B); text('GUN ' + r[12], 238, 304, 17); text('FLR ' + r[13], 14, 326, 17, A); text('HULL ' + Math.round(r[9]), 238, 326, 17, r[9] < 40 ? R : G);
    });
    c.fillStyle = '#04100a'; c.fillRect(0, 346, 372, 44); text(info.line ?? '', 12, 376, 26, '#7dffb0'); // The line over the keypad.
    const round = (x, f) => { c.save(); c.translate(x, 427); c.beginPath(); c.arc(0, 0, 81, 0, 7); c.fillStyle = '#0b0d0e'; c.fill(); c.clip(); f(); c.restore(); }, needle = (a, l, w, color = '#fff') => { c.save(); c.rotate(a); c.fillStyle = color; c.beginPath(); c.moveTo(-w, 9); c.lineTo(0, -l); c.lineTo(w, 9); c.fill(); c.restore(); };
    round(491, () => { c.save(); c.rotate(-info.bank); c.translate(0, info.pitch * 57.3 * 1.9); c.fillStyle = '#3c7fb5'; c.fillRect(-170, -400, 340, 400); c.fillStyle = '#6b4a2c'; c.fillRect(-170, 0, 340, 400); c.fillStyle = '#fff'; c.fillRect(-120, -1.3, 240, 2.6); for (let p = -60; p <= 60; p += 10) if (p) { c.fillRect(-(p % 30 ? 15 : 27), -p * 1.9 - .8, p % 30 ? 30 : 54, 1.6); } c.restore(); c.strokeStyle = A; c.lineWidth = 4; c.beginPath(); c.moveTo(-44, 0); c.lineTo(-15, 0); c.lineTo(-15, 8); c.moveTo(44, 0); c.lineTo(15, 0); c.lineTo(15, 8); c.stroke(); });
    const ticks = (n, f) => { for (let i = 0; i < n; i++) { const a = i / n * 6.2832; c.save(); c.rotate(a); c.fillStyle = '#e8ebe6'; c.fillRect(-1.3, -76, 2.6, i % 2 ? 7 : 12); c.restore(); if (!(i % 2)) text(f(i), Math.sin(a) * 53, -Math.cos(a) * 53 + 6, 17, '#e8ebe6', 'center'); } };
    round(660, () => { ticks(20, i => i / 2); needle(r[1] / 1000 * 6.2832, 70, 3.4); needle(r[1] / 10000 * 6.2832, 44, 5); text(Math.round(r[1] / 10) * 10, 0, 32, 15, '#fff', 'center'); });
    round(829, () => { ticks(32, i => i % 4 ? '' : i); needle(r[0] * 3.6 / 3200 * 6.2832, 70, 3.4); text('× 100', 0, 27, 11, '#9aa09a', 'center'); text('KM/H', 0, 39, 11, '#9aa09a', 'center'); });
    new Uint8Array(g.memory.buffer, g.at(8), 1024 * 512 * 4).set(c.getImageData(0, 0, 1024, 512).data);
  };
}

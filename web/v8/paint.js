// Paints the pictures that Rattle's surfaces read: the skins of both aircraft, the lettering of the cockpit, and,
// while the game runs, its displays. Lines are drawn here because browsers have fonts.
const PX = 51.2, W = 2048, H = 1024;
const make = (w, h) => { const c = new OffscreenCanvas(w, h), g = c.getContext('2d', { willReadFrequently: true }); return g; };
let seed = 7; const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }, between = (a, b) => a + (b - a) * rnd();

function skin(kind) {
  seed = 11 + kind * 97; const c = make(W, H), r = make(W, H);
  const P = kind ? { top: '#59697a', low: '#8fa0ae', dark: '#33424f', mid: '#7d8c99', line: 'rgba(12,18,24,.55)', accent: '#c9a227' } : { top: '#79838a', low: '#98a1a7', dark: '#5f6a72', mid: '#8a949b', line: 'rgba(20,24,28,.50)', accent: '#c4501f' };
  r.fillStyle = 'rgb(120,120,120)'; r.fillRect(0, 0, W, H);
  // Each view is drawn in metres; `at` moves into it.
  const views = { top: [0, 7.5, 768], low: [768, 7.5, 768], right: [1536, 1.2, 256], left: [1792, 1.2, 256] };
  const at = (v, f, both = true) => { const [x, o, w] = views[v]; for (const g of both ? [c, r] : [c]) { g.save(); g.beginPath(); g.rect(x, 0, w, H); g.clip(); g.translate(x + o * PX, 10 * PX); g.scale(PX, PX); f(g, g === c); g.restore(); } };
  const base = { top: P.top, low: P.low, right: P.mid, left: P.mid };
  for (const v in views) at(v, g => { g.fillStyle = base[v]; g.fillRect(-9, -11, 18, 22); }, false);
  const shape = (g, pts) => { g.beginPath(); pts.forEach(([x, z], i) => i ? g.lineTo(x, z) : g.moveTo(x, z)); g.closePath(); g.fill(); };
  if (kind) {
    // Splinters.
    for (const v of ['top', 'right', 'left']) at(v, g => { for (let i = 0; i < 34; i++) { const x = between(-7, 7), z = between(-10, 10), s = between(1.0, 3.4), a = between(-.7, .7); g.fillStyle = [P.dark, P.mid, '#46586a', '#a9b6bf'][i % 4]; g.save(); g.translate(x, z); g.rotate(a); shape(g, [[-s * .5, -s], [s * .35, -s * .7], [s * .6, s * .5], [-s * .2, s]]); g.restore(); } }, false);
  } else {
    // Two soft-edged grays.
    at('top', g => { g.filter = 'blur(7px)'; g.fillStyle = P.dark; for (const s of [-1, 1]) { shape(g, [[1.0 * s, -3.4], [2.1 * s, -1.8], [5.0 * s, 1.0], [6.9 * s, 3.0], [6.9 * s, 5.2], [4.4 * s, 4.2], [2.0 * s, 1.2]]); shape(g, [[2.0 * s, 5.8], [4.7 * s, 8.0], [4.7 * s, 9.6], [2.4 * s, 8.4]]); } shape(g, [[-.6, -4], [.6, -4], [1.2, 2], [.9, 8], [-.9, 8], [-1.2, 2]]); g.filter = 'none'; }, false);
    for (const v of ['right', 'left']) at(v, g => { g.filter = 'blur(7px)'; g.fillStyle = P.dark; shape(g, [[1.3, 3.6], [3.6, 5.6], [3.6, 8.2], [1.6, 7.6]]); g.filter = 'none'; }, false);
  }
  // Radome, and darker edges of the wings.
  for (const v in views) at(v, (g, color) => { g.fillStyle = color ? (kind ? '#a3adb4' : '#6d757b') : 'rgb(150,150,150)'; g.fillRect(-2, -10, 6, 2.05); });
  // Panels: strips along the body cut into plates, some a shade off.
  const panels = (g, color, x0, x1, z0, z1, nx, nz) => {
    const xs = [...Array(nx + 1)].map((_, i) => x0 + (x1 - x0) * (i + (i && i < nx ? between(-.18, .18) : 0)) / nx);
    for (let i = 0; i < nx; i++) { const zs = [z0]; while (zs.at(-1) < z1 - .5) zs.push(zs.at(-1) + between(.45, 1.7) * (z1 - z0) / nz * 1.0); zs.push(z1);
      for (let k = 0; k + 1 < zs.length; k++) { const a = between(-.05, .05); g.fillStyle = color ? (a > 0 ? `rgba(255,255,255,${a})` : `rgba(0,0,0,${-a * 1.4})`) : `rgba(${a > 0 ? 255 : 0},${a > 0 ? 255 : 0},${a > 0 ? 255 : 0},${Math.abs(a) * 2.2})`; g.fillRect(xs[i], zs[k], xs[i + 1] - xs[i], zs[k + 1] - zs[k]);
        if (color) { g.strokeStyle = P.line; g.lineWidth = .017; g.strokeRect(xs[i], zs[k], xs[i + 1] - xs[i], zs[k + 1] - zs[k]); g.fillStyle = 'rgba(20,24,28,.22)'; for (let z = zs[k] + .05; z < zs[k + 1]; z += .085) { g.fillRect(xs[i] + .035, z, .014, .014); } } } }
  };
  for (const v of ['top', 'low']) at(v, (g, color) => { seed = 40 + (v === 'top') + kind * 9; panels(g, color, -1.1, 1.1, -7.9, 9, 6, 14); for (const s of [-1, 1]) { panels(g, color, s * 1.1, s * 2.0, -4, 8, 2, 11); panels(g, color, s * 2.0, s * 6.8, -1.5, 5.2, 7, 6); panels(g, color, s * 2.0, s * 4.8, 5.6, 9.5, 3, 4); } });
  for (const v of ['right', 'left']) at(v, (g, color) => { seed = 77 + kind * 5; panels(g, color, -1.15, 1.0, -7.9, 9, 4, 13); panels(g, color, 1.0, 3.7, 3.4, 8.2, 4, 4); });
  // Grime that the air has drawn out behind joints, and soot of the gun.
  for (const v in views) at(v, (g, color) => { for (let i = 0; i < 520; i++) { const x = between(-7, 7), z = between(-8, 8.5), l = between(.2, 1.3), a = between(.015, .07), q = g.createLinearGradient(0, z, 0, z + l); const t = color ? '16,15,14' : '255,255,255'; q.addColorStop(0, `rgba(${t},${a * (color ? 1 : 1.8)})`); q.addColorStop(1, `rgba(${t},0)`); g.fillStyle = q; g.fillRect(x, z, between(.02, .10), l); } });
  at('right', g => { const q = g.createLinearGradient(0, -3.6, 0, -1.0); q.addColorStop(0, 'rgba(10,9,8,.55)'); q.addColorStop(1, 'rgba(10,9,8,0)'); g.fillStyle = q; g.fillRect(.30, -3.6, .35, 2.6); }, false);
  for (const v in views) at(v, (g, color) => { const q = g.createLinearGradient(0, 5.6, 0, 7.6); q.addColorStop(0, 'rgba(48,42,38,0)'); q.addColorStop(1, color ? 'rgba(48,42,38,.55)' : 'rgba(210,210,210,.5)'); g.fillStyle = q; if (v === 'top' || v === 'low') for (const s of [-1, 1]) g.fillRect(s * 1.36 - .62, 5.6, 1.24, 2.6); else g.fillRect(-1.2, 5.6, 1.5, 2.6); });
  // Marks. The nose is up in these pictures, so words on the sides are turned to read along the body.
  const sign = (g, x, z, s) => { g.save(); g.translate(x, z); g.scale(s, s); g.lineWidth = .11; g.strokeStyle = kind ? 'rgba(150,24,20,.85)' : 'rgba(38,46,54,.85)'; g.beginPath(); g.arc(0, 0, .5, 0, 7); g.stroke(); g.fillStyle = g.strokeStyle; g.beginPath(); if (kind) { for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4 - Math.PI / 8, r = i % 2 ? .13 : .42; g.lineTo(Math.cos(a) * r, Math.sin(a) * r); } } else { g.moveTo(0, -.36); g.lineTo(.32, .20); g.lineTo(-.32, .20); } g.fill(); g.restore(); };
  at('top', g => { sign(g, -4.3, 2.35, 1.35); g.fillStyle = 'rgba(38,46,54,.75)'; g.font = '700 1.05px "Saira Condensed", Arial Narrow, sans-serif'; g.textAlign = 'center'; if (!kind) { g.fillText('RT', 4.35, 2.75); } }, false);
  at('low', g => { sign(g, 4.3, 2.35, 1.35); }, false);
  const words = (v, f) => at(v, g => { g.save(); if (v === 'right') { g.rotate(-Math.PI / 2); g.scale(1, 1); f(g, (z, y) => [-z, y], 1); } else { g.rotate(-Math.PI / 2); g.scale(-1, 1); f(g, (z, y) => [z, y], -1); } g.restore(); }, false);
  // On a side view the height runs to the right, so a turn by a quarter puts letters upright.
  for (const v of ['right', 'left']) words(v, (g, q) => {
    const text = (s, z, y, size, color, weight = 700) => { g.font = `${weight} ${size}px "Saira Condensed", Arial Narrow, sans-serif`; g.fillStyle = color; g.textAlign = 'center'; g.save(); const [a, b] = q(z, y); g.translate(a, b); g.scale(1, -1); g.fillText(s, 0, 0); g.restore(); };
    if (!kind) { text('RT', 6.85, 1.55, .88, 'rgba(36,42,48,.9)'); text('07 · 114', 6.6, 1.18, .27, 'rgba(36,42,48,.9)'); text('114', -7.35, -.16, .40, 'rgba(36,42,48,.9)'); text('RESCUE', -4.7, .02, .10, 'rgba(210,175,40,.95)'); text('DANGER  JET INTAKE', -2.0, -.72, .085, 'rgba(170,40,30,.9)'); text('NO STEP', .8, .30, .08, 'rgba(40,46,52,.8)'); }
    else { text('41', -6.4, -.12, .48, 'rgba(180,30,24,.92)'); text('9', 6.9, 1.35, 1.0, 'rgba(200,160,40,.9)'); }
  });
  // Color at the tips of the fins.
  for (const v of ['right', 'left']) at(v, g => { g.fillStyle = P.accent; g.fillRect(2.86, 4, .20, 6); g.fillStyle = kind ? '#1c242b' : '#23282d'; g.fillRect(3.06, 4, 1, 6); if (!kind) { g.fillStyle = P.accent; for (let i = 0; i < 5; i++) shape(g, [[2.50, 6.1 + i * .34], [2.62, 5.94 + i * .34], [2.74, 6.1 + i * .34], [2.62, 6.26 + i * .34]]); } }, false);
  const a = c.getImageData(0, 0, W, H).data, b = r.getImageData(0, 0, W, H).data; for (let i = 3; i < a.length; i += 4) a[i] = b[i - 1]; return a;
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

export async function paint(g) {
  try { await Promise.race([document.fonts.load('600 20px "Saira Condensed"', 'RESCUE 07'), new Promise(r => setTimeout(r, 1500))]); } catch { /* another font will do */ }
  const m = new Uint8Array(g.memory.buffer); m.set(skin(0), g.at(6)); m.set(skin(1), g.at(6) + W * H * 4); m.set(pit(), g.at(7));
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
      text('FCS', 12, 24, 19); text('AOA ' + r[5].toFixed(1), Q - 12, 24, 16, r[5] > 24 ? R : G, 'right'); const X = Q / 2, Y = 176, s = 13.5, P = p => p.map(([x, z]) => [X + x * s, Y + z * s - 8]);
      line(P([[0, -9.6], [.6, -7], [.9, -4], [1.9, -1.7], [6.75, 2.75], [6.75, 4.95], [2, 5.1], [2, 7.4], [-2, 7.4], [-2, 5.1], [-6.75, 4.95], [-6.75, 2.75], [-1.9, -1.7], [-.9, -4], [-.6, -7]]), '#2f9a63', 1.6, true);
      const face = (p, a, most) => { const v = Math.max(-1, Math.min(1, a / most)), q = P(p); c.fillStyle = v > 0 ? `rgba(70,240,138,${.12 + .75 * v})` : `rgba(92,200,255,${.12 - .75 * v})`; c.beginPath(); q.forEach(([x, y], i) => i ? c.lineTo(x, y) : c.moveTo(x, y)); c.closePath(); c.fill(); line(q, G, 1.2, true); };
      const S = r.subarray(98, 111); for (const [q, i] of [[1, 0], [-1, 1]]) { face([[2.1 * q, 3.5], [4.2 * q, 4.1], [4.2 * q, 5.2], [2.1 * q, 5.4]], S[4 + i], .6); face([[4.3 * q, 4.1], [6.2 * q, 4.6], [6.2 * q, 5.2], [4.3 * q, 5.2]], S[2 + i], .44); face([[2.2 * q, 6.0], [4.8 * q, 8.1], [4.8 * q, 9.4], [2.2 * q, 8.9]], S[i], .4); face([[1.2 * q, 6.6], [1.7 * q, 6.8], [1.9 * q, 8.9], [1.4 * q, 8.9]], S[6] * -q, .4); face([[2.0 * q, -1.7], [6.7 * q, 2.6], [6.7 * q, 3.1], [2.0 * q, -1.0]], S[7], .5); }
      const row = (n, a, b, y) => { text(n, 14, y, 14, '#2f9a63'); text(deg(a).toFixed(0).padStart(3), 118, y, 15, G, 'right'); if (b !== null) text(deg(b).toFixed(0).padStart(3), 158, y, 15, G, 'right'); };
      row('STAB', S[1], S[0], 292); row('AIL', S[3], S[2], 309); row('FLAP', S[5], S[4], 326); text('RUD', 190, 292, 14, '#2f9a63'); text(deg(S[6]).toFixed(0), 270, 292, 15, G, 'right'); text('LEF', 190, 309, 14, '#2f9a63'); text(deg(S[7]).toFixed(0), 270, 309, 15, G, 'right'); text('BRK', 190, 326, 14, '#2f9a63'); text((S[8] * 100).toFixed(0), 270, 326, 15, G, 'right');
    });
    page(2, () => { // Engines and stores.
      text('ENG', 12, 24, 19); const dial = (x, v, n, hot) => { const y = 104, a0 = 2.3, a1 = a0 + 4.9; c.lineWidth = 9; c.strokeStyle = '#12301f'; c.beginPath(); c.arc(x, y, 50, a0, a1); c.stroke(); c.strokeStyle = hot ? A : G; c.beginPath(); c.arc(x, y, 50, a0, a0 + (a1 - a0) * Math.max(.01, Math.min(1, v))); c.stroke(); text((v * 100).toFixed(0), x, y + 9, 27, '#fff', 'center'); text(n, x, y + 32, 13, '#2f9a63', 'center'); };
      dial(92, r[52] * .98 + .01, 'RPM L', r[8] > .02); dial(248, r[52] * .985 + .01, 'RPM R', r[8] > .02); if (r[8] > .02) text('A/B ' + (r[8] * 100).toFixed(0), Q / 2, 66, 18, A, 'center');
      text('STORES', 12, 196, 15, '#2f9a63'); line([[20, 236], [Q - 20, 236]], '#2f9a63', 1.4); [[70, r[15]], [270, r[16]]].forEach(([x, t]) => { c.fillStyle = t > 0 ? '#12301f' : G; c.fillRect(x - 4, 240, 8, 34); line([[x - 4, 240], [x + 4, 240], [x + 4, 274], [x - 4, 274]], G, 1.2, true); }); [[120, r[17]], [220, r[18]], [30, r[19]], [310, r[20]]].forEach(([x, t]) => { c.fillStyle = t > 0 ? '#12301f' : B; c.fillRect(x - 3, 240, 6, 28); line([[x - 3, 240], [x + 3, 240], [x + 3, 268], [x - 3, 268]], B, 1.2, true); });
      text('SRM ' + r[10], 14, 304, 17, r[14] ? G : '#fff'); text('MRM ' + r[11], 128, 304, 17, r[14] ? '#fff' : B); text('GUN ' + r[12], 238, 304, 17); text('FLR ' + r[13], 14, 326, 17, A); text('HULL ' + Math.round(r[9]), 238, 326, 17, r[9] < 40 ? R : G);
    });
    c.fillStyle = '#04100a'; c.fillRect(0, 346, 372, 44); text(info.line ?? '', 12, 376, 26, '#7dffb0'); // The line over the keypad.
    const round = (x, f) => { c.save(); c.translate(x, 427); c.beginPath(); c.arc(0, 0, 81, 0, 7); c.fillStyle = '#0b0d0e'; c.fill(); c.clip(); f(); c.restore(); }, needle = (a, l, w, color = '#fff') => { c.save(); c.rotate(a); c.fillStyle = color; c.beginPath(); c.moveTo(-w, 9); c.lineTo(0, -l); c.lineTo(w, 9); c.fill(); c.restore(); };
    round(491, () => { c.save(); c.rotate(-info.bank); c.translate(0, info.pitch * 57.3 * 1.9); c.fillStyle = '#3c7fb5'; c.fillRect(-170, -400, 340, 400); c.fillStyle = '#6b4a2c'; c.fillRect(-170, 0, 340, 400); c.fillStyle = '#fff'; c.fillRect(-120, -1.3, 240, 2.6); for (let p = -60; p <= 60; p += 10) if (p) { c.fillRect(-(p % 30 ? 15 : 27), -p * 1.9 - .8, p % 30 ? 30 : 54, 1.6); } c.restore(); c.strokeStyle = A; c.lineWidth = 4; c.beginPath(); c.moveTo(-44, 0); c.lineTo(-15, 0); c.lineTo(-15, 8); c.moveTo(44, 0); c.lineTo(15, 0); c.lineTo(15, 8); c.stroke(); });
    const ticks = (n, f) => { for (let i = 0; i < n; i++) { const a = i / n * 6.2832; c.save(); c.rotate(a); c.fillStyle = '#e8ebe6'; c.fillRect(-1.3, -76, 2.6, i % 2 ? 7 : 12); c.restore(); if (!(i % 2)) text(f(i), Math.sin(a) * 53, -Math.cos(a) * 53 + 6, 17, '#e8ebe6', 'center'); } };
    round(660, () => { ticks(20, i => i / 2); needle(r[1] / 1000 * 6.2832, 70, 3.4); needle(r[1] / 10000 * 6.2832, 44, 5); text(Math.round(r[1] / 10) * 10, 0, 32, 15, '#fff', 'center'); });
    round(829, () => { ticks(24, i => i / 2); needle(r[0] * 3.6 / 2400 * 6.2832, 70, 3.4); text('KM/H', 0, 30, 12, '#9aa09a', 'center'); });
    new Uint8Array(g.memory.buffer, g.at(8), 1024 * 512 * 4).set(c.getImageData(0, 0, 1024, 512).data);
  };
}

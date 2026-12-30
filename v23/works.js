// Great bridges and towers in a real place. The map tells where a bridge runs, and the table in marks.js how it is made:
// here both come together. What this gives, src/works.rs builds.
import { BRIDGES, TOWERS } from './marks.js';
const clamp = (v, a, b) => Math.max(a, Math.min(b, v)), mix = (a, b, t) => a + (b - a) * t;
const near = (list, lat, lon, reach) => list.flatMap(q => { let d = q[1] - lon; d -= Math.round(d / 360) * 360; const x = d * 111320 * Math.cos(lat * Math.PI / 180), z = (lat - q[0]) * 110940; return Math.max(Math.abs(x), Math.abs(z)) < reach ? [{ x, z, q }] : []; });

// ---- towers. What the map has of one is taken out of the houses, since a lattice has no walls.
export function towers(plots, lat, lon, reach) {
  const list = near(TOWERS, lat, lon, reach - 120).map(({ x, z, q: [, , kind, h, up, wide, ink, ball] }) => ({ x, z, kind, h, up, wide, ink, ball }));
  // How far around a single one what the map has is taken out, and from which height on.
  const ROOM = { 10: [18, 0], 11: [45, 0], 12: [16, 0], 13: [85, 20], 14: [105, 0], 15: [112, 0], 16: [50, 60], 17: [140, 24], 18: [105, 60], 19: [60, 60] };
  for (const t of list) {
    if (t.kind > 9) { const [r, from] = ROOM[t.kind]; plots = plots.filter(q => Math.hypot(q.x - t.x, q.z - t.z) > r || q.high < from && q.base < 8 || t.kind === 17 && q.base === 0 && q.area > 400); continue; }
    if (![3, 8, 9].includes(t.kind)) { let best = null; for (const q of plots) { const d = Math.hypot(q.x - t.x, q.z - t.z); if (d < 95 && (q.known && q.high > .4 * t.h || q.base > .2 * t.h) && (!best || d < best.d)) best = { d, q }; } if (best) [t.x, t.z] = [best.q.x, best.q.z]; }
    const r = t.kind === 9 ? .8 * t.h : t.kind === 8 ? .55 * t.h : t.kind === 3 ? 10 : clamp(t.h * .11, 16, 46);
    plots = plots.filter(q => { const d = Math.hypot(q.x - t.x, q.z - t.z); return d > r || !(t.kind === 9 || t.kind === 8 || q.known && q.high > .22 * t.h || q.base > .1 * t.h || q.area < 900); });
  }
  return { list, plots };
}
// A tower as a record, and the boxes that one runs into.
export function tower(t, ground, block) {
  // The figure over Rio stands on the very top, wherever the heights have that.
  if (t.kind === 12) { let top = -1e9, at = null; for (let a = -240; a <= 240; a += 12) for (let b = -240; b <= 240; b += 12) { const v = ground(t.x + a, t.z + b); if (v > top) { top = v; at = [t.x + a, t.z + b]; } } [t.x, t.z] = at; }
  const y = Math.max(ground(t.x, t.z), 0), { h, kind } = t, turn = kind > 9 ? (t.ball - 90) * Math.PI / 180 : [8, 9].includes(kind) ? 0 : (t.x * .37 + t.z * .73) % 1.57, c = Math.cos(turn), s = Math.sin(turn), up = t.up * h, wide = t.wide * h;
  const box = (r, lo, hi, a = 0, e = 0, k = r) => block(t.x + a * c - e * s, t.z + a * s + e * c, r, k, c, s, y + lo, y + hi), stack = (n, lo, hi, r) => { for (let k = 0; k < n; k++) { const [a, b] = [mix(lo, hi, k / n), mix(lo, hi, (k + 1) / n)]; box(Math.max(r((a + b) / 2), 1), a - (k ? 0 : 5), b); } };
  if (kind === 1) stack(9, 0, h, e => e > h * .9 ? .004 * h : .128 * h * Math.exp(-e / h * 4.6) + .0065 * h), up && box(wide, up - wide * .4, up + wide * .4);
  if (kind === 2) { const end = up + (h - up) * .3; stack(5, 0, end, e => h * (.0095 + .0075 * (1 - e / h) + .02 * Math.exp(-e / h * 9))); box(h * .008, end, h); const tall = t.ball ? wide : Math.min(wide * 1.5, h * .11) * .6; box(wide * .88, up - tall, up + tall); }
  if (kind === 3) box(1.5, 0, h);
  if (kind === 4) stack(6, 0, h * .78, e => mix(.056, .024, Math.sqrt(Math.min(1, e / (h * .55)))) * h * .85), box(.006 * h, h * .78, h), box(wide * .8, up - 18, up + 18), box(wide * .56, h * .7 - 14, h * .7 + 14);
  if (kind === 5) box(.05 * h, h * .155, h * .245), box(.024 * h, 0, h * .6), box(wide * .85, up - wide * .85, up + wide * .85), box(.012 * h, h * .6, h * .76), box(.004 * h, h * .76, h);
  if (kind === 6) { const top = h * (h > 300 ? .75 : .92), r = v => Math.sqrt(((1 - v) * .056) ** 2 + (v * .04) ** 2 + 2 * v * (1 - v) * .056 * .04 * Math.cos(1.95)) * h; stack(9, 0, top, e => r(e / top) * .88); if (h > 300) box(.006 * h, top, h); }
  if (kind === 7) box(.032 * h, 0, up), box(wide * .88, up - .02 * h, up + .045 * h), box(.01 * h, up, h);
  if (kind === 8) for (let k = 0; k < 24; k++) { const at = v => { const x = 2 * v - 1, e = q => Math.cosh(3 * q); return [x * h * .475, h * .987 * (1 - (e(x) - e(0)) / (e(1) - e(0)))]; }, [a, b] = [at(k / 24), at((k + 1) / 24)], m = Math.abs(2 * (k + .5) / 24 - 1) ** 3, r = h * mix(.0165, .05, m) * .4; box(r, Math.min(a[1], b[1]) - r, Math.max(a[1], b[1]) + r, 0, (a[0] + b[0]) / 2, Math.abs(a[0] - b[0]) / 2 + r * .3); }
  if (kind === 9) stack(9, 0, h, e => .787 * (h - e));
  if (kind === 10) stack(3, 0, h, e => h * (.05 - .018 * e / h));
  if (kind === 11) { const k = h / 93; box(32 * k, 0, 9 * k); box(12 * k, 9 * k, 19 * k); box(8.8 * k, 19 * k, 47 * k); box(4 * k, 47 * k, 76 * k); box(1.8 * k, 76 * k, 82 * k); box(1.2 * k, 74 * k, h, .6 * k, -4.4 * k); }
  if (kind === 12) { const k = h / 38; box(3.4 * k, 0, 8 * k); box(2.2 * k, 8 * k, 34 * k); box(1.3 * k, 34 * k, h); box(1 * k, 30 * k, 32.6 * k, 0, 0, 14 * k); }
  if (kind === 13) { const r = .47 * h, y0 = h - r; for (let k = 0; k < 24; k++) { const a = (k + .5) / 24 * Math.PI * 2; box(.066 * h, y0 + r * Math.sin(a) - .062 * h, y0 + r * Math.sin(a) + .062 * h, r * Math.cos(a), 0, .024 * h); } for (const a of [-1, 1]) for (const e of [-1, 1]) box(.05 * h, 0, y0 * .5, a * .13 * h, e * .15 * h, .04 * h); box(.03 * h, y0 * .5, y0, 0, 0, .1 * h); }
  if (kind === 14) { box(90, -9, 7, -2, 0, 55); box(72, 7, 13, 6, 0, 46); for (const [e, z] of [[-24, 1], [24, .84]]) for (const [a, y, w] of [[50, 26, 10], [26, 40, 12], [0, 56, 14], [-46, 30, 11]]) box(13 * z, 12, 12 + (y - 12) * z, a * z, e, w * z); }
  if (kind === 15) for (let k = 0; k < 32; k++) { const a = (k + .5) / 32 * Math.PI * 2, top = k > 2 && k < 17; box(9, 0, top ? 48 : 33, 86 * Math.cos(a), 70 * Math.sin(a), 9); }
  if (kind === 16) box(.056 * h, 0, .22 * h), box(.049 * h, .22 * h, .755 * h), box(.03 * h, .755 * h, .865 * h), box(.006 * h, .865 * h, h);
  if (kind === 17) for (const x of [-1, 1]) { box(11, -14, 7, 41 * x, 0, 19); for (const e of [-7.6, 7.6]) box(6.4, 7, 20, 41 * x, e, 2.6); box(6.6, 20, 48, 41 * x, 0, 10.4); box(3.4, 48, 60, 41 * x, 0, 5.4); for (const e of [-9, 9]) box(3.6, -8, 24, 123 * x, e, 2.4); box(35, 39.4, 45, 0, 6.4 * x, 1.8); }
  if (kind === 18) { const k = h / 828; box(10.5 * k, 0, 590 * k); box(7 * k, 590 * k, 640 * k); box(4.8 * k, 640 * k, 690 * k); box(2.6 * k, 690 * k, h); for (let i = 0; i < 3; i++) for (const [d, v] of [[48, 95], [37, 205], [26, 335], [15, 470]]) { const a = Math.PI * 2 * i / 3; box(8.6 * k, 0, (v + 42 * i) * k, d * k * Math.cos(a), d * k * Math.sin(a)); } }
  if (kind === 19) stack(8, 0, h, e => { const v = e / h; return wide * (.8 + 1.05 * v - v * v) * (1 - v ** 4) * .82; });
  return [10 + kind, t.x, t.z, c, s, 0, 0, y, 0, y + h, t.up, t.wide, kind > 9 ? 0 : t.ball, 0, 0, 0, t.ink];
}

// ---- bridges. `lines` are those of the map, each with `at`: points with x, z, how far along they are and how high
export function spans(lines, plots, lat, lon, ground, reach, block) {
  const out = [];
  const place = (l, s) => { const a = l.at; let i = 1; while (i < a.length - 1 && a[i][2] < s) i++; const [p, q] = [a[i - 1], a[i]], t = (s - p[2]) / (q[2] - p[2] || 1); return [mix(p[0], q[0], t), mix(p[1], q[1], t)]; };
  // The nearest place on a line: how far away, how far along, and how far to its side.
  const on = (l, x, z) => { let best = { d: 1e9 }; for (let i = 1; i < l.at.length; i++) { const [p, q] = [l.at[i - 1], l.at[i]], dx = q[0] - p[0], dz = q[1] - p[1], n = Math.hypot(dx, dz) || 1, t = clamp(((x - p[0]) * dx + (z - p[1]) * dz) / (n * n), 0, 1), d = Math.hypot(x - p[0] - dx * t, z - p[1] - dz * t); if (d < best.d) best = { d, s: mix(p[2], q[2], t), o: ((z - p[1]) * dx - (x - p[0]) * dz) / n }; } return best; };
  for (const { x, z, q: [, , code, main, high, clear, ink] } of near(BRIDGES, lat, lon, reach - 60).sort((a, b) => b.q[3] - a.q[3])) {
    const kind = code % 10, one = code % 20 > 10, stone = code % 40 >= 20; let l = null, best = 1e9, span = main;
    for (const e of lines) { if (e.drop || e.long < .5 * span) continue; const q = on(e, x, z), worth = q.d + Math.max(0, 1.1 - e.long / span) * 300 - Math.min(e.wide, 20); if (q.d < clamp(span * .3, 90, 260) && worth < best) { best = worth; l = e; } }
    if (!l) continue; const L = l.at.at(-1)[2], wet = s => ground(...place(l, s)) < 0; let s0 = on(l, x, z).s; if (L < span * 1.08) span = L * .92; let half = span / 2;
    // The middle of the main span is over the middle of the water, unless there is far more water than that.
    if (!one || span >= 200) { let a = null, run = null; for (let s = 0; s <= L; s += 12) { if (wet(s)) { a ??= s; if (!run || Math.abs(s - s0) < run.d || run.a === a) run = { a, b: s, d: run?.a === a ? Math.min(run.d, Math.abs(s - s0)) : Math.abs(s - s0) }; } else a = null; } if (run && run.d < half && run.b - run.a > .5 * span && run.b - run.a < 1.35 * span) s0 = (run.a + run.b) / 2; }
    s0 = clamp(s0, half + .03 * L, L - half - .03 * L); if (!(s0 > 0)) s0 = L / 2; let [sa, sb] = one && span < 200 ? [s0, Math.min(s0 + span, L)] : [s0 - half, s0 + half]; if ((l.taken ?? []).some(([a, b]) => a < sb - 20 && b > sa + 20)) continue;
    // Now and then the map has the towers among the houses. Then these tell where they stand, and are taken out.
    if (kind < 3) { const own = plots.filter(q => q.area < 3500 && q.known && q.high > 28 && Math.max(q.hx, q.hz) < 60).map(q => ({ q, ...on(l, q.x, q.z) })).filter(e => e.d < 26), pick = s => own.filter(e => Math.abs(e.s - s) < .22 * span).sort((a, b) => b.q.high - a.q.high || Math.abs(a.s - s) - Math.abs(b.s - s))[0], [ta, tb] = [pick(sa), one ? null : pick(sb)]; if (ta && tb && Math.abs(ta.q.high - tb.q.high) < .3 * ta.q.high) [sa, sb] = [ta.s, tb.s]; else if (ta && one) sa = ta.s; for (const e of own) if (Math.min(Math.abs(e.s - sa), Math.abs(e.s - sb)) < 32) e.q.gone = true; }
    // ---- how high the deck is
    let low = 1e9, floor = 1e9; for (let s = sa; s <= sb; s += span / 24) { const y = ground(...place(l, s)); low = Math.min(low, Math.max(y, 0)); floor = Math.min(floor, y); }
    const ga = ground(...l.at[0]), gb = ground(...l.at.at(-1)), ends = s => ga < 0 && gb < 0 ? 0 : ga < 0 ? gb + .6 : gb < 0 ? ga + .6 : mix(ga, gb, s / L) + .6;
    const need = clear || { 1: span >= 800 ? 58 : span >= 380 ? 38 : span >= 280 ? 20 : 13, 2: span >= 600 ? 52 : span >= 280 ? 28 : 16, 3: span >= 400 ? 45 : span >= 200 ? 18 : 11, 4: 12, 5: 28 }[kind], over = (ends(sa) + ends(sb)) / 2 - low; if (kind === 4 && Math.max(over, Math.min(need, clear || 0)) < .13 * span) continue;
    const want = s => over > need * (clear ? 1 : .7) ? ends(s) + 2 : Math.max(ends(s), low + need), slope = clamp(Math.max(ga < 0 ? 0 : (want(sa) - ga) / Math.max(sa, 1), gb < 0 ? 0 : (want(sb) - gb) / Math.max(L - sb, 1)), .045, clear ? .13 : .085);
    const Y = s => Math.max(ends(s), Math.min(want(s), ga < 0 ? 1e9 : ga + .6 + slope * s, gb < 0 ? 1e9 : gb + .6 + slope * (L - s))), deck = (Y(sa) + Y(sb)) / 2;
    const tall = { 1: .108 * span + 7, 2: one ? .5 * span : .215 * span + 6, 3: span > 300 ? .17 * span : .19 * span, 4: 0, 5: .115 * span + 6 }[kind], told = low + high - deck, top = deck + (high && told > .55 * tall && told < 1.9 * tall ? told : tall);
    // ---- the other roads and rails that it carries
    const reachOf = (have, part) => { const q = Math.min(have, part * span); return q < .16 * span && kind < 3 ? .2 * span : q; }, back = { 1: .36, 2: one ? span < 200 ? 1 : .55 : .42, 3: 0, 4: 0, 5: .4 }[kind], ra = reachOf(sa, back), rb = one ? 0 : reachOf(L - sb, back);
    const band = [{ m: l, o: 0 }], guests = []; for (const m of lines) { if (m === l || m.drop) continue; let has = 0, some = 0, sum = 0, n = 0; const f = m.at.map(e => on(l, e[0], e[1])); for (let i = 1; i < f.length; i++) { const go = m.at[i][2] - m.at[i - 1][2]; if (f[i].d < 46 && f[i - 1].d < 46 && Math.abs(f[i].s - f[i - 1].s) > .94 * go) { some += go; if (f[i].s > sa - 30 && f[i].s < sb + 30) { has += go; sum += f[i].o; n++; } } } if (has > .55 * span) band.push({ m, o: sum / n, f }); else if (some > 70) guests.push({ m, f }); }
    band.sort((a, b) => b.m.wide - a.m.wide); const keep = []; for (const e of band) { if (keep.some(k => Math.abs(k.o - e.o) < (k.m.wide + e.m.wide) * .3)) e.m.drop = true; else keep.push(e); }
    // Short pieces beside it ride along.
    for (const { m, f } of [...keep, ...guests]) {
      const fixed = []; m.at.forEach((e, i) => { const q = f ? f[i] : { d: 0, s: e[2] }; if (q.d < 46 && q.s > 0 && q.s < L || !f) { e[3] = Math.max(Y(q.s), ground(e[0], e[1]) + .6); fixed.push(e); if (q.s > sa - ra && q.s < sb + rb && kind !== 4) e.free = true; if (q.s > sa - ra - 60 && q.s < sb + rb + 60) e.of = out.length; } });
      if (f) for (const e of m.at) if (!fixed.includes(e)) for (const k of fixed) e[3] = Math.max(e[3], k[3] - .065 * Math.abs(e[2] - k[2]));
    }
    (l.taken ??= []).push([sa - ra, sb + rb]); let lo = Math.min(...keep.map(k => k.o - k.m.wide / 2)), hi = Math.max(...keep.map(k => k.o + k.m.wide / 2));
    // ---- the record. With one tower it begins at the end that lies higher, or at the other one if the table says so
    const flip = one && span >= 200 && ground(...place(l, sb)) > ground(...place(l, sa)) !== code >= 40; if (flip) [sa, sb, lo, hi] = [sb, sa, -hi, -lo]; const far = (s, r) => flip ? s + r : s - r, ea = far(sa, flip ? reachOf(L - sa, back) : ra), eb = flip ? sb : sb + rb, [a, b, pa, pb] = [sa, sb, ea, eb].map(s => place(l, s)), foot = p => { const y = ground(...p); return y < 0 ? -12 : y - 3; }, high_ = (s, p) => s < 0 || s > L ? Math.max(ground(...p), 0) + .6 : Y(s), fa = foot(a), fb = foot(b);
    out.push([kind, ...a, ...b, Y(sa), Y(sb), fa, fb, top, lo, hi, high_(ea, pa), high_(eb, pb), one ? 1 : 0, stone ? 1 : 0, ink, ...pa, ...pb]);
    // ---- and what one runs into
    const d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, c = (b[0] - a[0]) / d, s = (b[1] - a[1]) / d, box = (t, o, hx, hz, y0, y1) => block(mix(a[0], b[0], t) - s * o, mix(a[1], b[1], t) + c * o, hx, hz, c, s, y0, y1), mid = (lo + hi) / 2, wide = hi - lo;
    if (kind === 1) { const la = .004 * d + 1.3, lw = .0026 * d + .9; for (const [t, y, f] of [[0, Y(sa), fa], [1, Y(sb), fb]]) { if (stone) { for (const o of [-1, 0, 1]) box(t, mid + o * (wide / 2 + 3) * .86, .011 * d + 2.6, (wide / 2 + 3) * .15, f, top); box(t, mid, .011 * d + 2.6, wide / 2 + 3, y + (top - y) * .8, top); } else { for (const o of [lo - 1 - lw, hi + 1 + lw]) box(t, o, la, lw, f, top); for (const e of [.33, .65, .955]) box(t, mid, la * .6, wide / 2, y + (top - y) * e - .01 * d, y + (top - y) * e); } } }
    if (kind === 2) { const lean = wide < 34 || one, la = .0052 * d + 1.5, lw = .0036 * d + 1.2, r = wide / 2 + lw + 1.6; for (const [t, y, f] of one ? [[0, Y(sa), fa]] : [[0, Y(sa), fa], [1, Y(sb), fb]]) { const knot = lean ? y + (top - y) * .56 : top; for (const o of [-1, 1]) { box(t, mid + o * (lean ? r * .84 : r + 1), la, lw * 1.2, f, y); if (lean) for (let k = 0; k < 4; k++) box(t, mid + o * r * (1 - (k + .5) / 4), la, lw + r / 8, mix(y, knot, k / 4), mix(y, knot, (k + 1) / 4)); else box(t, mid + o * (r + 1), la, lw, y, top); } if (lean) box(t, mid, la * .9, lw * 1.1, knot, top); } }
    if (kind === 3 || kind === 4) { const crown = kind === 4 ? Y((sa + sb) / 2) - 2.6 : top, spring = (y, f) => kind === 4 ? Math.max(f + 3, 2) : d > 300 ? Math.max(f + 4, y * .28) : y - 1, [ya, yb] = [spring(Y(sa), fa), spring(Y(sb), fb)], rib = t => mix(ya, yb, t) + (crown - (ya + yb) / 2) * 4 * t * (1 - t), n = 20; for (let k = 0; k < n; k++) { const [u, v] = [k / n, (k + 1) / n], deep = d > 240 ? (.016 + .062 * (2 * (u + v) / 2 - 1) ** 2) * d * (kind === 4 ? .7 : 1) : 1; for (const o of [lo - 1.5, hi + 1.5]) box((u + v) / 2, o, d / n / 2, .0021 * d + .6, Math.min(rib(u), rib(v)) - deep, Math.max(rib(u), rib(v))); } }
    if (kind === 5) { const H = Math.max(top - deck, 8), least = Math.max(H * .24, 6.5), rise = t => { const q = 1 - Math.min(1, Math.min(Math.abs(t), Math.abs(t - 1)) / (t < 0 ? Math.max(ra / d, .05) : t > 1 ? Math.max(rb / d, .05) : .5)); return least + (H - least) * q * mix(q, 1, .45); }; for (let k = 0; k < 30; k++) { const t = mix(-ra / d, 1 + rb / d, (k + .5) / 30), hx = (1 + (ra + rb) / d) * d / 60; for (const o of [lo - .8, hi + .8]) box(t, o, hx, .8, deck - 1, deck + rise(t)); } for (const [t, f] of [[0, fa], [1, fb]]) for (const o of [lo - 1, hi + 1]) box(t, o, .009 * d + 1.2, 3.4, f, deck - 1); }
  }
  return out;
}

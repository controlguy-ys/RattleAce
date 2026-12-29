// party.mjs MISSION HARD PLAYERS [-v] : so many games fly one mission together, each with its own pilot, over a line that is late and loses messages.
// LATE=150 and SHAKE=30 are milliseconds, LOSS=5 in a hundred, VARY=n another flight, LEAVE=s lets the chief go away after so many seconds, SAME=1 gives all the same aircraft
import { makeSorties } from '../web/v16/sortie.js'; import { core } from './core.mjs'; import { pilot } from './pilot.mjs';
const E = (k, d) => +(process.env[k] ?? d), [mission, hard, many] = process.argv.slice(2).map(Number), loud = process.argv.includes('-v'), LATE = E('LATE', 150), SHAKE = E('SHAKE', 30), LOSS = E('LOSS', 5) / 100, VARY = E('VARY', 1), LEAVE = E('LEAVE', 1e9), DT = 16667;
let seed = 12345 + VARY * 7919; const rnd = () => { seed = Math.imul(seed ^ seed >>> 15, 0x2c1b3c6d) + 0x9e3779b9 | 0; return (seed >>> 0) / 4294967296; };
const all = [await core()]; while (all.length < many) all.push(await core({ like: all[0] }));
const jets = all.map((_, i) => E('SAME', 0) ? 3 : [3, 0, 4, 8, 1, 6, 2, 9][i]), kinds = jets.reduce((s, k, i) => (s | k << 4 * i) >>> 0, 0), here = (1 << many) - 1; let plan = null;
const crew = all.map((g, i) => {
  g.jet = jets[i]; g.call('join', i, here, kinds, VARY); g.input.fill(0); g.input[12] = 1; g.input[13] = 0;
  // The first one lays the mission out, and the others take it over.
  if (mission > 20) { const at = new Float32Array(g.memory.buffer, g.at(42), 260); if (!plan) { if (!makeSorties(g, g.names).lay(mission, hard, VARY)) { console.log('no such mission here'); process.exit(); } plan = at.slice(); } else at.set(plan); }
  g.call('start', mission, hard); const bits = g.at(43), out = g.at(44); return { g, r: g.report, p: pilot(g, mission, VARY + i), mem: new Uint8Array(g.memory.buffer), bits, out, mail: [], downs: 0, alive: 1, said: 0, sum: new Float32Array(g.memory.buffer, g.at(48), 8), here: true, at: rnd() * 16 };
});
let t = 0, sent = 0, lost = 0, most = 0, bytes = 0, off = [], cpu = 0; const T0 = performance.now();
for (; t < 900; t += DT / 1e6) {
  const ms = t * 1000; if (t > LEAVE && crew[0].here) { crew[0].here = false; console.log(`${t.toFixed(0)}s the chief is gone`); }
  for (const [i, c] of crew.entries()) {
    if (!c.here) continue; const { g } = c;
    c.mail.sort((a, b) => a.at - b.at); while (c.mail.length && c.mail[0].at <= ms) { const m = c.mail.shift().b; c.mem.set(m, c.bits); g.call('hear', m.length); }
    const t0 = performance.now(); g.call('step', DT); cpu += performance.now() - t0; const n = g.span(45);
    if (n) { most = Math.max(most, n); const b = c.mem.slice(c.out, c.out + n); for (const [k, o] of crew.entries()) if (k !== i && o.here) { sent++; bytes += n; if (rnd() < LOSS) lost++; else o.mail.push({ at: ms + LATE + (rnd() * 2 - 1) * SHAKE, b }); } }
    if (Math.round(t * 60) % 3 === 0) g.call('stage', 64, 36, 64, 36, 32); c.p.think(); if (c.alive && !c.r[63]) { c.downs++; if (loud) console.log(`${t.toFixed(0)}s player ${i} is down`); } c.alive = c.r[63];
    for (; c.said < c.r[32]; c.said++) if (loud && (i === 0 || !crew[0].here && i === 1)) console.log(`${t.toFixed(0)}s says ${c.r[33 + (c.said & 15)]} phase ${c.r[27]}, enemies up ${rows(c.r).filter(q => q[4] < 10 && q[5] > 0).length}, goals ${rows(c.r).filter(q => q[8] & 4).length}`);
    if (!Number.isFinite(c.r[0] + c.r[1])) { console.log('NOT A NUMBER', i, t); process.exit(1); }
  }
  // How far what one sees of another is from where he really is.
  if (Math.round(t * 60) % 60 === 0) for (const [i, c] of crew.entries()) if (c.here) for (const q of rows(c.r)) if (q[7] >= 1000) { const o = crew[q[7] - 1000]; if (o.here && o.r[63]) off.push(Math.hypot(...[0, 1, 2].map(k => q[k] + c.r[88 + k] + c.r[94 + k] - o.r[94 + k])) / Math.max(o.r[0], 1) * 1000); }
  if (crew.every(c => !c.here || c.r[31])) break;
}
function rows(r) { return Array.from({ length: r[119] }, (_, i) => [...r.subarray(120 + i * 10, 130 + i * 10)]); }
const left = crew.filter(c => c.here), same = f => new Set(left.map(f)).size === 1, by = f => left.map(f).join(' '); off.sort((a, b) => a - b); let ok = left.every(c => c.r[31] === left[0].r[31] && c.r[31] > 0);
console.log(`mission ${mission} hard ${hard} for ${many}: ${['ran out of time', 'WON', 'lost', 'lost what was guarded'][left[0].r[31]]} after ${t.toFixed(0)} s, all agree ${ok && same(c => c.r[27])}, kills ${by(c => c.r[30])} + ${by(c => c.r[59])}, points ${by(c => c.r[29])}, lost aircraft ${crew.map(c => c.downs).join(' ')}, message ${(bytes / sent).toFixed(0)} most ${most} bytes, each hears ${(bytes / many / t / 1000).toFixed(1)} KB/s, lost ${(100 * lost / sent).toFixed(1)}%, others are shown ${off[off.length >> 1]?.toFixed(0)} ms late, jumps up to ${Math.max(...left.map(c => c.sum[3])).toFixed(1)} m and ${(Math.max(...left.map(c => c.sum[4] / Math.max(c.sum[5], 1)))).toFixed(2)} on average, of the enemy ${Math.max(...left.map(c => c.sum[6])).toFixed(1)} m, step ${(cpu / (t * 60 * many)).toFixed(3)} ms, took ${((performance.now() - T0) / 1000).toFixed(0)} s`);
process.exitCode = ok ? 0 : 1;

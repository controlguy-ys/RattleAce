// bot.mjs MISSION HARD [SECONDS] [-v] : a pilot of modest skill flies a mission to its end. VARY=n starts it a little differently, HELP=0 without flight help
import { core } from './core.mjs'; import fs from 'node:fs'; const [mission, hard, most = 900] = process.argv.slice(2).map(Number), loud = process.argv.includes('-v'), g = await core(), r = g.report, I = g.input;
g.input.fill(0); I[12] = +(process.env.HELP ?? 1); g.call('start', mission, hard); const v = k => [r[k], r[k + 1], r[k + 2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; const raw = fs.readFileSync('out/land.raw'), H = (x, z) => { const i = Math.max(0, Math.min(2047, Math.round(x / 24 + 1024))), j = Math.max(0, Math.min(2047, Math.round(z / 24 + 1024))), k = (j * 2048 + i) * 3; return (raw[k] * 256 + raw[k + 1]) / 65535 * 3700 - 300; };
let crash = 0, saved = 0, said = 0, fire = 0, kills = 0, gk = 0, hits = 0, low = 1e9, maxg = 0, stuck = 0, t = 0, warned = 0, ev = {}; let nev = 0;
for (; t < (most || 900); t += 1 / 60) {
  g.call('step', 16667); if (Math.round(t * 60) % 3 === 0) g.call('stage', 64, 36, 64, 36, 32); const X = v(76), Y = v(79), Z = v(82), off = v(88); let to = null, tg = null; for (let i = 0; i < r[119]; i++) { const k = 120 + i * 10; if (r[k + 8] & 1) { to = [r[k] + off[0], r[k + 1] + off[1], r[k + 2] + off[2]]; tg = { d: r[k + 3], kind: r[k + 4], goal: r[k + 8] & 4 }; } }
  // Goals first when there are some.
  if (mission === 2 && (!tg || !tg.goal) && Math.round(t * 60) % 30 === 0) g.call('command', 1, 0, 0, 0);
  let want = to ?? [-Z[0], 0, -Z[2]], n = Math.hypot(...want); want = want.map(q => q / n); if (tg && tg.kind >= 10 && tg.d > 2500) { want[1] = Math.max(want[1], (700 - r[2]) / 2500); }
  if (tg && tg.kind >= 10 && tg.d < 900) want = [-Z[0], .5, -Z[2]];
  const v2 = v(85), P = v(94), clear = Math.min(...[0, 1, 2, 3, 4.5, 6, 8].map(s => P[1] + v2[1] * s - Math.max(0, H(P[0] + v2[0] * s, P[2] + v2[2] * s)))); if (clear < 480) { const f = Math.hypot(Z[0], Z[2]) || 1; want = [-Z[0] / f * .6, clear < 260 ? 1.6 : .8, -Z[2] / f * .6]; }
  if (r[24] < 2500) { warned++; if (r[24] < 1300) I[6] = 1; const s = Math.sin(t * .8) > 0 ? 1 : -1; want = [X[0] * s, .1, X[2] * s]; } else I[6] = 0;
  const bx = dot(want, X), by = dot(want, Y), bz = -dot(want, Z), bank = Math.atan2(bx, Math.max(by, bz > .995 ? .15 : -9)), ang = Math.acos(Math.max(-1, Math.min(1, bz)));
  I[1] = ang > .03 ? Math.max(-1, Math.min(1, bank * 1.1)) : Math.max(-1, Math.min(1, -Math.atan2(-X[1], Y[1]) * .8)); I[0] = Math.abs(bank) < .9 ? Math.min(1, ang * 3.4) : .08; I[3] = r[0] < 300 ? 1 : r[0] > 380 ? -1 : 0;
  fire -= 1 / 60; I[4] = 0; if (r[21] > 0 && fire < 0 && tg && tg.d < (tg.kind >= 10 ? 3300 : 2400)) { I[4] = 1; fire = 1.6; } I[5] = r[114] > 0 && ang < .03 ? 1 : 0;
  if (t < 2 && process.env.VARY) { I[1] = Math.sin(+process.env.VARY * 2.4) * .8; I[0] = .15 * (+process.env.VARY % 3); I[5] = 0; }
  low = Math.min(low, r[2]); if (r[2] < 3 && r[31] === 0) crash = 1; if (r[116] > 0) saved += 1 / 60; maxg = Math.max(maxg, r[4]); for (; nev < r[49]; nev++) { const k = r[740 + (nev & 31) * 5]; ev[k] = (ev[k] ?? 0) + 1; }
  for (; said < r[32]; said++) if (loud) console.log(`${t.toFixed(0)}s says ${r[33 + (said & 15)]} hp ${r[9].toFixed(0)} kills ${r[30]}/${r[59]} v ${r[0].toFixed(0)} h ${r[1].toFixed(0)}`);
  if (!Number.isFinite(r[0] + r[1])) { console.log('NOT A NUMBER at', t); break; } if (r[31]) break;
}
console.log(`mission ${mission} hard ${hard}: ${['ran out of time', 'WON', 'lost'][r[31]]} after ${t.toFixed(0)} s, hp ${r[9].toFixed(0)}, kills ${r[30]}+${r[59]}, missiles left ${r[10]}, gun ${r[12]}, lowest ${low.toFixed(0)} m, most ${maxg.toFixed(1)} G, phase ${r[27]}, launches ${ev[2] ?? 0} blasts ${ev[1] ?? 0} hits on me ${ev[3] ?? 0} misses ${ev[6] ?? 0}, pulled up for ${saved.toFixed(1)} s${r[31] === 2 && crash ? ', into the ground' : ''}`);

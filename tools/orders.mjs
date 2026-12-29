// orders.mjs : gives each order to the wingmen in the first mission, and says where they are and what comes of it
// JET=n flies another aircraft
import { core } from './core.mjs'; const g = await core(), r = g.report, I = g.input, step = () => { g.call('step', 16667); g.call('stage', 64, 36, 64, 36, 32); };
const rows = () => Array.from({ length: r[119] }, (_, i) => [...r.subarray(120 + i * 10, 130 + i * 10)]), far = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]); let bad = 0; const say = (n, ok, more) => { if (!ok) bad++; console.log(ok ? 'ok  ' : 'FAIL', n.padEnd(28), more); };
function fly(order, heavy, secs = +(process.env.SECS ?? 45)) {
  // The player keeps going round, far above the ground, and shoots at nobody.
  I.fill(0); I[12] = 1; I[17] = 1; g.call('start', 1, 0); while (r[27] < 1 && r[28] < 30) step(); const said = order ? g.call('command', 16, order, 0, 0) : 0; if (heavy) g.call('command', 16, 4, 0, 0);
  I[1] = .35; let beside = 0, n = 0, near = 0, apart = 0, both = 0, long = 0, kills = 0, foes = rows().filter(q => q[5] > 0).length; for (let i = 0; i < 30; i++) step(); const mark = rows().find(q => q[5] > 0 && q[4] < 10)[7]; g.call('command', 14, mark, 0, 0);
  for (let t = 0; t < secs; t += 1 / 60) { step(); if (r[23] !== mark && rows().some(q => q[7] === mark)) g.call('command', 14, mark, 0, 0); const q = rows(), w = q.filter(k => k[4] < 10 && k[5] === 0), e = q.filter(k => k[4] < 10 && k[5] > 0), m = e.find(k => k[7] === mark); for (const k of w) { n++; beside += k[3]; if (m) { near += Math.min(far(k, m), 15000); long++; } } if (w.length === 2) { apart += far(w[0], w[1]); both++; } kills = foes - e.length; }
  return { said, beside: beside / n, near: near / long, apart: apart / both, kills };
}
const tell = q => `from the player ${q.beside.toFixed(0)} m, from his target ${q.near.toFixed(0)} m, from each other ${q.apart.toFixed(0)} m, enemies down ${q.kills}`;
const free = fly(0), front = fly(1), cover = fly(2), wide = fly(3), heavy = fly(3, true);
say('as they like', true, tell(free)); say('forward attack', front.said === 2 && front.beside > cover.beside, tell(front)); say('cover', cover.said === 3 && cover.beside < front.beside && cover.beside < wide.beside, tell(cover)); say('dispersed', wide.said === 4 && wide.apart > front.apart, tell(wide)); say('with long missiles', heavy.kills >= wide.kills, tell(heavy));
g.call('start', 0, 0); say('none on a free flight', g.call('command', 16, 1, 0, 0) === 0, ''); process.exitCode = bad ? 1 : 0;

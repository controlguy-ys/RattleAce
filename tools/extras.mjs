// extras.mjs : in every mission something comes besides what is asked, and whoever takes it meets an enemy with a name. WORLD=name does the same for the missions of a real place
import { makeSorties } from '../web/v20/sortie.js'; import { ACES } from '../web/v20/text.js'; import { core } from './core.mjs'; const g = await core(), r = g.report, I = g.input; let bad = 0;
const go = (s, until = () => false) => { for (let t = 0; t < s; t += 1 / 60) { I[17] = 1; g.call('step', 16667); if (Math.round(t * 60) % 10 === 0) g.call('stage', 64, 36, 64, 36, 32); if (until()) return true; } return until(); }, row = id => { for (let i = 0; i < r[119]; i++) if (r[127 + i * 10] === id) return [...r.subarray(120 + i * 10, 130 + i * 10)]; };
for (const id of Object.keys(ACES).map(Number).filter(k => process.env.WORLD ? k > 20 || k === 1 || k === 3 : k < 20)) {
  I.fill(0); I[12] = 1; if (id > 20 && !makeSorties(g, g.names).lay(id, 0, 0)) continue; g.call('start', id, 0); if (id > 20) { g.call('command', 10, 0, 3500, 0); g.call('command', 11, 0, 240, 0); }
  // High up and level, out of everybody's way.
  const there = go(id > 20 ? 70 : 60, () => r[1021] === 1), q = there && (go(.4), row(138)); const far = q ? q[3] : 0; g.call('command', 20, 138, 0, 0); go(.4); const done = r[1021] === 2, came = go(12, () => r[1022] === 1); go(.4); const a = row(18); g.call('command', 20, 18, 0, 0); go(.4); const ok = there && q && done && came && a && (a[8] & 16) && r[1022] === 2 && r[63] === 1; if (!ok) bad++;
  console.log(ok ? 'ok  ' : 'FAIL', String(id).padStart(2), ACES[id].padEnd(6), `there ${there} at ${(far / 1000).toFixed(1)} km kind ${q?.[4]}, done ${done}, ace ${came} at ${((a?.[3] ?? 0) / 1000).toFixed(1)} km, phase ${r[27]}, alive ${r[63]}`);
}
process.exitCode = bad ? 1 : 0;

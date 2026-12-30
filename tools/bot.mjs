// bot.mjs MISSION HARD [SECONDS] [-v] : a pilot of modest skill flies a mission to its end. VARY=n starts it a little differently, HELP=0 without flight help, SEED=n on another island. HASH=1 also prints a number that changes when anything in the flight does
import { makeSorties } from '../web/v22/sortie.js'; import { core } from './core.mjs'; import { pilot } from './pilot.mjs';
const [mission, hard, most = 900] = process.argv.slice(2).map(Number), loud = process.argv.includes('-v'), g = await core(), r = g.report, I = g.input, vary = process.env.VARY ? +process.env.VARY : null;
I.fill(0); I[12] = +(process.env.HELP ?? 1); if (mission > 20) { const m = makeSorties(g, g.names); if (!m.lay(mission, hard, vary ?? 0)) { console.log('no such mission here'); process.exit(); } }
g.call('start', mission, hard); const p = pilot(g, mission, vary), bits = new Uint32Array(r.buffer, r.byteOffset, 1024); let t = 0, said = 0, told = 0, on = 0, last = '', hash = 7;
for (; t < (most || 900); t += 1 / 60) {
  g.call('step', 16667); if (Math.round(t * 60) % 3 === 0) g.call('stage', 64, 36, 64, 36, 32); if (process.env.HASH) for (let i = 0; i < 97; i++) hash = Math.imul(hash ^ bits[i], 16777619) >>> 0; p.think();
  for (; said < r[32]; said++) if (loud) console.log(`${t.toFixed(0)}s says ${r[33 + (said & 15)]} hp ${r[9].toFixed(0)} kills ${r[30]}/${r[59]} v ${r[0].toFixed(0)} h ${r[1].toFixed(0)}`);
  if (!Number.isFinite(r[0] + r[1])) { console.log('NOT A NUMBER at', t); break; }
  if (loud && r[63] === 0 && !told) { told = 1; console.log(`down at ${t.toFixed(0)} s: height ${r[2].toFixed(0)} speed ${r[0].toFixed(0)} nose ${(Math.asin(-r[83]) * 57.3).toFixed(0)} bank ${(Math.atan2(-r[77], r[80]) * 57.3).toFixed(0)} load ${r[4].toFixed(1)} help ${r[116].toFixed(2)} ${last}`); }
  last = `before: help ${r[116].toFixed(2)} for ${(on = r[116] > 0 ? on + 1 / 60 : 0).toFixed(1)} s`; if (r[31]) break;
}
console.log(`mission ${mission} hard ${hard}: ${['ran out of time', 'WON', 'lost', 'lost what was guarded'][r[31]]} after ${t.toFixed(0)} s, hp ${r[9].toFixed(0)}, kills ${r[30]}+${r[59]}, missiles left ${r[10]}, gun ${r[12]}, lowest ${p.low.toFixed(0)} m, most ${p.maxg.toFixed(1)} G, phase ${r[27]}, launches ${p.ev[2] ?? 0} blasts ${p.ev[1] ?? 0} hits on me ${p.ev[3] ?? 0} misses ${p.ev[6] ?? 0}, pulled up for ${p.saved.toFixed(1)} s, stalled for ${p.stalled.toFixed(1)} s${r[31] === 2 && p.crash ? ', into the ground' : ''}${process.env.HASH ? ', hash ' + hash.toString(16) : ''}`);

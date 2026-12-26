// ground.mjs : rolls along the runway with the pedals down at several speeds. Prints speed:heading/bank twice a second
import { core } from './core.mjs'; const g = await core(), r = g.report, I = g.input, run = s => { for (let t = 0; t < s; t += 1 / 60) g.call('step', 16667); g.call('stage', 64, 36, 64, 36, 32); };
for (const [name, power, pedal, from] of [['taxi right', .35, 1, 0], ['taxi left', .35, -1, 0], ['usual speed right', 1, 1, 3], ['usual speed left', 1, -1, 3], ['before lift-off right', 1, 1, 5], ['no pedal', 1, 0, 0]]) {
  I.fill(0); I[12] = 1; g.call('start', 0, 1); run(.3); let h = 0, worst = 0; const out = [];
  for (let t = 0; t < 9; t += .5) { I[3] = r[7] < power ? 1 : 0; I[2] = t >= from && t < from + 3 ? pedal : 0; if (t === from) h = r[6]; run(.5); const bank = Math.atan2(-r[77], r[80]) * 57.3; worst = Math.max(worst, Math.abs(bank)); if (t >= from) out.push(`${(r[0] * 3.6).toFixed(0)}:${(((r[6] - h + 540) % 360) - 180).toFixed(0)}/${bank.toFixed(0)}`); }
  console.log(name.padEnd(22), worst < 6 ? 'ok  ' : 'FAIL', out.join(' '));
}

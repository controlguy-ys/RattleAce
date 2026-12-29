// stall.mjs [NUMBER..] : lets each type get too slow, flying level and straight up, and sees whether it falls, how far, and whether it catches itself
import { core } from './core.mjs'; const NAME = ['F-14D', 'F-15C', 'F-16C', 'F/A-18E', 'F-22A', 'F-35A', 'MiG-29', 'MiG-31', 'Su-35S', 'Su-57'], g = await core(), r = g.report, I = g.input; let bad = 0;
const step = () => { g.call('step', 16667); g.call('stage', 64, 36, 64, 36, 32); }, nose = () => Math.asin(Math.max(-1, Math.min(1, -r[83]))) * 57.3;
for (const k of (process.argv.length > 2 ? process.argv.slice(2).map(Number) : NAME.map((_, i) => i))) {
  g.jet = k; const out = []; let ok = true;
  for (const [name, up] of [['level', 0], ['straight up', 1]]) {
    I.fill(0); I[12] = 0; g.call('start', 5, 1); step(); g.call('command', 10, -30000, 3000, 0); g.call('command', 11, 270, up ? 190 : 150, 0); let t = 0, began = 0, high = 0, deep = 0, least = 1e9, back = 0, low = 0, spin = 0;
    // The pilot holds the nose up until it falls, then lets go and gives power.
    for (; t < 70 && !back; t += 1 / 60) {
      if (!began) { I[3] = -1; I[7] = up ? 0 : 1; I[0] = up ? (nose() < 80 ? .5 : 0) : Math.max(-1, Math.min(1, -r[56] * .10 - nose() * .01)); if (r[975] > .15) { began = t; high = r[1]; I[7] = 0; } } else { I[0] = 0; I[1] = 0; I[3] = 1; deep = Math.max(deep, -nose()); low = Math.max(low, high - r[1]); least = Math.min(least, r[0]); if (r[975] === 0 && t > began + .5) { back = t; } }
      step();
    }
    const v = r[0]; for (let i = 0; i < 180; i++) { I[0] = nose() < 5 ? .6 : 0; I[1] = Math.max(-1, Math.min(1, -Math.atan2(-r[77], r[80]) * .85)); step(); low = Math.max(low, high - r[1]); spin = Math.max(spin, r[975]); }
    const fine = began > 0 && back > 0 && deep > 12 && low < 1500 && spin === 0; ok &&= fine; out.push(`${name}: at ${(r[1008] * 3.6).toFixed(0)} km/h, nose down to ${deep.toFixed(0)} deg, least ${(least * 3.6).toFixed(0)} km/h, back after ${(back - began).toFixed(1)} s and ${low.toFixed(0)} m`);
  }
  if (!ok) bad++; console.log(ok ? 'ok  ' : 'FAIL', NAME[k].padEnd(8), out.join(' | '));
}
process.exitCode = bad ? 1 : 0;

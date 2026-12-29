// rate.mjs : the same flight at 30, 60, 144 and 240 pictures a second and at uneven ones ends at the same place to the last bit, and what is drawn moves evenly
import { core } from './core.mjs'; const g = await core(), r = g.report, I = g.input, bits = new Uint32Array(r.buffer, r.byteOffset, 1024); let bad = 0, first = null, seed = 5; const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647;
for (const [name, dt] of [['60', () => 16667], ['30', () => 33333], ['144', () => 6944], ['240', () => 4167], ['uneven', () => 5000 + Math.floor(rnd() * 30000)]]) {
  I.fill(0); I[12] = 1; I[0] = .22; I[1] = .05; g.call('start', 1, 1); let steps = 0, worst = 0, was = null, v = null; const end = 1499.5 * 16667 / 1e6;
  // The picture lies ahead of the last step by what time is left over, so there each moves by its speed times its time.
  for (let t = 0; r[28] < end && t < 1e5; t++) { const us = end - r[28] < .06 ? 1000 : dt(); g.call('step', us); g.call('stage', 64, 36, 64, 36, 32); const p = [r[94], r[95], r[96]]; if (was) worst = Math.max(worst, Math.abs(Math.hypot(...p.map((q, i) => q - was[i])) / (us / 1e6) - Math.hypot(r[85], r[86], r[87])) * us / 1e6); was = p; steps++; }
  g.call('command', 0, 0, 0, 0); g.call('stage', 64, 36, 64, 36, 32); const at = [28, 0, 9, 94, 95, 96, 76, 77, 80, 30].map(k => bits[k]).join(' '); first ??= at; const ok = at === first && worst < .12; if (!ok) bad++;
  console.log(ok ? 'ok  ' : 'FAIL', `${name} pictures a second`.padEnd(28), `${steps} pictures, at ${[94, 95, 96].map(k => r[k].toFixed(3)).join(' ')} after ${r[28].toFixed(2)} s, uneven by ${(worst * 100).toFixed(1)} cm at most`);
}
process.exitCode = bad ? 1 : 0;

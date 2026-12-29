// atlas.mjs NUMBER.. : whether everything on these islands is where it can be: ships and rigs in the water, launchers and villages on dry land, gates and starts clear of the hills, and room for the city
import { core } from './core.mjs'; let bad = 0;
for (const seed of process.argv.slice(2).map(Number)) {
  const g = await core({ seed }), r = g.report, q = new Uint32Array(g.memory.buffer, g.at(5), 2048 * 2048), H = (x, z) => { const i = Math.round(x / 24 + 1024), j = Math.round(z / 24 + 1024); if (i < 0 || j < 0 || i > 2047 || j > 2047) return -190; const v = q[j * 2048 + i]; return ((v & 255) << 8 | v >> 8 & 255) / 65535 * 3700 - 300; }, c = g.chart(), wrong = [], see = (ok, s) => { if (!ok) wrong.push(s); };
  see(g.call('span', 19) < 680000 && g.call('span', 20) < 245000, `triangles ${g.call('span', 19)} nodes ${g.call('span', 20)}`); let most = 0; for (let k = 0; k < q.length; k += 7) { const v = q[k]; most = Math.max(most, (v & 255) << 8 | v >> 8 & 255); } most = most / 65535 * 3700 - 300; see(most < 2895, 'highest ' + most);
  const F = c.famous, wet = (n, x, z) => see(H(x * 1000, z * 1000) < -3, `${n} on land at ${x.toFixed(1)} ${z.toFixed(1)}`), dry = (n, x, z) => see(H(x * 1000, z * 1000) > 3, `${n} in the sea at ${x.toFixed(1)} ${z.toFixed(1)}`);
  wet('wind', ...F[0]); wet('rigs', ...F[1]); wet('carrier', ...F[2]); for (const k of [4, 5, 6, 9, 11, 12, 13, 15]) if (k !== 9) dry('place ' + k, ...F[k]); if (seed) for (const v of c.villages) if (v[0] < 50) dry('village', ...v);
  for (const [a, b, d, e] of [[-24, 21.5, -6.2, 12.6], [6, 27, 30, 12], [-30, 14, 2, 29], [27, 2, 24, -26], [-22, -16, -10, -30]]) for (let t = 0; t <= 1; t += .02) wet('lane', a + (d - a) * t, b + (e - b) * t);
  for (const m of [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 13, 14, 15, 16]) {
    g.input.fill(0); g.input[12] = 1; g.call('start', m, 1); g.call('step', 16667); g.call('stage', 64, 36, 64, 36, 32); const p = [r[94], r[95], r[96]]; see(p[1] - Math.max(0, H(p[0], p[2])) > 190, `start of ${m} only ${(p[1] - H(p[0], p[2])).toFixed(0)} m up`);
    for (let i = 0; i < r[119]; i++) { const k = 120 + i * 10, x = r[k] + r[88] + p[0], z = r[k + 2] + r[90] + p[2], kind = r[k + 4]; if (kind === 14) { see(H(x, z) < -2, `ship of ${m} on land at ${(x / 1000).toFixed(1)} ${(z / 1000).toFixed(1)}`); const a = r[k + 9]; if (m === 2) for (let s = 0; s < 480; s += 20) see(H(x + Math.sin(a) * 6 * s, z - Math.cos(a) * 6 * s) < 0, `ship of ${m} runs aground after ${s} s`); } else if (kind === 10) see(H(x, z) > 3, `launcher of ${m} in the sea at ${(x / 1000).toFixed(1)} ${(z / 1000).toFixed(1)}`); }
  }
  if (wrong.length) bad++; console.log(seed, wrong.length ? 'FAIL ' + [...new Set(wrong)].slice(0, 8).join('; ') : 'ok', `tris ${g.call('span', 19)} nodes ${g.call('span', 20)} highest ${most.toFixed(0)}`);
}
process.exitCode = bad ? 1 : 0;

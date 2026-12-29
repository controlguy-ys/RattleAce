// Turns out/land.raw into the picture that the page loads, and a shaded map to look at.
import fs from 'node:fs'; import { png } from './png.mjs';
const N = 2048, r = fs.readFileSync('out/land.raw'); console.log('land.png', png('web/v19/land.png', N, N, r));
const K = 1024, S = N / K, H = (i, j) => { const k = (Math.min(j, N - 1) * N + Math.min(i, N - 1)) * 3; return (r[k] * 256 + r[k + 1]) / 65535 * 3700 - 300; }, o = Buffer.alloc(K * K * 3);
for (let y = 0; y < K; y++) for (let x = 0; x < K; x++) { const i = x * S, j = y * S, h = H(i, j), dx = (H(i + 1, j) - H(Math.max(i - 1, 0), j)) / 48, dz = (H(i, j + 1) - H(i, Math.max(j - 1, 0))) / 48, l = Math.max(0, (-dx * -.6 + .6 - dz * -.5) / Math.hypot(dx, 1, dz)), f = r[(j * N + i) * 3 + 2]; let c = h < 0 ? [20, 50 + h * .1, 90 + h * .2] : h > 1500 ? [235, 238, 245] : h > 800 ? [130, 120, 110] : [90, 110, 70]; if (h >= 0) c = c.map((v, q) => v * (.25 + l * 1.2) * (1 - f / 900) + (q === 2 ? f * .1 : 0)); for (let q = 0; q < 3; q++) o[(y * K + x) * 3 + q] = Math.max(0, Math.min(255, c[q])); }
png('out/map.png', K, K, o);

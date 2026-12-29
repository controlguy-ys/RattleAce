// The map of the island: where the player is, which places have been found, and a way to go there at once.
const $ = i => document.getElementById(i), REACH = 28; // Kilometres from the middle to the edge.
export function makeMap({ memory, at, chart, report, names, found, go, closed }) {
  const box = $('map'), c = box.querySelector('canvas'), g = c.getContext('2d'), N = c.width; let land = null, chosen = -1;
  const px = km => (km / REACH + 1) * N / 2;
  // Drawn once, from the same heights as the land, with light from the north-west.
  function paint() {
    const { cold, dry } = chart(), q = new Uint32Array(memory.buffer, at, 2048 * 2048), im = g.createImageData(N, N), h = (i, j) => { const v = q[Math.max(0, Math.min(2047, j)) * 2048 + Math.max(0, Math.min(2047, i))]; return (((v & 255) << 8 | v >> 8 & 255) / 65535) * 3700 - 300; };
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { const X = (x / N * 2 - 1) * REACH, Z = (y / N * 2 - 1) * REACH, i = Math.round(X / .024 + 1024), j = Math.round(Z / .024 + 1024), out = i < 1 || j < 1 || i > 2046 || j > 2046, a = out ? -26 : h(i, j), s = out ? 0 : Math.max(-1, Math.min(1, (h(i + 2, j + 2) - h(i - 2, j - 2)) / 90)), k = (y * N + x) * 4; let r, e, b; if (a < 0) { const d = Math.max(-1, a / 90); r = 14 + 10 * (1 + d); e = 34 + 26 * (1 + d); b = 48 + 30 * (1 + d); } else { const t = Math.min(1, Math.max(0, a + cold) / 1900); r = 62 + 66 * dry + (150 - 60 * dry) * t; e = 78 + 26 * dry + (132 - 62 * dry) * t; b = 62 + 8 * dry + (156 - 90 * dry) * t; const l = 1 + .55 * s; r *= l; e *= l; b *= l; } im.data.set([r, e, b, 255], k); }
    land = document.createElement('canvas'); land.width = land.height = N; land.getContext('2d').putImageData(im, 0, 0);
  }
  const spot = k => [px(report[976 + k * 2]), px(report[977 + k * 2])];
  // Sizes are those on the screen, however large the map is shown there.
  function draw() {
    const seen = found(), u = N / (c.clientWidth || N), font = (w, s) => { g.font = `${w} ${s * u}px "IBM Plex Sans KR", sans-serif`; }; g.drawImage(land, 0, 0); g.textAlign = 'center'; g.lineJoin = 'round';
    for (let i = 0; i < report[119]; i++) { const k = 120 + i * 10; if (report[k + 5] <= 0) continue; const x = px((report[k] + report[88] + report[94]) / 1000), y = px((report[k + 2] + report[90] + report[96]) / 1000), s = 2.6 * u; g.fillStyle = '#ff3a2a'; g.fillRect(x - s, y - s, s * 2, s * 2); }
    { const q = chart(); if (q.real) { g.strokeStyle = '#f3f1ea'; g.lineWidth = 3 * u; for (const [x, z, turn, half] of q.places) if (half > 0) { const a = Math.sin(turn) * half, b = Math.cos(turn) * half; g.beginPath(); g.moveTo(px(x - a), px(z + b)); g.lineTo(px(x + a), px(z - b)); g.stroke(); } } }
    for (let k = 0; k < names().length; k++) {
      const [x, y] = spot(k), on = seen.has(k); g.beginPath(); g.arc(x, y, (k === chosen ? 10 : 7) * u, 0, 7); g.fillStyle = on ? '#ff6a2b' : 'rgba(10,17,24,.78)'; g.fill(); g.lineWidth = 1.5 * u; g.strokeStyle = on ? '#fff' : 'rgba(243,241,234,.75)'; g.stroke();
      if (!on) { g.fillStyle = '#f3f1ea'; font(700, 10); g.fillText('?', x, y + 3.6 * u); continue; } font(600, 12.5); const w = g.measureText(names()[k]).width / 2, tx = Math.max(w + 6, Math.min(N - w - 6, x)), ty = y < 26 * u ? y + 22 * u : y - 12 * u; g.lineWidth = 3 * u; g.strokeStyle = 'rgba(6,11,16,.85)'; g.strokeText(names()[k], tx, ty); g.fillStyle = '#fff'; g.fillText(names()[k], tx, ty);
    }
    const x = px(report[94] / 1000), y = px(report[96] / 1000), s = .75 * u; g.save(); g.translate(Math.max(12, Math.min(N - 12, x)), Math.max(12, Math.min(N - 12, y))); g.rotate(report[6] / 57.29578); g.scale(s, s); g.beginPath(); g.moveTo(0, -17); g.lineTo(11, 13); g.lineTo(0, 6); g.lineTo(-11, 13); g.closePath(); g.fillStyle = '#8dffb0'; g.fill(); g.lineWidth = 2; g.strokeStyle = '#06110a'; g.stroke(); g.restore();
    $('map-name').textContent = chosen < 0 ? `찾은 장소 ${seen.size} / ${names().length}` : seen.has(chosen) ? names()[chosen] : '아직 찾지 못한 곳'; $('map-go').hidden = chosen < 0 || !seen.has(chosen) || !go.can();
  }
  c.addEventListener('click', e => { const r = c.getBoundingClientRect(), x = (e.clientX - r.x) / r.width * N, y = (e.clientY - r.y) / r.height * N; let best = 26 * N / r.width; chosen = -1; for (let k = 0; k < names().length; k++) { const [a, b] = spot(k), d = Math.hypot(a - x, b - y); if (d < best) { best = d; chosen = k; } } draw(); });
  $('map-go').onclick = () => { const k = chosen; box.close(); go(k); }; box.querySelector('[data-close]').onclick = () => box.close(); box.addEventListener('close', closed);
  return { fresh() { land = null; }, open() { if (!land) paint(); chosen = -1; box.showModal(); draw(); }, step(n) { const l = [...found()].sort((a, b) => a - b); if (!l.length) return; const i = l.indexOf(chosen); chosen = l[i < 0 ? (n > 0 ? 0 : l.length - 1) : (i + n + l.length) % l.length]; draw(); } };
}

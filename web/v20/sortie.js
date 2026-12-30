// Missions for a real place: looks at its water, mountains, houses and runways, and lays out what they are good for.
// The table that it fills in is `plan` in src/main.rs, and src/game.rs flies it.
const N = 2048, CELL = 24, SHIP = 4, RADAR = 1, LAUNCHER = 0, HANGAR = 2, DEPOT = 3, HELI = 6;
export const SORTIES = { 21: '함대 공격', 22: '레이더 파괴', 23: '도시 방공', 24: '기지 방어', 25: '보급소 타격' };
const dice = s => () => { s = s + 0x6d2b79f5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
export function makeSorties(g, names) {
  const c = g.chart(), q = new Uint32Array(g.memory.buffer, g.at(5), N * N), plots = new Float32Array(g.memory.buffer, g.at(38), (c.real - 1) * 11), far = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
  const H = (x, z) => { const v = q[Math.max(0, Math.min(N - 1, Math.round(z / CELL + N / 2))) * N + Math.max(0, Math.min(N - 1, Math.round(x / CELL + N / 2)))]; return ((v & 255) << 8 | v >> 8 & 255) / 65535 * 3700 - 300; };
  const ring = (x, z, r, n = 8) => Array.from({ length: n }, (_, k) => H(x + r * Math.sin(k * 6.2832 / n), z + r * Math.cos(k * 6.2832 / n))), runways = c.places.filter(p => p[3] > 0), home = runways[0] ? { x: runways[0][0] * 1000, z: runways[0][1] * 1000 } : null, middle = home ?? { x: 0, z: 0 };
  const strip = (x, z) => runways.some(([a, b, t, half]) => { const dx = x - a * 1000, dz = z - b * 1000; return Math.abs(dx * Math.sin(t) - dz * Math.cos(t)) < half * 1000 + 250 && Math.abs(dx * Math.cos(t) + dz * Math.sin(t)) < 130; });
  const open = (x, z, r) => { for (let i = 0; i < plots.length; i += 11) if (Math.abs(plots[i] - x) < r + plots[i + 2] + plots[i + 3] && Math.abs(plots[i + 1] - z) < r + plots[i + 2] + plots[i + 3]) return false; return true; };
  const flat = (x, z, r) => { const h = H(x, z); return h > 5 && ring(x, z, r).every(e => Math.abs(e - h) < r * .3 && e > 3); }, wet = (x, z) => H(x, z) < -4 && ring(x, z, 450).every(h => h < -4) && ring(x, z, 1000).every(h => h < -4);
  // The best of many throws of the dice.
  const seek = (rnd, n, r0, r1, at, worth) => { let best = null; for (let k = 0; k < n; k++) { const a = rnd() * 6.2832, r = Math.sqrt(r0 * r0 + rnd() * (r1 * r1 - r0 * r0)), x = at.x + r * Math.sin(a), z = at.z + r * Math.cos(a); if (Math.max(Math.abs(x), Math.abs(z)) > 19000) continue; const w = worth(x, z, r); if (w !== null && (!best || w > best.w)) best = { x, z, w }; } return best; };
  const near = p => { let best = null; names.forEach((s, k) => { const d = far(p, { x: c.famous[k][0] * 1000, z: c.famous[k][1] * 1000 }); if (d < 9000 && (!best || d < best.d)) best = { s, d }; }); return best?.s ?? ''; };
  // The tallest house, which is what cruise missiles are after. Parts of bridges and lattice towers are none.
  const kinds = new Uint32Array(plots.buffer, plots.byteOffset, plots.length); let tower = null; for (let i = 0; i < plots.length; i += 11) { if (kinds[i + 8] >= 0xfffffffe) continue; const h = plots[i + 7] - plots[i + 6]; if (h > 45 && (!tower || h > tower.h)) tower = { x: plots[i], z: plots[i + 1], h, y: plots[i + 6] + h * .7 }; }
  const target = {
    21: r => seek(r, 700, 5000, 21000, middle, (x, z, d) => wet(x, z) ? -Math.abs(d - 10000) - r() * 5000 : null),
    22: r => seek(r, 900, 5500, 19000, middle, (x, z) => { const h = H(x, z), l = ring(x, z, 1400), rise = h - l.reduce((a, b) => a + b) / 8; return rise > 90 && flat(x, z, 30) && !strip(x, z) && open(x, z, 25) ? Math.min(rise, 500) + r() * 160 : null; }),
    23: () => c.real > 1500 ? tower : null,
    24: () => home,
    25: r => seek(r, 500, 6000, 17000, middle, (x, z, d) => flat(x, z, 60) && flat(x, z, 190) && !strip(x, z) && open(x, z, 170) ? -Math.abs(d - 10000) - r() * 5000 : null),
  };
  const WHAT = { 21: s => `${s ? s + ' 앞바다의 ' : ''}함대 격침`, 22: s => `${s ? s + ' ' : '산 위 '}레이더와 방공망 파괴`, 23: () => `고층 빌딩을 노리는 순항 미사일 요격`, 24: s => `${s ? s + ' ' : ''}비행장에 온 헬기와 전투기 격추`, 25: s => `${s ? s + ' ' : ''}보급소와 방공차량 파괴` };
  const list = [21, 22, 23, 24, 25].map(id => ({ id, at: target[id](dice(c.seed + id * 7919)) })).filter(m => m.at); if (list.length > 4) list.length = 4;
  return {
    list: list.map(({ id, at }) => ({ id, name: SORTIES[id], goal: WHAT[id](near(at)), sky: home && id !== 23 ? '이륙' : '공중 출격' })),
    // Lays out a mission. `turn` makes another one of the same kind.
    lay(id, hard, turn = 0) {
      const r = dice(c.seed + id * 7919 + turn * 104729), at = target[id](r) ?? target[id](dice(c.seed + id * 7919)), p = new Float32Array(g.memory.buffer, g.at(42), 260), sites = []; if (!at) return false; p.fill(0); const put = (kind, x, z, yaw, speed, goal) => sites.push([kind, x, z, yaw, speed, goal ? 1 : 0]);
      const guards = (n, r0, r1, goal) => { for (let k = 0; k < n; k++) { const s = seek(r, 260, r0, r1, at, (x, z) => flat(x, z, 24) && !strip(x, z) && open(x, z, 22) && sites.every(q => Math.hypot(q[1] - x, q[2] - z) > 380) ? r() : null); if (s) put(LAUNCHER, s.x, s.z, r() * 6.28, 0, goal); } };
      if (id === 21) { const n = [2, 3, 4][hard]; for (let k = 0; k < n; k++) { const s = k ? seek(r, 300, 700, 2600, at, (x, z) => wet(x, z) && sites.every(q => Math.hypot(q[1] - x, q[2] - z) > 600) ? r() : null) : at; if (s) put(SHIP, s.x, s.z, r() * 6.28, 0, true); } }
      if (id === 22) { put(RADAR, at.x, at.z, r() * 6.28, 0, true); guards([1, 2, 3][hard], 500, 2600, true); guards(1, 2600, 4500, false); }
      if (id === 24) for (let k = 0; k < [3, 4, 5][hard]; k++) { const a = r() * 6.28, d = 1500 + r() * 1800; put(HELI, at.x + d * Math.sin(a), at.z + d * Math.cos(a), r() * 6.28, 0, true); }
      if (id === 25) { const a = r() * 6.28, s = Math.sin(a), o = Math.cos(a); for (const [u, v, k] of [[-60, -40, DEPOT], [70, -40, DEPOT], [-60, 80, HANGAR], [60, 80, HANGAR]]) put(k, at.x + u * o + v * s, at.z - u * s + v * o, a, 0, true); guards([1, 2, 3][hard], 400, 1800, true); }
      // In the air one begins eleven kilometres away, where there is room, and looks at it.
      let a = r() * 6.28; for (let k = 0; k < 24 && Math.max(Math.abs(at.x + 11000 * Math.sin(a)), Math.abs(at.z + 11000 * Math.cos(a))) > 21000; k++) a = r() * 6.28; const x = at.x + 11000 * Math.sin(a), z = at.z + 11000 * Math.cos(a), light = [[34, 130, 0, 0], [52, 215, -.05, 0], [12, 262, .02, .1], [5, 285, .03, .5]][Math.floor(r() * 4)];
      // Cruise missiles do not wait: there one is over the house already, and looks where they come from.
      const from = r() * 6.28, begin = id === 23 ? [at.x + 2200 * Math.sin(from), Math.max(0, H(at.x, at.z)) + 750, at.z - 2200 * Math.cos(from), from] : [x, Math.max(0, H(x, z)) + 1300, z, a + Math.PI];
      p.set([id, sites.length, id === 24 || id === 23 ? 0 : [1, 2, 2][hard], id === 21 || id === 25 ? [0, 2, 2][hard] : [2, 3, 4][hard], 0, at.x, at.y ?? H(at.x, at.z), at.z, ...begin, id === 23 ? [3, 5, 7][hard] : 0, ...light, from]); sites.forEach((s, k) => p.set(s, 24 + k * 6)); return true;
    },
  };
}

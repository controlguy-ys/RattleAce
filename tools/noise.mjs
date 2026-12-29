// noise.mjs [THOUSANDS] : what comes over the line may be anything. Two games fly together, and one gets messages with bits turned over, cut off, or made up; nothing of that may stop it or put it somewhere that is no place
import { core } from './core.mjs'; const n = +(process.argv[2] ?? 60) * 1000, a = await core(), b = await core({ like: a }), all = [a, b]; let seed = 99; const rnd = n => { seed = Math.imul(seed ^ seed >>> 15, 0x2c1b3c6d) + 0x9e3779b9 | 0; return (seed >>> 0) % n; };
let bad = 0, told = 0; for (const mission of [1, 4, 10]) {
  all.forEach((g, i) => { g.call('join', i, 3, 0x33, 1); g.input.fill(0); g.input[12] = 1; g.call('start', mission, 1); });
  const mail = [[], []], kept = []; for (let k = 0; told < n / 3 * ([1, 4, 10].indexOf(mission) + 1); k++) {
    for (const [i, g] of all.entries()) { const mem = new Uint8Array(g.memory.buffer); for (const m of mail[i].splice(0)) { mem.set(m, g.at(43)); g.call('hear', m.length); }
      // The one who gets nonsense is now the chief, now the other.
      if (i === (k >> 9 & 1)) for (let q = 0; q < 6; q++) { let m = kept.length && rnd(5) ? kept[rnd(kept.length)].slice() : Uint8Array.from({ length: rnd(300) }, () => rnd(256)); for (let e = rnd(9); e >= 0; e--) m[rnd(m.length || 1)] ^= 1 << rnd(8); if (rnd(6) === 0) m = m.slice(0, rnd(m.length + 1)); if (rnd(2)) { m[0] = m[0] & 0xf0 | 1 - i | rnd(2) << 3; m[1] = 1; } mem.set(m, g.at(43)); g.call('hear', m.length); told++; }
      g.input[4] = k % 90 === 0 ? 1 : 0; g.call('step', 16667); if (k % 9 === 0) g.call('stage', 64, 36, 64, 36, 0); const l = g.span(45); if (l) { const m = mem.slice(g.at(44), g.at(44) + l); mail[1 - i].push(m); kept.push(m); if (kept.length > 400) kept.shift(); }
      const r = g.report; if (k % 9 === 0) { let sum = 0; for (let q = 0; q < 900; q++) sum += r[q]; if (!Number.isFinite(sum)) { bad++; console.log('no number in mission', mission, 'after', told); k = 1e9; told = 1e9; break; } } if (r[31] || !r[63] && k % 2000 === 0) { all.forEach((g, i) => { g.call('join', i, 3, 0x33, 1); g.call('start', mission, 1); }); mail[0] = []; mail[1] = []; } } }
}
console.log(bad ? 'FAIL' : 'ok  ', 'nonsense on the line', `${told} messages`); process.exitCode = bad ? 1 : 0;

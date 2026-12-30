// A pilot of modest skill for tests: looks at what the game reports, and moves the stick as somebody would who has read the keys.
export function pilot(g, mission, vary = null) {
  const r = g.report, I = g.input, v = k => [r[k], r[k + 1], r[k + 2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const raw = new Uint32Array(g.memory.buffer, g.at(5), 2048 * 2048), H = (x, z) => { const i = Math.max(0, Math.min(2047, Math.round(x / 24 + 1024))), j = Math.max(0, Math.min(2047, Math.round(z / 24 + 1024))), k = raw[j * 2048 + i]; return ((k & 255) << 8 | k >> 8 & 255) / 65535 * 3700 - 300; };
  let t = 0, fire = 0, warned = 0, up = 0, run = {}, nev = 0; const s = { stalled: 0, slow: 1e9, crash: 0, saved: 0, low: 1e9, maxg: 0, ev: {} };
  // What he does with this moment's picture, and what is noted about it.
  s.think = () => {
    const X = v(76), Y = v(79), Z = v(82), off = v(88); let to = null, tg = null; for (let i = 0; i < r[119]; i++) { const k = 120 + i * 10; if (r[k + 8] & 1) { to = [r[k] + off[0], r[k + 1] + off[1], r[k + 2] + off[2]]; tg = { d: r[k + 3], kind: r[k + 4], goal: r[k + 8] & 4 }; } }
    // Goals first when there are some.
    if ((mission === 2 || mission > 12) && (!tg || !tg.goal) && Math.round(t * 60) % 30 === 0) g.call('command', 1, 0, 0, 0);
    // Giants in the air: turrets from above, the heart of the fortress from below, bombers from behind.
    const sky = tg && [17, 19, 20, 21].includes(tg.kind), low = tg && tg.kind >= 10 && !sky; if (to && tg.kind === 20 && (tg.d > 2300 || to[1] < 0)) to = [to[0], to[1] - 1000, to[2]]; if (to && tg.kind === 21 && tg.d > 2300) to = [to[0], to[1] + 700, to[2]];
    let want = to ?? [-Z[0], 0, -Z[2]], n = Math.hypot(...want); want = want.map(q => q / n); if (low && tg.d > 2500) { want[1] = Math.max(want[1], (700 - r[2]) / 2500); }
    if (tg && tg.kind >= 10 && tg.kind !== 17 && tg.d < (tg.kind === 20 || tg.kind === 21 ? 700 : 900)) want = [-Z[0], .5, -Z[2]];
    // In the city it comes in along the street on which the target is: out to its end, down, and in between the houses.
    if (mission === 4 && tg && tg.kind >= 10 && tg.kind !== 17) {
      const q = v(94), T = [q[0] + to[0], q[1] + to[1], q[2] + to[2]], line = c => Math.round(c / 1024) * 1024, ns = Math.abs(T[0] - line(T[0])) < 26, ew = !ns && Math.abs(T[2] - line(T[2])) < 26, river = x => 12050 + 380 * Math.sin(x * .00062 + .5) + 150 * Math.sin(x * .00137 + 2);
      const u = ns ? [0, 1] : [1, 0], id = r[23], along = (q[0] - T[0]) * u[0] + (q[2] - T[2]) * u[1], on = d => ns ? [line(T[0]), T[2] + d] : [T[0] + d, ew ? line(T[2]) : river(T[0] + d)];
      if (run.id !== id) run = { id, side: along > 0 ? 1 : -1, stage: 0 }; const a = along * run.side; let W; if (!run.stage) { W = on(run.side * 3700); want = [W[0] - q[0], 1330 - q[1], W[1] - q[2]]; if (Math.hypot(want[0], want[2]) < 600) run.stage = 1; } else { const d = Math.max(a - 800, -900); W = on(run.side * d); want = [W[0] - q[0], Math.max(T[1] + 35, 120) + Math.max(0, a - 1500) * .36 - q[1], W[1] - q[2]]; if (a < 260) run = { id, side: -run.side, stage: 0 }; }
      n = Math.hypot(...want); want = want.map(k => k / n);
    }
    const v2 = v(85), P = v(94), clear = Math.min(...[0, 1, 2, 3, 4.5, 6, 8].map(s => P[1] + v2[1] * s - Math.max(0, H(P[0] + v2[0] * s, P[2] + v2[2] * s)))); const least = mission === 4 ? tg?.kind >= 10 ? 60 : 250 : mission === 23 ? 230 : 480; if (clear < least) { const f = Math.hypot(Z[0], Z[2]) || 1; want = [-Z[0] / f * .6, clear < least * .55 ? 1.6 : .8, -Z[2] / f * .6]; }
    if (r[24] < 2500) { warned++; if (r[24] < 1300) I[6] = 1; const s = Math.sin(t * .8) > 0 ? 1 : -1; want = [X[0] * s, .1, X[2] * s]; } else I[6] = 0;
    const bx = dot(want, X), by = dot(want, Y), bz = -dot(want, Z), bank = Math.atan2(bx, Math.max(by, bz > .995 ? .15 : -9)), ang = Math.acos(Math.max(-1, Math.min(1, bz)));
    I[1] = ang > .03 ? Math.max(-1, Math.min(1, bank * 1.1)) : Math.max(-1, Math.min(1, -Math.atan2(-X[1], Y[1]) * .8)); I[0] = Math.abs(bank) < .9 ? Math.min(1, ang * 3.4) : .08; I[3] = mission === 4 ? (r[0] < 225 ? 1 : r[0] > 265 ? -1 : 0) : r[0] < 300 ? 1 : r[0] > 380 ? -1 : 0;
    if (mission > 20 && r[27] === 0) { I[3] = 1; I[1] = 0; I[0] = r[0] > 76 ? .5 : 0; if (r[2] > 40) { I[0] = Z[1] > -.25 ? .3 : 0; if (r[53] > .5 && !up) { up = 1; g.call('command', 3, 0, 0, 0); } } }
    if (mission > 20 && r[27] > 0 && r[2] < 900 && r[0] < 150) { I[3] = 1; I[0] = Z[1] > -.16 ? .3 : -.1; I[1] = Math.max(-1, Math.min(1, -Math.atan2(-X[1], Y[1]) * .8)); }
    fire -= 1 / 60; I[4] = 0; if (r[21] > 0 && fire < 0 && tg && tg.d < (low ? 3300 : 2400)) { I[4] = 1; fire = 1.6; } I[5] = r[114] > 0 && ang < .03 ? 1 : 0;
    if (t < 2 && vary !== null) { I[1] = Math.sin(vary * 2.4) * .8; I[0] = .15 * (vary % 3); I[5] = 0; }
    s.low = Math.min(s.low, r[2]); if (r[2] < 3 && r[31] === 0) s.crash = 1; if (r[116] > 0) s.saved += 1 / 60; if (r[975] > .15) s.stalled += 1 / 60; s.slow = Math.min(s.slow, r[0] - r[1008]); s.maxg = Math.max(s.maxg, r[4]); for (; nev < r[49]; nev++) { const k = r[740 + (nev & 31) * 5]; s.ev[k] = (s.ev[k] ?? 0) + 1; }
    t += 1 / 60;
  };
  return s;
}

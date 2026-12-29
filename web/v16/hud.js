// The head-up display, drawn over the picture. Everything on it comes from the numbers that Rattle reports.
import { JETS, KINDS, ACES, GUARDED, own } from './text.js';
const deg = 57.29578, F = '"Saira Condensed", "IBM Plex Sans KR", "Malgun Gothic", sans-serif';
export function makeHud(canvas) {
  const c = canvas.getContext('2d'); let W = 0, H = 0, S = 1, blink = 0, flashes = [], lockAge = 0;
  const G = '#8dffb0', A = '#ffc65c', R = '#ff4b3a', B = '#7fd4ff', WHT = '#f4fff8';
  const text = (s, x, y, size = 16, color = G, align = 'left', weight = 600) => { c.font = `${weight} ${size * S}px ${F}`; c.textAlign = align; c.fillStyle = color; c.fillText(s, x, y); };
  const line = (p, color = G, w = 1.6, close) => { c.strokeStyle = color; c.lineWidth = w * S; c.beginPath(); p.forEach(([x, y], i) => i ? c.lineTo(x, y) : c.moveTo(x, y)); if (close) c.closePath(); c.stroke(); };
  const flash = (s, color = WHT, sub = '') => { flashes.push({ s, sub, color, t: 0 }); if (flashes.length > 3) flashes.shift(); };
  function read(r) {
    const v = k => [r[k], r[k + 1], r[k + 2]], cam = [v(64), v(67), v(70)], wide = r[73], tall = r[74], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    // From a direction or a place counted from the eye to a point of the screen.
    const at = p => { const z = -dot(cam[2], p), x = dot(cam[0], p), y = dot(cam[1], p); return { x: W / 2 + x / (Math.max(Math.abs(z), 1e-6) * wide) * W / 2 * (z < 0 ? -1 : 1), y: H / 2 - y / (Math.max(Math.abs(z), 1e-6) * tall) * H / 2 * (z < 0 ? -1 : 1), front: z > 0, sx: x, sy: y }; };
    const targets = []; for (let i = 0; i < r[119]; i++) { const k = 120 + i * 10, m = r[k + 8] | 0; targets.push({ p: v(k), dist: r[k + 3], kind: r[k + 4], side: r[k + 5], hp: r[k + 6], id: r[k + 7], now: !!(m & 1), multi: !!(m & 2), goal: !!(m & 4), ace: !!(m & 8), named: !!(m & 16), side_: !!(m & 32), heading: r[k + 9], wx: r[k] + r[88], wz: r[k + 2] + r[90] }); } // Places on the radar are counted from the aircraft, not from the eye.
    const shots = []; for (let i = 0; i < r[599]; i++) { const k = 600 + i * 5; shots.push({ x: r[k], z: r[k + 1], mine: r[k + 2] > 0, atme: r[k + 3] > 0, y: r[k + 4] }); }
    return { cam, wide, tall, at, dot, targets, shots, right: v(76), up: v(79), back: v(82), vel: v(85) };
  }
  function draw(r, dt, opt) {
    const w = canvas.clientWidth, h = canvas.clientHeight, d = Math.min(devicePixelRatio || 1, 2); if (canvas.width !== Math.round(w * d) || canvas.height !== Math.round(h * d)) { canvas.width = Math.round(w * d); canvas.height = Math.round(h * d); }
    W = canvas.width; H = canvas.height; S = Math.max((opt.touch ? .84 : .72) * d, Math.min(W / 1280, H / 720)); const compact = w < 700 || h < 430; c.clearRect(0, 0, W, H); c.lineJoin = 'round'; blink += dt; const on = blink % .5 < .3, q = read(r), view = r[25];
    if (opt.hidden) return q;
    if (view === 7) { drawFlashes(dt); return q; }
    c.shadowColor = 'rgba(0,16,8,.95)'; c.shadowBlur = 5 * S; const fast = view === 4 || view === 5; const col = r[9] < 35 && on ? A : G;
    const nose = q.at(q.back.map(v => -v)), pit = view === 1, X = pit || view !== 3 ? nose.x : W / 2, Y = pit || view !== 3 ? nose.y : H / 2, aim = nose.front && own(view) && view !== 3 && view !== 11 && view !== 13;
    if (!fast) {
      if (aim) {
        // Boresight, and where it really flies.
        line([[X - 16 * S, Y], [X - 5 * S, Y]], col); line([[X + 5 * S, Y], [X + 16 * S, Y]], col); line([[X, Y + 5 * S], [X, Y + 11 * S]], col); const f = q.at(q.vel); if (f.front && r[0] > 20) { c.strokeStyle = col; c.lineWidth = 1.7 * S; c.beginPath(); c.arc(f.x, f.y, 7 * S, 0, 7); c.stroke(); line([[f.x - 18 * S, f.y], [f.x - 7 * S, f.y]], col); line([[f.x + 7 * S, f.y], [f.x + 18 * S, f.y]], col); line([[f.x, f.y - 7 * S], [f.x, f.y - 14 * S]], col); }
        // The ladder: lines of equal pitch, laid along the horizon.
        const hd = Math.atan2(-q.back[0], q.back[2]), gap = pit ? 62 : 92, half = pit ? 26 : 34, reach = pit ? 13 : 19; c.globalAlpha = .78;
        for (let p = -85; p <= 85; p += 5) {
          const dir = (a, o = 0) => { const x = Math.sin(hd + o) * Math.cos(a), z = -Math.cos(hd + o) * Math.cos(a); return [x, Math.sin(a), z]; }, m = q.at(dir(p / deg)), off = Math.acos(Math.max(-1, Math.min(1, -q.dot(dir(p / deg), q.back)))) * deg; if (!m.front || off > reach) continue;
          const n = q.at(dir(p / deg, .02 / Math.max(.1, Math.cos(p / deg)))), l = Math.hypot(n.x - m.x, n.y - m.y) || 1, ux = (n.x - m.x) / l, uy = (n.y - m.y) / l, g = (p ? gap * .5 : gap * .62) * S, e = g + (p ? half : half * 3.4) * S, t = (p > 0 ? 6 : -6) * S; c.setLineDash(p < 0 ? [6 * S, 4 * S] : []);
          for (const s of [-1, 1]) { line([[m.x + ux * g * s, m.y + uy * g * s], [m.x + ux * e * s, m.y + uy * e * s]], col, 1.3); if (p) { c.setLineDash([]); line([[m.x + ux * e * s, m.y + uy * e * s], [m.x + ux * e * s - uy * -t, m.y + uy * e * s + ux * t]], col, 1.3); text(Math.abs(p), m.x + ux * (e + 12 * S) * s, m.y + uy * (e + 12 * S) * s + 5 * S, 12, col, 'center'); c.setLineDash(p < 0 ? [6 * S, 4 * S] : []); } }
        }
        c.setLineDash([]); c.globalAlpha = 1;
        // Where the gun has to point to hit.
        if (r[114] > 0) { const l = q.at([r[111], r[112], r[113]]); const t = q.targets.find(t => t.now); if (l.front && t) { c.strokeStyle = A; c.lineWidth = 1.8 * S; c.beginPath(); c.arc(l.x, l.y, 17 * S, 0, 7); c.stroke(); c.beginPath(); c.arc(l.x, l.y, 2 * S, 0, 7); c.fillStyle = A; c.fill(); } }
      }
      const ox = pit ? 106 * S : Math.min(250 * S, W * .27), y0 = (pit ? Y : H / 2) + (pit ? 6 * S : 0), xl = (pit ? X : W / 2) - ox, xr = (pit ? X : W / 2) + ox, box = (x, s, big, small) => { const bw = 92 * S, bh = 31 * S; c.fillStyle = 'rgba(0,18,9,.32)'; c.fillRect(s < 0 ? x - bw : x, y0 - bh / 2, bw, bh); line([[x, y0 - bh / 2], [x + bw * s, y0 - bh / 2], [x + bw * s, y0 + bh / 2], [x, y0 + bh / 2], [x - 8 * S * s, y0]], col, 1.6, true); text(big, s < 0 ? x - 7 * S : x + bw - 7 * S, y0 + 8 * S, 24, WHT, 'right'); text(small, s < 0 ? x - bw + 2 * S : x + 2 * S, y0 - bh / 2 - 6 * S, 12.5, col, 'left'); };
      box(xl, -1, Math.round(r[0] * 3.6), '속도 km/h'); box(xr, 1, Math.max(0, Math.round(r[1])), '고도 m');
      text(`M ${r[3].toFixed(2)}`, xl - 7 * S, y0 + 36 * S, 15, col, 'right'); text(`${r[4].toFixed(1)} G`, xl - 7 * S, y0 + 54 * S, 15, Math.abs(r[4]) > 7.5 ? A : col, 'right'); text(`α ${r[5].toFixed(0)}°`, xl - 7 * S, y0 + 72 * S, 15, r[5] > 24 ? A : col, 'right'); if (r[2] < 900) text(`R ${Math.max(0, Math.round(r[2]))}`, xr + 85 * S, y0 + 36 * S, 15, r[2] < 150 && r[53] < .5 ? A : col, 'right');
      // Throttle. The lever on the screen says the same.
      if (!opt.touch || opt.bare) { const x = xl - 104 * S, y = y0 + 80 * S, hh = 126 * S, t = r[7]; c.fillStyle = 'rgba(0,18,9,.35)'; c.fillRect(x, y - hh, 7 * S, hh); c.fillStyle = r[8] > .02 ? A : col; c.fillRect(x, y - hh * t, 7 * S, hh * t); line([[x - 3 * S, y - hh * .8], [x + 10 * S, y - hh * .8]], col, 1.2); if (r[54] > .1) text('BRK', x + 3 * S, y + 17 * S, 13, A, 'center'); if (r[53] > .01) text(r[53] > .99 ? 'GEAR' : 'GEAR…', x + 3 * S, y + 32 * S, 13, A, 'center'); }
      // Rudder: how far the pedals are down, between the names of what moves them.
      if (opt.rudder) { const x = xl - (pit ? 14 : 40) * S, y = y0 + 95 * S, m = 28 * S, p = r[110]; c.fillStyle = 'rgba(0,18,9,.35)'; c.fillRect(x - m, y - 3.5 * S, m * 2, 7 * S); c.fillStyle = WHT; c.fillRect(Math.min(x, x + m * p), y - 3.5 * S, Math.abs(m * p), 7 * S); line([[x, y - 7 * S], [x, y + 7 * S]], col, 1.4); text(opt.rudder[0], x - m - 9 * S, y + 5 * S, 14, p < -.05 ? WHT : col, 'center', 700); text(opt.rudder[1], x + m + 9 * S, y + 5 * S, 14, p > .05 ? WHT : col, 'center', 700); text('러더', x, y + 20 * S, 12.5, col, 'center'); }
      // Heading.
      if (!compact) { const y = (pit ? 44 : 40) * S + (opt.touch ? 50 * d : 0), k = 5.4 * S, hd = (r[6] + 360) % 360; c.save(); c.beginPath(); c.rect(W / 2 - 165 * S, 0, 330 * S, y + 20 * S); c.clip(); for (let a = Math.ceil((hd - 32) / 5) * 5; a < hd + 32; a += 5) { const x = W / 2 + (a - hd) * k, n = ((a % 360) + 360) % 360; line([[x, y], [x, y - (n % 10 ? 5 : 9) * S]], col, 1.3); if (n % 10 === 0) text(n % 90 ? String(n / 10).padStart(2, '0') : 'NESW'[n / 90], x, y - 13 * S, n % 90 ? 13 : 16, col, 'center'); } c.restore(); line([[W / 2, y + 3 * S], [W / 2 - 5 * S, y + 11 * S], [W / 2 + 5 * S, y + 11 * S]], col, 1.5, true); }
    }
    // Who is around.
    lockAge = r[21] > 0 ? lockAge + dt : 0; let chosen = null;
    for (const t of q.targets) {
      const p = q.at(t.p), foe = t.side > 0, color = t.now ? (r[21] > 0 ? R : G) : foe ? (t.goal ? '#ffd9d2' : G) : B, inside = p.front && p.x > 0 && p.x < W && p.y > 0 && p.y < H; if (t.now) chosen = { t, p, inside }; if (!inside || (!foe && t.dist > 6000)) continue;
      const s = (t.now ? 19 : Math.max(8, Math.min(15, 22000 / Math.max(t.dist, 900)))) * S; if (!foe) { line([[p.x - 6 * S, p.y - 20 * S], [p.x + 6 * S, p.y - 20 * S], [p.x, p.y - 11 * S]], B, 1.5, true); text(t.id & 1 ? '스팅' : '하바나', p.x, p.y - 25 * S, 12, B, 'center'); continue; }
      if (t.dist > 14000 && !t.now && !t.goal) continue; c.globalAlpha = t.now ? 1 : t.dist > 9000 ? .45 : .85; if (t.kind >= 10) line([[p.x, p.y - s], [p.x + s, p.y], [p.x, p.y + s], [p.x - s, p.y]], color, t.now ? 2 : 1.4, true); else c.strokeStyle = color, c.lineWidth = (t.now ? 2 : 1.4) * S, c.strokeRect(p.x - s, p.y - s, s * 2, s * 2);
      if (t.goal && !t.ace) text('목표', p.x - s, p.y - s - 5 * S, 13, R, 'left', 700); else if (t.side_) text('보조', p.x - s, p.y - s - 5 * S, 13, B, 'left', 700); if (t.ace) text(t.named ? ACES[r[26]] : 'ACE', p.x + s, p.y - s - 5 * S, 13, A, 'right', 700);
      if (t.now) {
        // The seeker's diamond closes in until it has the target.
        const k = r[22], e = s * (1 + (1 - k) * 2.6); if (k > .02 && !fast) { const a = r[21] > 0 ? 0 : (1 - k) * 2.2; c.save(); c.translate(p.x, p.y); c.rotate(Math.PI / 4 + a); c.strokeStyle = r[21] > 0 ? R : A; c.lineWidth = 2.2 * S; c.strokeRect(-e * .92, -e * .92, e * 1.84, e * 1.84); c.restore(); if (r[21] > 0) text('LOCK', p.x, p.y + s + 32 * S, 16, on ? R : '#ff9a8e', 'center', 700); }
        text((t.dist / 1000).toFixed(t.dist < 10000 ? 2 : 1), p.x + s + 6 * S, p.y + 5 * S, 16, color); text(r[960] > 0 ? r[26] === 14 ? '동체에 가림' : '건물에 가림' : KINDS[t.kind] ?? JETS[r[1014 + t.kind]]?.[0] ?? '', p.x, p.y + s + 16 * S, 13, r[960] > 0 ? A : color, 'center'); c.fillStyle = 'rgba(0,0,0,.45)'; c.fillRect(p.x - s, p.y - s - 21 * S * +(t.goal || t.ace) - 6 * S, s * 2, 3 * S); c.fillStyle = color; c.fillRect(p.x - s, p.y - s - 21 * S * +(t.goal || t.ace) - 6 * S, s * 2 * t.hp, 3 * S);
      } else if (t.multi) { c.save(); c.translate(p.x, p.y); c.rotate(Math.PI / 4); c.strokeStyle = R; c.strokeRect(-s, -s, s * 2, s * 2); c.restore(); } else if (t.dist < 6000) text((t.dist / 1000).toFixed(1), p.x + s + 4 * S, p.y + 5 * S, 12, color);
      c.globalAlpha = 1;
    }
    // An arrow leads to the target when it is out of sight.
    if (chosen && !chosen.inside && !fast) { const a = Math.atan2(-chosen.p.sy, chosen.p.sx), R0 = Math.min(W, H) * .30, x = (pit ? W / 2 : W / 2) + Math.cos(a) * R0, y = H / 2 + Math.sin(a) * R0; c.save(); c.translate(x, y); c.rotate(a); line([[14 * S, 0], [-6 * S, 9 * S], [-1 * S, 0], [-6 * S, -9 * S]], WHT, 2, true); c.restore(); text((chosen.t.dist / 1000).toFixed(1), x - Math.cos(a) * 24 * S, y - Math.sin(a) * 24 * S + 5 * S, 14, WHT, 'center'); }
    // Where the mouse holds the stick.
    if (opt.stick && !fast) { const m = Math.min(W, H) * .36, x = W / 2 + opt.stick[0] * m, y = H / 2 + opt.stick[1] * m; c.strokeStyle = WHT; c.lineWidth = 1.5 * S; c.globalAlpha = .75; c.beginPath(); c.arc(x, y, 5 * S, 0, 7); c.stroke(); c.globalAlpha = 1; }
    if (r[968] > 0) course(r, q, on, fast, opt);
    if (r[117] >= 0) guard(r, opt, compact, on);
    if (fast) seeker(r, q, on, opt); else { warnings(r, q, on, X, Y); corner(r, q, compact, on, opt); }
    drawFlashes(dt); c.shadowBlur = 0; return q;
  }
  // The next gate of a course, or the seconds until the tunnel falls in.
  function course(r, q, on, fast, opt) {
    const home = r[968] === 3, left = r[968] === 2, t = left ? Math.max(0, r[963]) : r[963] + r[964], y = (opt.touch ? 118 : 104) * S; if (r[968] !== 4) { text(home ? `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}` : left ? t.toFixed(1) : `${Math.floor(t / 60)}:${(t % 60).toFixed(2).padStart(5, '0')}`, W / 2, y, left ? 40 : 30, left && on ? R : WHT, 'center', 700); if (left) return; text(home ? '귀환 · 착륙 +2000' : `${r[961]} / ${r[962]}`, W / 2, y + 20 * S, 16, '#7fe8ff', 'center'); } if (fast || !home && r[961] >= r[962]) return;
    const p = q.at([r[965], r[966], r[967]]), far = Math.hypot(r[965], r[966], r[967]), C = '#5fe6ff'; if (p.front && p.x > 0 && p.x < W && p.y > 0 && p.y < H) { const s = Math.max(9 * S, Math.min(60 * S, 46 / far / r[73] * W / 2)); c.strokeStyle = C; c.lineWidth = 1.8 * S; c.beginPath(); c.arc(p.x, p.y, s, 0, 7); c.stroke(); text(far > 950 ? (far / 1000).toFixed(1) : String(Math.round(far / 10) * 10), p.x, p.y + s + 17 * S, 15, C, 'center'); } else { const a = Math.atan2(-p.sy, p.sx), R0 = Math.min(W, H) * .30, x = W / 2 + Math.cos(a) * R0, z = H / 2 + Math.sin(a) * R0; c.save(); c.translate(x, z); c.rotate(a); line([[16 * S, 0], [-6 * S, 10 * S], [-1 * S, 0], [-6 * S, -10 * S]], C, 2.4, true); c.restore(); }
  }
  // How much is left of what the player guards.
  function guard(r, opt, compact, on) {
    const w = 26 * S, x = (compact && opt.touch ? 150 : compact ? 34 : 34) * S, y = (compact && opt.touch ? 26 : 34) * S, low = r[117] <= 1; if (r[26] === 16) { text(`${GUARDED[16]} ${r[117].toFixed(1)}km`, x, y, 17, r[117] < 3 && on ? R : G); return; } text(GUARDED[r[26]] ?? '', x, y, 15, low && on ? R : G); for (let k = 0; k < r[118]; k++) { c.fillStyle = k < r[117] ? low ? R : G : 'rgba(141,255,176,.22)'; c.fillRect(x + k * (w + 4 * S), y + 7 * S, w, 6 * S); }
  }
  function seeker(r, q, on, opt) {
    const s = 44 * S, x = W / 2, y = H / 2; for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) line([[x + a * s * 2.1, y + b * s * 1.3], [x + a * s * 2.1, y + b * s * 2.1], [x + a * s * 1.3, y + b * s * 2.1]], WHT, 1.6);
    if (r[25] === 4) { const y0 = (opt.stats ? 88 : 44) * S; text('미사일 시점', 28 * S, y0, 20, WHT); if (on) { c.fillStyle = R; c.beginPath(); c.arc(17 * S, y0 - 7 * S, 5 * S, 0, 7); c.fill(); } text(`${Math.round(r[62])} m/s`, W - 28 * S, 44 * S, 20, WHT, 'right'); if (r[61] < 1e8) text(`${Math.round(r[61])} m`, x, y + s * 2.1 + 34 * S, 30, r[61] < 500 ? R : WHT, 'center', 700); }
  }
  function warnings(r, q, on, X, Y) {
    if (r[24] < 9000) {
      const near = r[24] < 1200, rate = near ? .16 : .34, lit = blink % rate < rate * .6; if (lit) text('MISSILE', W / 2, Math.min(H * .30, H / 2 - 134 * S), near ? 38 : 30, R, 'center', 700);
      // From where it comes, seen from above.
      const h = r[6] / deg; for (const s of q.shots) if (s.atme) { const a = Math.atan2(s.x, -s.z) - h, R0 = 118 * S, x = W / 2 + Math.sin(a) * R0, y = H / 2 - Math.cos(a) * R0; c.save(); c.translate(x, y); c.rotate(a); c.fillStyle = R; c.beginPath(); c.moveTo(0, 12 * S); c.lineTo(9 * S, -6 * S); c.lineTo(-9 * S, -6 * S); c.fill(); c.restore(); }
    }
    if (r[116] > 0) { text('자동 회복', W / 2, H * .70, 28, A, 'center', 700); return; }
    const down = -r[56]; if (r[2] < Math.max(60, down * 4.2) && down > 12 && r[53] < .5 && on) { text('PULL UP', W / 2, H * .70, 34, R, 'center', 700); line([[W / 2 - 40 * S, H * .62], [W / 2, H * .58], [W / 2 + 40 * S, H * .62]], R, 4); }
    if (r[975] > .15) { if (on) text('STALL', W / 2, H * .64, 40, R, 'center', 700); } else if (r[1008] > 0 && r[53] < .5 && r[2] > 4 && r[0] < r[1008] * 1.16 && on) text('저속', W / 2, H * .64, 22, A, 'center', 700);
  }
  function corner(r, q, compact, on, opt) {
    // Radar, bottom left.
    const m = (compact ? 54 : 78) * S, x = (compact ? 70 : 108) * S, y = opt.touch ? (compact ? 66 : 96) * S : H - (compact ? 70 : 108) * S, h = r[6] / deg, range = 12000, k = m / range, ca = Math.cos(-h), sa = Math.sin(-h);
    if (r[25] !== 1 || compact) { c.fillStyle = 'rgba(4,20,14,.42)'; c.beginPath(); c.arc(x, y, m, 0, 7); c.fill(); c.strokeStyle = 'rgba(141,255,176,.55)'; c.lineWidth = 1.2 * S; for (const s of [1, .5]) { c.beginPath(); c.arc(x, y, m * s, 0, 7); c.stroke(); } text('N', x + Math.sin(-h) * m * .88, y - Math.cos(-h) * m * .88 + 4 * S, 12, G, 'center'); line([[x, y - 6 * S], [x + 4.5 * S, y + 5 * S], [x, y + 2 * S], [x - 4.5 * S, y + 5 * S]], WHT, 1.5, true);
      const spot = (px, pz) => { let a = px * ca - pz * sa, b = px * sa + pz * ca; const l = Math.hypot(a, b); if (l > range) { a *= range / l; b *= range / l; } return [x + a * k, y + b * k, l > range]; };
      for (const t of q.targets) { const [a, b, far] = spot(t.wx, t.wz), color = t.side ? (t.goal ? R : A) : B; if (far && !t.now && !t.goal) continue; c.save(); c.translate(a, b); if (t.kind < 10) { c.rotate(t.heading - h); c.fillStyle = color; c.beginPath(); c.moveTo(0, -5 * S); c.lineTo(3.6 * S, 4 * S); c.lineTo(-3.6 * S, 4 * S); c.fill(); } else { c.fillStyle = color; c.fillRect(-2.6 * S, -2.6 * S, 5.2 * S, 5.2 * S); } c.restore(); if (t.now) { c.strokeStyle = WHT; c.lineWidth = 1.4 * S; c.strokeRect(a - 7 * S, b - 7 * S, 14 * S, 14 * S); } }
      for (const s of q.shots) { const [a, b] = spot(s.x, s.z); c.fillStyle = s.mine ? WHT : R; c.beginPath(); c.arc(a, b, 2 * S, 0, 7); c.fill(); } }
    // Buttons carry their own numbers, so with them only the state of the aircraft is left.
    if (opt.touch && !opt.bare) return health(r, W - 24 * S, 34 * S); arms(r, W - 26 * S, opt.touch ? 40 * S : H - 128 * S, on);
  }
  function health(r, x, y) { const hp = Math.round(r[9]); text('기체', x - 92 * S, y, 17, hp < 35 ? R : 'rgba(141,255,176,.65)', 'right'); c.fillStyle = 'rgba(141,255,176,.22)'; c.fillRect(x - 78 * S, y - 9 * S, 78 * S, 8 * S); c.fillStyle = hp < 35 ? R : hp < 65 ? A : G; c.fillRect(x - 78 * S, y - 9 * S, 78 * S * hp / 100, 8 * S); }
  function arms(r, x, y, on) {
    const row = (n, v, sel, yy, bars) => { text(n, x - 92 * S, yy, 17, sel ? WHT : 'rgba(141,255,176,.65)', 'right', sel ? 700 : 600); text(v, x, yy, sel ? 25 : 19, v <= 5 && on ? A : sel ? WHT : G, 'right', 700); if (bars) bars.forEach((t, i) => { const w = 78 * S / bars.length - 3 * S, a = x - 78 * S + i * (w + 3 * S); c.fillStyle = 'rgba(141,255,176,.22)'; c.fillRect(a, yy + 6 * S, w, 3 * S); c.fillStyle = t > 0 ? A : G; c.fillRect(a, yy + 6 * S, w * (1 - Math.min(1, t)), 3 * S); }); if (sel) line([[x - 176 * S, yy - 11 * S], [x - 168 * S, yy - 5 * S], [x - 176 * S, yy + 1 * S]], WHT, 2); };
    row('미사일', r[10], !r[14], y, [r[15] / 3.4, r[16] / 3.4]); row('다중 유도', r[11], !!r[14], y + 32 * S, [r[17] / 7, r[18] / 7, r[19] / 7, r[20] / 7]); row('기총', r[12], false, y + 60 * S); row('플레어', r[13], false, y + 82 * S);
    health(r, x, y + 106 * S);
  }
  function drawFlashes(dt) { const top = H * (H < 480 * S ? .37 : .235); flashes = flashes.filter(f => (f.t += dt) < 1.7); flashes.forEach((f, i) => { const a = Math.min(1, f.t * 9) * Math.min(1, (1.7 - f.t) * 3), k = 1 + Math.max(0, .12 - f.t) * 3; c.globalAlpha = a; text(f.s, W / 2, top + i * 40 * S, 36 * k, f.color, 'center', 700); if (f.sub) text(f.sub, W / 2, top + i * 40 * S + 22 * S, 16, f.color, 'center'); c.globalAlpha = 1; }); }
  return { draw, flash, read, clear() { c.clearRect(0, 0, canvas.width, canvas.height); flashes = []; } };
}

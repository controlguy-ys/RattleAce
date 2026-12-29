// scenes.mjs PORT SERVER OUTDIR [NAMES] : plays the same scenes by script every time and takes pictures of them without the display. With an
// older copy of web/ on another port (SERVER) one sees what a change did. Tells what the card needed, and for the smoke alone.
import { open } from './drive.mjs'; import fs from 'node:fs'; const [port, server, dir, names] = process.argv.slice(2); fs.mkdirSync(dir, { recursive: true });
const near = (kind, back, right, up, id = 0, turn = 0) => `{ g.call('stage', 64, 36, 64, 36, 0); const r = g.report, f = Math.round; for (let i = 0; i < r[119]; i++) { const k = 120 + i * 10; if (r[k + 4] !== ${kind} || ${id} && r[k + 7] !== ${id}) continue; const h = r[k + 9], s = Math.sin(h), c = Math.cos(h), q = [0, 1, 2].map(j => r[k + j] + r[88 + j] + r[94 + j]), p = [q[0] - s * ${back} + c * ${right}, q[1] + ${up}, q[2] + c * ${back} + s * ${right}]; g.call('command', 10, f(p[0]), f(p[1]), f(p[2])); g.call('command', 11, f(Math.atan2(q[0] - p[0], p[2] - q[2]) * 57.3 + ${turn}), 70, 0); g.call('command', 14, r[k + 7], 0, 0); globalThis.hit = r[k + 7]; break; } }`;
const wait = '{ const f = g.call; for (let i = 0; i < 90 * 60 && g.report[27] < 1; i++) { f("step", 16667); if (i % 30 === 0) f("stage", 64, 36, 64, 36, 32); } for (let i = 0; i < 30; i++) f("step", 16667); }';
const later = `{ const f = g.call; for (let i = 0; i < 40 * 60 && g.report[27] < 3; i++) { f('step', 16667); if (i % 60 === 0) f('command', 13, 0, 0, 0); if (i % 30 === 0) f('stage', 64, 36, 64, 36, 32); } }`;
const clear = "g.call('command', 17, 1, 0, 0);"; const at = (x, y, z, h, v = 200) => [[.05, {}, [10, x, y, z], [11, h, v]]], S = {
  bombers: { mission: 13, view: 2, todo: [[4, {}]], poke: wait + near(19, 120, 50, 30), n: 26 },
  fortress: { mission: 14, view: 2, todo: [[1, {}]], poke: near(21, -260, 70, 42, 125), n: 26 },
  train: { mission: 16, view: 2, todo: [[1.5, {}]], poke: near(24, -75, 48, 14), n: 26 },
  hull: { mission: 15, view: 2, todo: [[.5, {}]], poke: later + clear + near(23, -150, -190, 60), n: 26 },
  broadside: { mission: 15, view: 2, todo: [[.5, {}]], poke: later + clear + near(23, 330, -110, 80), n: 26 },
  blast: { mission: 13, view: 2, todo: [[4, {}]], poke: wait + near(19, 330, 40, 30) + `g.call('command', 20, globalThis.hit ?? 0, 0, 0);`, n: 60 },
  early: { mission: 13, view: 2, todo: [[4, {}]], poke: wait + near(19, 330, 40, 30) + `g.call('command', 20, globalThis.hit ?? 0, 0, 0);`, n: 24 },
  hit: { mission: 0, view: 2, todo: at(2000, 420, 9000, 90, 120), poke: "g.call('command', 21, 130, 10, 6)", n: 22 },
  cloud: { mission: 0, view: 2, todo: at(2000, 420, 9000, 90, 120), poke: "g.call('command', 21, 260, 16, 6)", n: 100 },
  town: { mission: 0, view: 2, todo: at(4500, 120, 6500, 60, 70), poke: "g.call('command', 21, 520, 30, -1000)", n: 60 },
  wreck: { mission: 13, view: 2, todo: [[4, {}]], poke: wait + near(19, 330, 40, 30) + `g.call('command', 20, globalThis.hit ?? 0, 0, 0);`, n: 170 },
  battleship: { mission: 15, view: 2, todo: [[.5, {}]], poke: later + near(23, -400, 190, 45), n: 26 },
  close: { mission: 15, view: 2, todo: [[.5, {}]], poke: later + near(23, -150, 120, 22), n: 26 },
  crest: { mission: 15, view: 2, todo: at(-9000, 26, 26000, 200, 70), n: 26 },
  burst: { mission: 15, view: 2, todo: at(-9000, 60, 26000, 200, 70), poke: "g.call('command', 21, 330, 20, -1000)", n: 75 },
  destroyer: { mission: 15, view: 2, todo: [[.5, {}]], poke: near(14, -260, 120, 40), n: 26 },
  deck: { mission: 0, view: 0, todo: [[.05, {}, [15, 2]]], poke: 'g.input[8] = .8; g.input[9] = -.12; g.input[16] = 1.3;', n: 60 },
  farms: { mission: 0, view: 2, todo: at(6500, 650, 9500, 60, 90), n: 22 },
  high: { mission: 0, view: 2, todo: at(9500, 2600, 13500, 330, 160), n: 22 },
  low: { mission: 0, view: 2, todo: at(6900, 130, 9300, 60, 90), n: 22 },
  town: { mission: 0, view: 2, todo: at(1600, 900, 15500, 0, 90), n: 22 },
  street: { mission: 0, view: 2, todo: at(2048, 260, 14300, 0, 90), n: 22 },
  canyon: { mission: 0, view: 2, todo: at(2048, 120, 13700, 0, 90), n: 22 },
  above: { mission: 0, view: 2, todo: at(300, 330, 14600, 40, 90), n: 22 },
  hamlet: { mission: 0, view: 2, todo: at(7300, 120, 9050, 60, 70), n: 22 },
  coast: { mission: 0, view: 2, todo: at(-23000, 700, 19400, 100, 90), n: 22 },
  night: { mission: 5, view: 0, todo: at(-2600, 110, 12180, 84, 200), n: 22 },
  nightrain: { mission: 5, view: 1, todo: at(-3200, 230, 12300, 88, 200), n: 22 },
  roofs: { mission: 4, view: 2, todo: at(-700, 170, 11800, 60, 90), n: 22 },
  chase: { mission: 0, view: 0, todo: at(6500, 900, 9500, 60), n: 22 },
  storm: { mission: 15, view: 1, todo: at(-9000, 60, 26000, 200), n: 26 }, calm: { mission: 9, view: 2, todo: at(-9000, 45, 26000, 120), n: 26 },
  oak: { mission: 0, view: 2, todo: at(4500, 55, 6500, 60, 60), n: 26 },
  railway: { mission: 16, view: 2, todo: [[1.5, {}]], poke: near(24, -260, 95, 60), n: 26 },
  wood: { mission: 16, view: 2, todo: at(-2600, 900, 1500, 300, 60), n: 26 }, forest: { mission: 0, view: 2, todo: at(3000, 1150, -3000, 200), n: 26 }, field: { mission: 9, view: 2, todo: at(5200, 160, 9000, 40), n: 26 } };
const p = await open(`http://localhost:${server}/view.html?w=1280&h=720${process.env.QUERY ?? ''}`, { port: +port, w: 1280, h: 720, keep: true }); await p.until('window.ready === true', 40000);
for (const n of (names ? names.split(',') : Object.keys(S))) { await p.eval(`window.out = null; play(${JSON.stringify(S[n])}).then(r => { window.out = r; }, e => { window.out = { errors: [String(e.stack ?? e)], ms: {} }; }); 0`); await p.until('window.out !== null', 40000); const r = await p.eval('window.out'); console.log(n.padEnd(7), r?.total?.toFixed(1), 'smoke', r?.ms?.smoke?.toFixed(2), 'cpu', r?.stage?.toFixed(1), 'see', r?.ms?.see?.toFixed(1), 'puffs', r?.puffs, 'hgt', r?.r?.[2], 'phase', r?.r?.[27], (r?.errors ?? []).join(' ').slice(0, 900)); await p.shot(`${dir}/${n}.jpg`); }
await p.close();

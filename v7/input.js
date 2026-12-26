// Keys, mouse, gamepads and touch, all turned into the few numbers that Rattle reads (see `key` in src/game.rs).
import { VIEWS } from './text.js';
export const I = { PULL: 0, BANK: 1, PEDAL: 2, POWER: 3, FIRE: 4, GUN: 5, FLARE: 6, BRAKE: 7, LOOK_X: 8, LOOK_Y: 9, LOOSE: 10, WATCH: 11, HELP: 12, SHOTCAM: 13, LOOKING: 14, FAR: 15, ZOOM: 16, EASY: 17 };
export function makeInput({ input, report, set, command, pause, playing, root, touch, chart }) {
  const down = new Set(), stick = { x: 0, y: 0, p: 0 }, mouse = { x: 0, y: 0, l: false, r: false, look: false, lx: 0, ly: 0, free: false, held: false }, round = { x: 2.5, y: -.22 }, pad = { was: [], mute: false };
  // The mouse is a stick. Where a page may not hold on to it, the place of the pointer counts instead.
  const own2 = () => document.pointerLockElement === root, reach = () => Math.min(root.clientWidth, root.clientHeight) * .36, refused = () => { if (!mouse.held) mouse.free = true; };
  function grab() { if (!set.mouse || mouse.free || own2()) return false; try { const q = root.requestPointerLock?.(); if (q?.catch) q.catch(refused); else if (!root.requestPointerLock) refused(); } catch { refused(); } return true; }
  document.addEventListener('pointerlockerror', refused); document.addEventListener('pointerlockchange', () => { if (own2()) mouse.held = true; mouse.x = mouse.y = 0; });
  const own = new Set(['KeyW', 'KeyA', 'KeyS', 'KeyD', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space', 'Enter', 'Tab', 'ShiftLeft', 'ShiftRight', 'KeyZ', 'KeyX', 'KeyQ', 'KeyE', 'KeyC', 'KeyF']);
  addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return; if (!playing()) return; if (own.has(e.code)) e.preventDefault(); if (e.repeat) return; down.add(e.code); if (/^Digit\d$/.test(e.code)) command(8, VIEWS[(+e.code[5] + 9) % 10][0]);
    switch (e.code) { case 'Tab': case 'KeyT': command(1); break; case 'KeyV': command(2); break; case 'KeyG': command(3); break; case 'KeyR': command(4); break; case 'KeyN': command(6); break; case 'KeyB': command(7); break; case 'KeyM': chart(); break; case 'Escape': case 'KeyP': pause(); break; }
  });
  addEventListener('keyup', e => down.delete(e.code)); addEventListener('blur', () => { down.clear(); mouse.l = mouse.r = false; });
  root.addEventListener('wheel', e => { if (playing()) touch.zoom = Math.max(.6, Math.min(3, touch.zoom * Math.exp(e.deltaY * .0012))); }, { passive: true });
  root.addEventListener('contextmenu', e => e.preventDefault());
  root.addEventListener('pointerdown', e => { if (!playing() || e.pointerType === 'touch') return; if (grab()) return; if (e.button === 0) mouse.l = true; if (e.button === 2) mouse.r = true; if (e.button === 1) { mouse.look = true; e.preventDefault(); } });
  addEventListener('pointerup', e => { if (e.pointerType === 'touch') return; if (e.button === 0) mouse.l = false; if (e.button === 2) mouse.r = false; if (e.button === 1) mouse.look = false; });
  addEventListener('pointermove', e => { if (!playing() || e.pointerType === 'touch') return; if (mouse.look) turn(e.movementX, e.movementY);  else if (set.mouse && mouse.free) { const r = root.getBoundingClientRect(), k = set.sense / reach(); mouse.x = Math.max(-1, Math.min(1, (e.clientX - r.x - r.width / 2) * k)); mouse.y = Math.max(-1, Math.min(1, (e.clientY - r.y - r.height / 2) * k)); } else if (set.mouse && own2()) { const k = .0042 * set.sense; mouse.x = Math.max(-1, Math.min(1, mouse.x + e.movementX * k)); mouse.y = Math.max(-1, Math.min(1, mouse.y + e.movementY * k)); } });
  const toward = (a, b, s) => a + Math.max(-s, Math.min(s, b - a)), curve = v => Math.abs(v) < .10 ? 0 : Math.sign(v) * ((Math.abs(v) - .10) / .90) ** 1.6;
  const gamepad = () => { try { return [...(navigator.getGamepads?.() ?? [])].find(q => q && q.connected && q.mapping === 'standard'); } catch { return undefined; } };
  const rumble = (strong, weak, ms) => { try { gamepad()?.vibrationActuator?.playEffect?.('dual-rumble', { duration: ms, strongMagnitude: strong, weakMagnitude: weak })?.catch?.(() => {}); } catch { /* it has no motors */ } };
  // Looking around: it springs back, except from the camera that goes round the aircraft.
  const turn = (x, y) => { if (report[25] === 13) { round.x += x * .006; round.y = Math.max(-1.35, Math.min(1.1, round.y - y * .005)); } else { mouse.lx = Math.max(-2.8, Math.min(2.8, mouse.lx + x * .006)); mouse.ly = Math.max(-.7, Math.min(1.2, mouse.ly - y * .005)); } };
  function poll(dt) {
    const k = (...c) => c.some(q => down.has(q)) ? 1 : 0, flip = set.invert ? -1 : 1;
    const g = gamepad(); if (g && pad.mute && !g.buttons.some(q => q.pressed)) pad.mute = false;
    const b = n => !!g && !pad.mute && (g.buttons[n]?.pressed ?? false);
    const tx = k('KeyD', 'ArrowRight') - k('KeyA', 'ArrowLeft'), ty = (k('KeyS', 'ArrowDown') - k('KeyW', 'ArrowUp')) * flip, tp = Math.max(-1, Math.min(1, k('KeyE') - k('KeyQ') + b(5) - b(4)));
    // A key is all or nothing, so the stick takes a moment to get there and hurries back.
    const go = (v, t, a, b) => toward(v, t, dt * (t && Math.sign(t) === Math.sign(v || t) ? a : b)); stick.x = go(stick.x, tx, 4.2, 8); stick.y = go(stick.y, ty, 2.5, 7); stick.p = go(stick.p, tp, 3, 6);
    let x = stick.x, y = stick.y, p = stick.p, pw = k('ShiftLeft', 'ShiftRight') - k('KeyZ'), fire = k('Enter', 'KeyK') || (mouse.r ? 1 : 0), gun = k('Space') || (mouse.l ? 1 : 0), flare = k('KeyF'), loose = k('KeyX'), watch = k('KeyC'), lx = 0, ly = 0;
    if (set.mouse && mouse.free) { const c = v => Math.abs(v) < .05 ? 0 : Math.sign(v) * ((Math.abs(v) - .05) / .95) ** 1.35; x += c(mouse.x); y += c(mouse.y) * flip; } else if (set.mouse && own2()) { x += mouse.x; y += mouse.y * flip; const f = Math.exp(-dt * 1.1); mouse.x *= f; mouse.y *= f; } else mouse.x = mouse.y = 0;
    if (touch.dx || touch.dy) { turn(touch.dx, touch.dy); touch.dx = touch.dy = 0; }
    if (!mouse.look && !touch.look) { const f = Math.exp(-dt * 7); mouse.lx *= f; mouse.ly *= f; } lx += mouse.lx; ly += mouse.ly;
    if (touch.on) { x += touch.x; y += touch.y * flip; } p += touch.p; fire ||= touch.fire; gun ||= touch.gun; flare ||= touch.flare;
    if (g) {
      const v = n => pad.mute ? 0 : g.buttons[n]?.value ?? 0, edge = n => b(n) && !pad.was[n];
      x += curve(g.axes[0]); y += curve(g.axes[1]) * flip; pw += v(7) - v(6); gun ||= b(0); fire ||= b(1); if (edge(2)) command(4); if (edge(3)) command(1); if (b(10) && b(11)) flare = 1; if (edge(12)) flare = 1; if (edge(13)) command(3); if (edge(8)) command(2); if (edge(9)) pause(); loose ||= b(6) && b(7); watch ||= b(3) && pad.held > .3; pad.held = b(3) ? (pad.held ?? 0) + dt : 0; lx += curve(g.axes[2]) * 2.4; ly -= curve(g.axes[3]) * 1.0; pad.was = g.buttons.map(q => q.pressed);
    }
    // The lever says where the power should be; keys and triggers say which way it goes, and then it follows them.
    if (Math.abs(pw) > .05) touch.power = null; const brake = touch.brake || pw < -.2; if (touch.power !== null) pw = Math.max(-1, Math.min(1, (touch.power - report[7]) * 12));
    if (report[25] === 13) { round.x += (lx - mouse.lx) * dt; round.y = Math.max(-1.35, Math.min(1.1, round.y + (ly - mouse.ly) * dt)); lx = round.x; ly = round.y; } input[I.ZOOM] = touch.zoom; if (tx || ty || g) touch.used = false; input[I.EASY] = +(set.easy && touch.used);
    const c = v => Math.max(-1, Math.min(1, v)); input[I.PULL] = c(y); input[I.BANK] = c(x); input[I.PEDAL] = c(p); input[I.POWER] = c(pw); input[I.FIRE] = +!!fire; input[I.GUN] = +!!gun; input[I.FLARE] = +!!flare; input[I.LOOSE] = +!!loose; input[I.WATCH] = +!!watch; input[I.LOOK_X] = lx; input[I.LOOK_Y] = ly; input[I.HELP] = +!set.real; input[I.SHOTCAM] = set.shotcam;
    input[I.BRAKE] = +brake;
  }
  // After a menu, buttons count only once they have been let go.
  return { poll, grab, gamepad, rumble, stick: () => set.mouse && (mouse.free || own2()) ? [mouse.x, mouse.y] : null, clear() { down.clear(); touch.clear(); mouse.l = mouse.r = false; stick.x = stick.y = stick.p = 0; pad.mute = true; } };
}

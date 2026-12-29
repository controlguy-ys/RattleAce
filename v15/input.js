// Keys, mouse, gamepads and touch, all turned into the few numbers that Rattle reads (see `key` in src/game.rs).
// Keys and buttons are where players of flight action games expect them. Only its left Ctrl is Z here, since Ctrl+W closes the page.
export const I = { PULL: 0, BANK: 1, PEDAL: 2, POWER: 3, FIRE: 4, GUN: 5, FLARE: 6, BRAKE: 7, LOOK_X: 8, LOOK_Y: 9, LOOSE: 10, WATCH: 11, HELP: 12, SHOTCAM: 13, LOOKING: 14, FAR: 15, ZOOM: 16, EASY: 17, LEVEL: 18, BLUR: 19 };
const CRUISE = .60; // Where the lever goes when nobody asks for more or less.
export function makeInput({ input, report, set, command, order, pause, playing, root, touch, chart }) {
  const down = new Set(), stick = { x: 0, y: 0, p: 0 }, mouse = { x: 0, y: 0, l: false, r: false, m: false, lx: 0, ly: 0, free: false, held: false }, round = { x: 2.5, y: -.22 }, pad = { was: [], mute: false, both: false };
  // One button with two meanings: a short press counts when it is let go, a long one as soon as it is long.
  const press = (long, tap, hold) => { let t = 0, hit = false; return { hit() { hit = true; }, clear() { t = 0; hit = false; }, poll(on, dt) { const was = t; if (on) { hit = true; t += dt; if (was <= long && t > long) hold?.(); } else { t = 0; if (hit && was <= long) { hit = false; tap(); } hit = false; } return t > long; } }; };
  const aim = press(.26, () => command(1)), eye = press(.4, () => command(2), () => command(2, 1)); let ctrl = -1e9, rolled = 0;
  // The mouse is a stick. Where a page may not hold on to it, the place of the pointer counts instead.
  const own2 = () => document.pointerLockElement === root, reach = () => Math.min(root.clientWidth, root.clientHeight) * .36, refused = () => { if (!mouse.held) mouse.free = true; };
  function grab() { if (!set.mouse || mouse.free || own2()) return false; try { const q = root.requestPointerLock?.(); if (q?.catch) q.catch(refused); else if (!root.requestPointerLock) refused(); } catch { refused(); } return true; }
  document.addEventListener('pointerlockerror', refused); document.addEventListener('pointerlockchange', () => { if (own2()) mouse.held = true; mouse.x = mouse.y = 0; });
  const own = new Set(['KeyW', 'KeyA', 'KeyS', 'KeyD', 'KeyQ', 'KeyE', 'Space', 'KeyZ', 'ShiftLeft', 'ShiftRight', 'KeyC', 'KeyJ', 'KeyL', 'KeyK', 'KeyI', 'KeyT', 'KeyX', 'KeyV', 'KeyF', 'KeyR', 'KeyM', 'Tab', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight']);
  addEventListener('keydown', e => {
    if (!playing()) return; if (own.has(e.code)) e.preventDefault(); if (e.ctrlKey) ctrl = performance.now(); if (e.ctrlKey || e.metaKey || e.altKey || e.repeat) return; down.add(e.code);
    switch (e.code) { case 'KeyT': aim.hit(); break; case 'KeyV': eye.hit(); break; case 'KeyK': case 'KeyI': command(4); break; case 'Digit1': command(4, 1); break; case 'Digit2': command(4, 2); break; case 'ArrowUp': order(1); break; case 'ArrowDown': order(2); break; case 'ArrowLeft': order(3); break; case 'ArrowRight': order(4); break; case 'KeyR': command(3); break; case 'KeyN': command(6); break; case 'KeyB': command(7); break; case 'KeyM': chart(); break; case 'Escape': case 'KeyP': pause(); break; }
  });
  // Whoever reaches for the Ctrl of the other game and then pushes the nose down is asked before the page closes.
  addEventListener('beforeunload', e => { if (playing() && performance.now() - ctrl < 1500) e.preventDefault(); });
  addEventListener('keyup', e => down.delete(e.code)); addEventListener('blur', () => { down.clear(); mouse.l = mouse.r = mouse.m = false; });
  root.addEventListener('wheel', e => { if (!playing()) return; if (down.has('KeyF')) { touch.zoom = Math.max(.6, Math.min(3, touch.zoom * Math.exp(e.deltaY * .0012))); return; } const now = performance.now(); if (Math.abs(e.deltaY) > 3 && now - rolled > 110) command(4); rolled = now; }, { passive: true });
  root.addEventListener('contextmenu', e => e.preventDefault());
  root.addEventListener('pointerdown', e => { if (!playing() || e.pointerType === 'touch') return; if (grab()) return; if (e.button === 0) mouse.l = true; if (e.button === 2) mouse.r = true; if (e.button === 1) { mouse.m = true; aim.hit(); e.preventDefault(); } });
  addEventListener('pointerup', e => { if (e.pointerType === 'touch') return; if (e.button === 0) mouse.l = false; if (e.button === 2) mouse.r = false; if (e.button === 1) mouse.m = false; });
  addEventListener('pointermove', e => { if (!playing() || e.pointerType === 'touch') return; if (down.has('KeyF')) turn(e.movementX, e.movementY); else if (set.mouse && mouse.free) { const r = root.getBoundingClientRect(), k = set.sense / reach(); mouse.x = Math.max(-1, Math.min(1, (e.clientX - r.x - r.width / 2) * k)); mouse.y = Math.max(-1, Math.min(1, (e.clientY - r.y - r.height / 2) * k)); } else if (set.mouse && own2()) { const k = .0042 * set.sense; mouse.x = Math.max(-1, Math.min(1, mouse.x + e.movementX * k)); mouse.y = Math.max(-1, Math.min(1, mouse.y + e.movementY * k)); } });
  const toward = (a, b, s) => a + Math.max(-s, Math.min(s, b - a)), curve = v => Math.abs(v) < .10 ? 0 : Math.sign(v) * ((Math.abs(v) - .10) / .90) ** 1.6;
  const gamepad = () => { try { return [...(navigator.getGamepads?.() ?? [])].find(q => q && q.connected && q.mapping === 'standard'); } catch { return undefined; } };
  const rumble = (strong, weak, ms) => { try { gamepad()?.vibrationActuator?.playEffect?.('dual-rumble', { duration: ms, strongMagnitude: strong, weakMagnitude: weak })?.catch?.(() => {}); } catch { /* it has no motors */ } };
  // Looking around: it springs back, except from the camera that goes round the aircraft.
  const turn = (x, y) => { if (report[25] === 13) { round.x += x * .006; round.y = Math.max(-1.35, Math.min(1.1, round.y - y * .005)); } else { mouse.lx = Math.max(-2.8, Math.min(2.8, mouse.lx + x * .006)); mouse.ly = Math.max(-.7, Math.min(1.2, mouse.ly - y * .005)); } };
  function poll(dt) {
    const k = (...c) => c.some(q => down.has(q)) ? 1 : 0, flip = set.invert ? -1 : 1;
    const g = gamepad(); if (g && pad.mute && !g.buttons.some(q => q.pressed)) pad.mute = false;
    const b = n => !!g && !pad.mute && (g.buttons[n]?.pressed ?? false);
    const tx = k('KeyD') - k('KeyA'), ty = (k('KeyS') - k('KeyW')) * flip, tp = Math.max(-1, Math.min(1, k('KeyE') - k('KeyQ') + b(5) - b(4)));
    // A key is all or nothing, so the stick takes a moment to get there and hurries back.
    const go = (v, t, a, b) => toward(v, t, dt * (t && Math.sign(t) === Math.sign(v || t) ? a : b)); stick.x = go(stick.x, tx, 4.2, 8); stick.y = go(stick.y, ty, 2.5, 7); stick.p = go(stick.p, tp, 3, 6);
    let x = stick.x, y = stick.y, p = stick.p, pw = k('Space') - k('KeyZ'), fire = k('KeyL') || (mouse.r ? 1 : 0), gun = k('KeyJ') || (mouse.l ? 1 : 0), flare = k('KeyX'), loose = k('ShiftLeft', 'ShiftRight') || k('Space') * k('KeyZ'), level = k('KeyC') || k('KeyQ') * k('KeyE'), lx = (k('Digit0', 'Numpad6') - k('Digit9', 'Numpad4')) * 2.4, ly = k('Digit7', 'Numpad8') - k('Digit8', 'Numpad2');
    if (set.mouse && mouse.free) { const c = v => Math.abs(v) < .05 ? 0 : Math.sign(v) * ((Math.abs(v) - .05) / .95) ** 1.35; x += c(mouse.x); y += c(mouse.y) * flip; } else if (set.mouse && own2()) { x += mouse.x; y += mouse.y * flip; const f = Math.exp(-dt * 1.1); mouse.x *= f; mouse.y *= f; } else mouse.x = mouse.y = 0;
    if (touch.dx || touch.dy) { turn(touch.dx, touch.dy); touch.dx = touch.dy = 0; }
    if (!k('KeyF') && !touch.look) { const f = Math.exp(-dt * 7); mouse.lx *= f; mouse.ly *= f; } lx += mouse.lx; ly += mouse.ly;
    if (touch.on) { x += touch.x; y += touch.y * flip; } p += touch.p; fire ||= touch.fire; gun ||= touch.gun; flare ||= touch.flare;
    if (g) {
      const v = n => pad.mute ? 0 : g.buttons[n]?.value ?? 0, edge = n => b(n) && !pad.was[n];
      x += curve(g.axes[0]); y += curve(g.axes[1]) * flip; pw += v(7) - v(6); gun ||= b(0); fire ||= b(1); if (edge(2)) command(4); if (edge(12)) order(1); if (edge(13)) order(2) || command(3); if (edge(14)) order(3); if (edge(15)) order(4); if (edge(8) || edge(17)) chart(); if (edge(9)) pause(); loose ||= b(6) && b(7); level ||= b(4) && b(5); if (b(10) && b(11)) { flare = 1; pad.both = true; eye.clear(); } else if (!b(10) && !b(11)) pad.both = false; lx += curve(g.axes[2]) * 2.4; ly -= curve(g.axes[3]) * 1.0; pad.was = g.buttons.map(q => q.pressed);
    }
    const watch = aim.poll(k('KeyT') || mouse.m || b(3), dt); eye.poll(k('KeyV') || b(11) && !pad.both, dt); if (loose) pw = 0;
    // The lever says where the power should be; keys and triggers say which way it goes. Let go of them in the air, and
    // it comes back to where the aircraft cruises.
    if (Math.abs(pw) > .05) touch.power = null; const brake = touch.brake || pw < -.2; if (touch.power !== null) pw = Math.max(-1, Math.min(1, (touch.power - report[7]) * 12)); else if (Math.abs(pw) <= .05 && !loose && !touch.used && report[53] < .05 && report[2] > 25) pw = Math.max(-.5, Math.min(.5, (CRUISE - report[7]) * 4));
    if (report[25] === 13) { round.x += (lx - mouse.lx) * dt; round.y = Math.max(-1.35, Math.min(1.1, round.y + (ly - mouse.ly) * dt)); lx = round.x; ly = round.y; } input[I.ZOOM] = touch.zoom; if (tx || ty || g) touch.used = false; input[I.EASY] = +(touch.used ? set.easy : set.way === 'standard'); input[I.LEVEL] = +!!level; input[I.BLUR] = +!!set.blur;
    const c = v => Math.max(-1, Math.min(1, v)); input[I.PULL] = c(y); input[I.BANK] = c(x); input[I.PEDAL] = c(p); input[I.POWER] = c(pw); input[I.FIRE] = +!!fire; input[I.GUN] = +!!gun; input[I.FLARE] = +!!flare; input[I.LOOSE] = +!!loose; input[I.WATCH] = +!!watch; input[I.LOOK_X] = lx; input[I.LOOK_Y] = ly; input[I.HELP] = +!set.real; input[I.SHOTCAM] = set.shotcam;
    input[I.BRAKE] = +brake;
  }
  // After a menu, buttons count only once they have been let go.
  return { poll, grab, gamepad, rumble, stick: () => set.mouse && (mouse.free || own2()) ? [mouse.x, mouse.y] : null, sony: () => /054c|dualsense|dualshock/i.test(gamepad()?.id ?? ''), clear() { down.clear(); touch.clear(); aim.clear(); eye.clear(); mouse.l = mouse.r = mouse.m = false; stick.x = stick.y = stick.p = 0; pad.mute = true; pad.both = false; } };
}

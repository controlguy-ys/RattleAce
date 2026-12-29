// The controls under the thumbs. The left half of the screen is a stick that begins where the thumb comes down; the
// right hand has the weapons, the lever and the rudder. Free places turn the camera, and a tap takes a target.
const lim = (v, a = -1, b = 1) => Math.max(a, Math.min(b, v)), $ = i => document.getElementById(i);
export function makeTouch({ root, set, command, pause, playing, report, pick }) {
  const t = { x: 0, y: 0, on: false, p: 0, power: null, brake: false, fire: false, gun: false, flare: false, look: false, dx: 0, dy: 0, zoom: 1, used: false };
  const box = $('touch'), field = $('field'), stick = $('stick'), knob = stick.firstElementChild, lever = $('lever'), grip = lever.querySelector('i'), pedal = $('rudder'), foot = pedal.querySelector('i'), views = $('views');
  const buzz = ms => { try { navigator.vibrate?.(ms); } catch { /* it cannot shake */ } }, hold = (e, el) => { try { el.setPointerCapture(e.pointerId); } catch { /* already gone */ } };
  const hit = (el, on) => el.classList.toggle('hit', on);

  // ---------------------------------------------------------------- stick, camera and taps
  const down = new Map(); let sid = null, ox = 0, oy = 0, pinch = 0;
  const reach = () => 56 * set.size / set.stick;
  function lay(x, y) { stick.style.left = `${x}px`; stick.style.top = `${y}px`; stick.classList.add('held'); }
  function bend(e) {
    const R = reach(), b = root.getBoundingClientRect(); let dx = e.clientX - ox, dy = e.clientY - oy; const l = Math.hypot(dx, dy);
    // A thumb that goes further takes the stick along, so that turning back works at once.
    if (l > R * 1.12) { const k = 1 - R * 1.12 / l; ox += dx * k; oy += dy * k; dx = e.clientX - ox; dy = e.clientY - oy; lay(ox - b.x, oy - b.y); }
    // Close to the edge of the screen the way that is left counts as the whole way.
    const left = Math.min(R, Math.max(18, ox - b.x - 10)), low = Math.min(R, Math.max(18, b.bottom - oy - 10)), sx = lim(dx / (dx < 0 ? left : R)), sy = lim(dy / (dy > 0 ? low : R));
    // Each way by itself is dull in the middle, so that pulling straight back does not also roll.
    const curve = (v, k) => Math.abs(v) < .07 ? 0 : Math.sign(v) * lim(((Math.abs(v) - .07) / .86) ** k, 0, 1); t.x = curve(sx, set.easy ? 1.15 : 1.7); t.y = curve(sy, 1.45); knob.style.transform = `translate(${lim(dx, -R, R)}px, ${lim(dy, -R, R)}px)`;
  }
  function loose() { sid = null; t.on = false; t.x = t.y = 0; knob.style.transform = ''; stick.classList.remove('held'); stick.style.left = stick.style.top = ''; }
  field.addEventListener('pointerdown', e => {
    if (!playing()) return; e.preventDefault(); hold(e, field); t.used = true; const b = root.getBoundingClientRect(), x = e.clientX - b.x, q = { x: e.clientX, y: e.clientY, x0: e.clientX, y0: e.clientY, at: performance.now(), far: 0, stick: sid === null && x < b.width * (b.width < b.height ? .5 : .42) };
    down.set(e.pointerId, q); views.hidden = true; if (q.stick) { sid = e.pointerId; ox = e.clientX; oy = e.clientY; t.on = true; lay(x, e.clientY - b.y); } pinch = 0;
  });
  field.addEventListener('pointermove', e => {
    const q = down.get(e.pointerId); if (!q) return; const mx = e.clientX - q.x, my = e.clientY - q.y; q.x = e.clientX; q.y = e.clientY; q.far = Math.max(q.far, Math.hypot(q.x - q.x0, q.y - q.y0)); if (q.stick) return bend(e);
    const two = [...down.values()].filter(v => !v.stick); if (two.length > 1) { const l = Math.hypot(two[0].x - two[1].x, two[0].y - two[1].y); if (pinch) t.zoom = lim(t.zoom * pinch / Math.max(l, 1), .6, 3); pinch = l; return; }
    if (q.far > 9) { t.look = true; t.dx += mx; t.dy += my; }
  });
  const up = e => { const q = down.get(e.pointerId); if (!q) return; down.delete(e.pointerId); pinch = 0; if (q.stick) loose(); if (![...down.values()].some(v => !v.stick)) t.look = false; if (e.type === 'pointerup' && q.far < 10 && performance.now() - q.at < 260 && pick(q.x, q.y)) buzz(8); };
  field.addEventListener('pointerup', up); field.addEventListener('pointercancel', up);

  // ---------------------------------------------------------------- the lever: it stays where it is put
  let lid = null, ly = 0, over = 0;
  lever.addEventListener('pointerdown', e => { e.preventDefault(); lid = e.pointerId; hold(e, lever); ly = e.clientY; over = 0; t.power ??= report[7]; t.used = true; hit(lever, true); });
  lever.addEventListener('pointermove', e => {
    if (e.pointerId !== lid) return; let d = (ly - e.clientY) / (lever.clientHeight * .82); ly = e.clientY; const was = t.power;
    // It catches where the burner begins, and pulling on below the end holds the brake.
    if (was <= .8 && was + d > .8 && (over += d) < .10) { t.power = .8; return; } if (d < 0 || was > .8) over = 0;
    if (was + d < 0) { t.sunk = Math.min(.3, (t.sunk ?? 0) - (was + d)); d = -was; } else if (t.sunk) { t.sunk = Math.max(0, t.sunk - d); if (t.sunk) d = -was; }
    t.power = lim(was + d, 0, 1); if (was <= .8 && t.power > .8) buzz(18); const b = t.sunk > .05; if (b !== t.brake) { t.brake = b; if (b) buzz(18); }
  });
  for (const n of ['pointerup', 'pointercancel']) lever.addEventListener(n, e => { if (e.pointerId !== lid) return; lid = null; t.brake = false; t.sunk = 0; hit(lever, false); });

  // ---------------------------------------------------------------- pedals: a bar for the right thumb, and the gun button
  let pid = null, bar = 0, gid = null, gx = 0, slide = 0;
  const push = e => { const r = pedal.getBoundingClientRect(), v = (e.clientX - r.x - r.width / 2) / (r.width * .36); bar = Math.abs(v) < .16 ? 0 : lim(Math.sign(v) * (Math.abs(v) - .16) / .84); t.p = lim(bar + slide); foot.style.transform = `translateX(${lim(v) * r.width * .33}px)`; };
  pedal.addEventListener('pointerdown', e => { e.preventDefault(); pid = e.pointerId; hold(e, pedal); push(e); hit(pedal, true); buzz(8); t.used = true; }); pedal.addEventListener('pointermove', e => { if (e.pointerId === pid) push(e); });
  for (const n of ['pointerup', 'pointercancel']) pedal.addEventListener(n, e => { if (e.pointerId !== pid) return; pid = null; bar = 0; t.p = slide; foot.style.transform = ''; hit(pedal, false); });

  // ---------------------------------------------------------------- buttons
  const act = { fire: 1, gun: 1, flare: 1 };
  for (const b of box.querySelectorAll('[data-k]')) {
    const k = b.dataset.k;
    b.addEventListener('pointerdown', e => {
      e.preventDefault(); e.stopPropagation(); hold(e, b); hit(b, true); t.used = true; if (act[k]) { t[k] = true; buzz(k === 'fire' ? 16 : 8); if (k === 'gun') { gid = e.pointerId; gx = e.clientX; } } else if (/^\d$/.test(k)) { command(+k); buzz(8); }
    });
    // Whoever fires the gun can push it to the side: that is the rudder, to bring the last bit of aim.
    if (k === 'gun') b.addEventListener('pointermove', e => { if (e.pointerId !== gid) return; const d = e.clientX - gx, w = b.offsetWidth; slide = Math.abs(d) < w * .16 ? 0 : lim(Math.sign(d) * (Math.abs(d) - w * .16) / (w * .6)); t.p = lim(bar + slide); b.style.setProperty('--slide', slide.toFixed(2)); });
    for (const n of ['pointerup', 'pointercancel']) b.addEventListener(n, e => { hit(b, false); if (act[k]) t[k] = false; if (k === 'gun') { gid = null; slide = 0; t.p = bar; b.style.setProperty('--slide', 0); } if (n === 'pointercancel') return; if (k === 'pause') pause(); else if (k === 'map') t.chart?.(); else if (k === 'views') { views.hidden = !views.hidden; mark(); } else if (k === 'eye') { set.pads = set.pads === 'off' ? shown : 'off'; looks(true); } });
  }

  // ---------------------------------------------------------------- how it looks
  let shown = set.pads === 'off' ? 'on' : set.pads, intro = 0;
  function looks(save) { if (set.pads !== 'off') shown = set.pads; box.dataset.show = set.pads; box.style.setProperty('--size', set.size); $('eye').setAttribute('aria-label', set.pads === 'off' ? '버튼 보이기' : '버튼 숨기기'); $('eye').setAttribute('aria-pressed', set.pads === 'off'); if (save) t.save?.(); }
  // Hidden buttons show themselves for a moment when a flight begins.
  function hello() { clearTimeout(intro); box.classList.add('intro'); intro = setTimeout(() => box.classList.remove('intro'), 2600); }
  function mark() { for (const b of views.children) b.setAttribute('aria-current', +b.dataset.view === report[25]); }
  const buttons = Object.fromEntries([...box.querySelectorAll('[data-k]')].map(b => [b.dataset.k, b])), was = {}, put = (k, v, f) => { if (was[k] !== v) { was[k] = v; f(v); } };
  function show(r) {
    const more = r[14] > 0, left = more ? r[11] : r[10], load = more ? Math.min(r[17], r[18], r[19], r[20]) / 7 : Math.min(r[15], r[16]) / 3.4;
    put('name', more, v => { buttons.fire.firstElementChild.textContent = v ? '다중' : '미사일'; }); put('left', left, v => { buttons.fire.dataset.n = v; }); put('ammo', r[12], v => { buttons.gun.dataset.n = v; }); put('flares', r[13], v => { buttons.flare.dataset.n = v; });
    put('load', Math.round((1 - lim(load, 0, 1)) * 40) / 40, v => buttons.fire.style.setProperty('--load', v)); put('lock', r[21] > 0, v => buttons.fire.classList.toggle('lock', v)); put('hunted', r[24] < 5000, v => buttons.flare.classList.toggle('now', v));
    put('power', Math.round(r[7] * 100), v => lever.style.setProperty('--now', v / 100)); put('want', Math.round((t.power ?? r[7]) * 100), v => lever.style.setProperty('--want', v / 100)); put('brake', r[54] > .1, v => lever.classList.toggle('brake', v)); put('burner', (t.power ?? r[7]) > .8, v => lever.classList.toggle('burner', v));
    put('wheels', r[53] > 0 || r[2] < 500 && r[0] < 130, v => box.classList.toggle('wheels', v));
    if (!views.hidden) put('view', r[25], mark);
  }
  function clear() { down.clear(); loose(); t.look = t.fire = t.gun = t.flare = t.brake = false; t.p = bar = slide = t.sunk = 0; t.power = null; lid = pid = gid = null; foot.style.transform = ''; views.hidden = true; for (const b of box.querySelectorAll('.hit')) hit(b, false); }
  looks(); return Object.assign(t, { show, clear, looks, hello });
}

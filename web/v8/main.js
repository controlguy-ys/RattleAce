// The page around the game: loading, menus, settings, and the loop that asks Rattle for one picture after another.
import { load } from './core.js'; import { makeCard } from './card.js'; import { paint, displays } from './paint.js'; import { makeHud } from './hud.js'; import { makeInput, I } from './input.js'; import { makeSound } from './sound.js'; import { makeTouch } from './touch.js'; import { makeMap } from './map.js'; import { LINES, SPEAKERS, MISSIONS, COURSES, FREE, ALL, PLACES, KEYS, SONY, ORDERS, TOUCHES, VIEWS, own } from './text.js';
const $ = i => document.getElementById(i), root = $('root'), canvas = $('view');
const set = Object.assign({ hard: 1, quality: 'auto', shotcam: 1, view: 0, real: false, mouse: false, sense: 1, invert: false, all: .8, music: .5, stats: false, easy: true, way: 'expert', pads: 'on', size: 1, stick: 1 }, (() => { try { return JSON.parse(localStorage.getItem('rattler.set') ?? '{}'); } catch { return {}; } })());
const keep = () => { try { localStorage.setItem('rattler.set', JSON.stringify(set)); } catch { /* it works without */ } };
let best = {}; try { best = JSON.parse(localStorage.getItem('rattler.best') ?? '{}'); } catch { /* none yet */ }
const bar = $('load').querySelector('i'), say = (s, k) => { if (s) $('load-text').textContent = s; bar.style.width = `${k * 100}%`; };
let found = new Set(); try { found = new Set(JSON.parse(localStorage.getItem('rattler.found') ?? '[]')); } catch { /* none yet */ }
let state = 'load', tab = 0, map, g, card, hud, input, thumbs, seen = null, sound = makeSound(), show, mission = 1, touch = false;

// ---------------------------------------------------------------- menus
const time = t => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}`, exact = t => `${Math.floor(t / 60)}:${(t % 60).toFixed(2).padStart(5, '0')}`;
const course = id => COURSES.find(q => q.id === id), medal = (q, t) => ['금', '은', '동'][q.medal.findIndex(m => t <= m)] ?? '';
for (const b of document.querySelectorAll('#tabs button')) b.onclick = () => { tab = +b.dataset.tab; missions(); };
function missions() { for (const b of document.querySelectorAll('#tabs button')) b.setAttribute('aria-selected', +b.dataset.tab === tab); $('missions').replaceChildren(...[MISSIONS, COURSES, FREE][tab].map(m => { const b = document.createElement('button'), n = document.createElement('b'), s = document.createElement('span'), e = document.createElement('em'); n.textContent = m.name; s.textContent = m.goal; e.textContent = m.id === 0 ? `장소 ${found.size} / ${PLACES.length}` : !best[m.id] ? m.sky : m.medal ? `${exact(best[m.id])} ${medal(m, best[m.id])}` : `${best[m.id].toLocaleString()}점`; b.append(n, e, s); b.onclick = () => begin(m.id); return b; })); }
const button = s => input?.sony() ? s.replace(/\b(LB|RB|LT|RT|View|Menu|[ABXY])\b/g, q => SONY[q]) : s;
function keys() { $('keys').classList.toggle('wide', !touch); $('key-list').replaceChildren(...(touch ? TOUCHES : [['', '키보드 · 마우스', '게임패드'], ...KEYS.map(([a, b, c]) => [a, b, button(c)])]).flatMap(([k, ...v]) => { const a = document.createElement('dt'); a.textContent = k; return [a, ...v.map(q => { const b = document.createElement('dd'); b.textContent = q; return b; })]; })); }
$('s-view').replaceChildren(...VIEWS.map(([k, n]) => new Option(n, k)));
$('views').replaceChildren(...VIEWS.map(([k, n]) => { const b = document.createElement('button'); b.textContent = n; b.dataset.view = k; b.onclick = () => { if (state === 'play') g.call('command', 8, k, 0, 0); $('views').hidden = true; }; return b; }));
// Fingers and a mouse want different things on the screen and in the settings.
function fingers(on) { touch = on; root.classList.toggle('touching', on); keys(); }
fingers(matchMedia('(pointer: coarse)').matches);
const bind = (id, key, kind) => { const e = $(id); if (kind === 'check') { e.checked = key === 'real' ? !set.real : set[key]; } else e.value = set[key]; e.addEventListener('input', () => { set[key] = kind === 'check' ? (key === 'real' ? !e.checked : e.checked) : kind === 'text' ? e.value : +e.value; keep(); apply(); }); };
bind('s-hard', 'hard'); bind('s-quality', 'quality', 'text'); bind('s-shotcam', 'shotcam'); bind('s-view', 'view'); bind('s-assist', 'real', 'check'); bind('s-way', 'way', 'text'); bind('s-mouse', 'mouse', 'check'); bind('s-sense', 'sense'); bind('s-invert', 'invert', 'check'); bind('s-all', 'all'); bind('s-music', 'music'); bind('s-stats', 'stats', 'check'); bind('s-easy', 'easy', 'check'); bind('s-pads', 'pads', 'text'); bind('s-size', 'size'); bind('s-stick', 'stick');
function apply() { thumbs?.looks(); sound.volume(set.all, set.music); $('stats').hidden = !set.stats; if (!set.mouse && document.pointerLockElement) document.exitPointerLock(); }
for (const d of ['settings', 'keys']) { $(d).querySelector('[data-close]').onclick = () => $(d).close(); $(`${d}-open`).onclick = () => { keys(); $(d).showModal(); $(d).scrollTop = 0; }; }
const act = { resume, back: () => begin(mission, true), again: () => begin(mission), title: toTitle, settings: () => $('settings').showModal(), keys: () => { keys(); $('keys').showModal(); $('keys').scrollTop = 0; }, next: () => { const l = course(mission) ? COURSES : MISSIONS; begin(l[(l.findIndex(m => m.id === mission) + 1) % l.length].id); } };
for (const b of document.querySelectorAll('[data-go]')) b.onclick = () => act[b.dataset.go]();
document.addEventListener('click', e => { if (e.target.closest?.('button')) { sound.start(); sound.volume(set.all, set.music); if (!e.target.closest('#touch')) sound.click(); } });

// Everything that changes between flying and the menus.
function go(to) { state = to; root.classList.toggle('play', to === 'play'); menu.was = null; if (to !== 'play' && document.pointerLockElement) document.exitPointerLock(); }
function begin(id, half) {
  const old = half && g.call('command', 12, 0, 0, 0); mission = id; sound.start(); sound.volume(set.all, set.music); sound.hush(false); if (!old) g.call('start', id, set.hard); g.call('command', 8, set.view, 0, 0); g.call('command', 5, 0, 0, 0); input.clear(); input.grab(); hud.clear(); const r = g.report; said = old ? r[32] : 0; kills = old ? [r[30], r[59]] : [0, 0]; ended = 0; queue.length = 0; line = null; $('radio').replaceChildren();
  for (const s of ['title', 'pause', 'end']) $(s).hidden = true; $('touch').hidden = !touch; thumbs.hello(); go('play'); forget = true; calmAt = performance.now() + 1500; document.activeElement?.blur?.();
}
function toTitle() { g.call('start', 9, 0); g.call('command', 5, 0, 0, 0); hud.clear(); $('radio').replaceChildren(); queue.length = 0; line = null; missions(); $('title').hidden = false; $('pause').hidden = $('end').hidden = true; $('touch').hidden = true; go('title'); forget = true; }
function pause() { if (state !== 'play') return state === 'pause' ? resume() : undefined; go('pause'); g.call('command', 5, 1, 0, 0); $('pause').hidden = false; $('touch').hidden = true; input.clear(); sound.hush(true); $('pause').querySelector('.main').focus(); }
function resume() { go('play'); input.clear(); input.grab(); g.call('command', 5, 0, 0, 0); $('pause').hidden = true; $('touch').hidden = !touch; thumbs.hello(); sound.hush(false); document.activeElement?.blur?.(); }
document.addEventListener('visibilitychange', () => { if (document.hidden && state === 'play') pause(); });
let locked = false; document.addEventListener('pointerlockchange', () => { const was = locked; locked = !!document.pointerLockElement; if (was && !locked && state === 'play' && set.mouse) pause(); });
addEventListener('keydown', e => { if (e.code === 'KeyM' && $('map').open && !e.repeat) { e.stopImmediatePropagation(); $('map').close(); } });
addEventListener('keydown', e => { if (state === 'pause' && !$('map').open && (e.code === 'Escape' || e.code === 'KeyP') && !$('settings').open && !$('keys').open) { e.preventDefault(); e.stopImmediatePropagation(); resume(); } });
addEventListener('pointerdown', e => { if (e.pointerType === 'touch') { if (!touch) fingers(true); if (state === 'play') $('touch').hidden = false; } }, true);
// The end of a course: the time, what missed gates cost, and the medal.
const sheet = (name, rows, show) => { $('end-name').textContent = name; $('end-list').replaceChildren(...rows.flatMap(([a, b]) => { const x = document.createElement('dt'), y = document.createElement('dd'); x.textContent = a; y.textContent = b; return [x, y]; })); for (const b of ['next', 'back']) $('end').querySelector(`[data-go=${b}]`).hidden = !show.includes(b); $('end').hidden = false; $('touch').hidden = true; $('end').querySelector('button:not([hidden])').focus(); };
function arrive() {
  const r = g.report, q = course(mission), t = r[963] + r[964], old = best[mission]; go('end'); queue.length = 0; line = null; $('radio').replaceChildren(); if (!old || t < old) { best[mission] = +t.toFixed(2); try { localStorage.setItem('rattler.best', JSON.stringify(best)); } catch { /* only for this visit then */ } }
  sheet(!old || t < old ? '새 기록' : '완주', [['코스', q.name], ['시간', exact(r[963])], ['놓친 링', r[964] ? `${r[964] / 3}개 · +${r[964]}초` : '없음'], ['기록', exact(t)], ['메달', medal(q, t) || '없음'], ['다음 메달', (m => m ? exact(m) : '전부 땄다')([...q.medal].reverse().find(m => t > m))], ['최고', exact(best[mission])]], ['next']);
}
// The map holds the flight still while it is open.
function chart() { if (state !== 'play') return; go('pause'); g.call('command', 5, 1, 0, 0); $('touch').hidden = true; input.clear(); sound.hush(true); map.open(); }
function finish(won) {
  if (won && course(mission)) return arrive();
  const r = g.report, m = ALL.find(q => q.id === mission), hp = Math.round(r[9]), score = Math.round(r[29] + (won ? 3000 + hp * 20 + Math.max(0, 600 - r[28]) * 5 : 0)); go('end'); queue.length = 0; line = null; $('radio').replaceChildren(); $('end-name').textContent = won ? '임무 완료' : r[31] === 3 ? '방어 실패' : '격추당함';
  if (won && score > (best[mission] ?? 0)) { best[mission] = score; try { localStorage.setItem('rattler.best', JSON.stringify(best)); } catch { /* only for this visit then */ } }
  $('end-list').replaceChildren(...[['임무', m.name], ['시간', time(r[28])], ['격추', r[30]], ['지상 · 함선', r[59]], ['점수', score.toLocaleString()]].flatMap(([a, b]) => { const x = document.createElement('dt'), y = document.createElement('dd'); x.textContent = a; y.textContent = b; return [x, y]; })); $('end').querySelector('[data-go=next]').hidden = !won; $('end').querySelector('[data-go=back]').hidden = won || !r[57]; $('end').hidden = false; $('touch').hidden = true; $('end').querySelector('button:not([hidden])').focus();
}

// A gamepad walks through the menus: up and down, A to choose, B to go back.
const menu = { was: null };
function padMenu() {
  const q = input.gamepad(); if (!q) return; const b = n => q.buttons[n]?.pressed ?? false, now = [b(12) || q.axes[1] < -.55, b(13) || q.axes[1] > .55, b(14) || q.axes[0] < -.55, b(15) || q.axes[0] > .55, b(0), b(1), b(9), b(8) || b(17)], was = menu.was; menu.was = now; if (!was) return; const hit = now.map((v, i) => v && !was[i]); if (!hit.includes(true)) return; root.classList.add('pad');
  // On the map every way goes to the next place that has been found.
  if ($('map').open) { const n = +(hit[1] || hit[3]) - +(hit[0] || hit[2]); if (n) map.step(n); else if (hit[4] && !$('map-go').hidden) $('map-go').click(); else if (hit[5] || hit[6] || hit[7]) $('map').close(); return; }
  const open = [$('settings'), $('keys')].find(d => d.open), box = open ?? ['pause', 'end', 'title'].map($).find(s => !s.hidden); if (!box) return; const list = [...box.querySelectorAll('button, select, input')].filter(e => e.offsetParent && !e.dataset.tab), i = list.indexOf(document.activeElement), e = list[i], turn = +hit[3] - +hit[2];
  // On the title, left and right go from one tab to the next.
  if (turn && box === $('title') && !e?.closest('.row')) { tab = (tab + turn + 3) % 3; missions(); $('missions').firstElementChild.focus(); }
  else if (turn && e?.tagName === 'SELECT') { e.selectedIndex = Math.max(0, Math.min(e.length - 1, e.selectedIndex + turn)); e.dispatchEvent(new Event('input', { bubbles: true })); } else if (turn && e?.type === 'range') { if (turn > 0) e.stepUp(2); else e.stepDown(2); e.dispatchEvent(new Event('input', { bubbles: true })); }
  else if (hit[0] || hit[1] || turn) { const to = list[i < 0 ? 0 : (i + (hit[1] || turn > 0 ? 1 : -1) + list.length) % list.length]; to?.focus(); to?.scrollIntoView({ block: 'nearest' }); }
  else if (hit[4]) e?.click(); else if (hit[5]) { if (open) open.close(); else if (state === 'pause') resume(); } else if (hit[6] && !open && state === 'pause') resume();
  // The page may be without focus of its own in its frame, so the choice is marked by hand.
  for (const q of document.querySelectorAll('.on')) q.classList.remove('on'); document.activeElement?.classList.add('on');
}
addEventListener('pointermove', () => root.classList.remove('pad'));
// The whole screen, where the browser allows it. Leaving it also pauses, since Escape does both.
const full = $('full'); full.hidden = !document.fullscreenEnabled; full.onclick = () => { if (document.fullscreenElement) document.exitFullscreen(); else document.documentElement.requestFullscreen({ navigationUI: 'hide' }).then(() => touch && screen.orientation?.lock?.('landscape').catch(() => {}), () => { full.hidden = true; }); };
document.addEventListener('fullscreenchange', () => { full.textContent = document.fullscreenElement ? '창 화면' : '전체 화면'; if (!document.fullscreenElement && state === 'play') pause(); });

// ---------------------------------------------------------------- what is said
let said = 0, kills = [0, 0], ended = 0, line = null; const queue = [];
function talk(r, dt) {
  const n = r[32]; for (let k = Math.max(said, n - 16); k < n; k++) for (const l of LINES[r[33 + (k & 15)]] ?? []) queue.push(l); said = n;
  if (line && (line.t -= dt) <= 0) { line = null; $('radio').replaceChildren(); }
  if (!line && queue.length) { const [who, what] = queue.shift(); line = { t: 1.5 + what.length * .085 }; const p = document.createElement('p'), b = document.createElement('b'); p.style.margin = 0; b.textContent = SPEAKERS[who]; p.append(b, what); if (who === 'x') p.className = 'foe'; $('radio').replaceChildren(p); sound.radio(); }
  if (r[30] > kills[0]) hud.flash('격추', '#f4fff8', `${r[30]}`); if (r[59] > kills[1]) hud.flash('파괴', '#f4fff8'); kills = [r[30], r[59]];
}

function discover(k) { if (found.has(k)) return; found.add(k); try { localStorage.setItem('rattler.found', JSON.stringify([...found])); } catch { /* only for this visit then */ } hud.flash(PLACES[k], '#ffd27a', `장소 발견 ${found.size} / ${PLACES.length}`); sound.click(1250, .1); setTimeout(() => sound.click(1660, .1), 130); }
// A finger on an enemy, or close to it, makes it the target.
function pick(x, y) {
  const b = root.getBoundingClientRect(), k = $('hud').width / b.width; let to = null, best = 46; for (const t of seen?.targets ?? []) { if (t.side <= 0) continue; const p = seen.at(t.p), d = Math.hypot(p.x / k + b.x - x, p.y / k + b.y - y); if (p.front && d < best) { best = d; to = t; } }
  if (to) { g.call('command', 14, to.id, 0, 0); sound.click(1250, .05); } return !!to;
}

// ---------------------------------------------------------------- pictures
let forget = true, scale = .85, tier = 2, highest = 2, last = 0, count = 0, fps = 60, shownAt = 0;
function sizes() {
  const w = root.clientWidth, h = root.clientHeight, d = devicePixelRatio || 1, tiers = [540, 900, 1080, 1300], q = set.quality === 'auto' ? tier : +set.quality; let ow = w * d, oh = h * d; const most = Math.min(1, tiers[q] / Math.min(ow, oh), Math.sqrt(2_390_000 / (ow * oh))); ow = Math.max(64, Math.floor(ow * most)); oh = Math.max(64, Math.floor(oh * most));
  const k = Math.min(set.quality === 'auto' ? scale : [.5, .67, .85, 1][q], Math.sqrt(1_470_000 / (ow * oh))); if (canvas.width !== ow || canvas.height !== oh) { canvas.width = ow; canvas.height = oh; } return [Math.max(48, Math.round(ow * k / 8) * 8), Math.max(48, Math.round(oh * k / 8) * 8), ow, oh, q];
}
// Looks for the size that the card manages. What counts is whether pictures are missing, since a card that has
// little to do slows itself down and then seems to be busy.
let pace = {}, calmAt = 0, ticks = 0, drew = 0, since = 0, roof = 9, roofAt = 0;
function adapt(now) {
  if (now - since < 800) return; const s = (now - since) / 1000, rate = drew / s, hz = ticks / s, load = card.total; ticks = drew = 0; since = now; pace = { fps: Math.round(rate), hz: Math.round(hz), load: +load.toFixed(1), scale: +scale.toFixed(2), tier }; if (now < calmAt) return; if (set.quality !== 'auto' || s > 2 || state === 'pause' || card.seen < 5) return;
  const goal = Math.min(tier ? 56 : 36, hz * .92), least = tier ? .45 : .62, was = scale; if (now - roofAt > 12000) roof = 9;
  if (rate < goal && load > (tier ? 7 : 14)) { roof = scale; roofAt = now; scale *= Math.max(.82, rate / goal * .97); if (scale < least && tier > 0) { tier--; scale = .75; roof = 9; } } else if (load < (tier ? 10 : 20)) { const to = scale * 1.09; if (to < roof * .98) scale = to; if (scale > 1.02 && tier && tier < highest) { tier++; scale = .72; } }
  scale = Math.max(least, Math.min(1, scale)); if (Math.abs(scale - was) < .015) scale = was; else card.forget();
}
function frame(now) {
  requestAnimationFrame(frame); ticks++; if (!g || card.lost || document.hidden) return; const real = Math.min((now - last) / 1000, .1); if (state !== 'play') padMenu(); if (card.busy > 1) return; last = now; drew++; fps += (1 / Math.max(real, .001) - fps) * .05;
  if (state === 'title') { g.input.fill(0); g.input[I.FAR] = root.clientWidth > 900 ? -3.4 : 0; } else if (state === 'end') g.input.fill(0); else input.poll(real); if (state !== 'pause') g.call('step', Math.max(1, real * 1e6)); else g.call('step', 1);
  const [w, h, ow, oh, q] = sizes(); card.draw(w, h, ow, oh, (forget ? 1 : 0) | (q === 0 ? 2 : 0)); forget = false; adapt(now); const r = g.report; root.classList.toggle('pit', state === 'play' && r[25] === 1);
  const bare = touch && set.pads === 'off' && !$('touch').classList.contains('intro'); if (touch && state === 'play') thumbs.show(r);
  seen = hud.draw(r, real, { hidden: state !== 'play', touch, bare, stats: set.stats, stick: input.stick(), rudder: touch ? (bare ? ['‹', '›'] : null) : input.gamepad() ? [button('LB'), button('RB')] : ['Q', 'E'] }); if (now - shownAt > (r[25] === 1 ? 66 : 400)) { shownAt = now; const b = Math.asin(Math.max(-1, Math.min(1, -r[83]))); show(r, { targets: seen.targets, shots: seen.shots, pitch: b, bank: Math.atan2(-r[77], r[80]), line: r[24] < 9000 ? 'MISSILE' : r[14] ? 'MRM  ' + (r[21] > 0 ? 'LOCK' : 'SRCH') : 'SRM  ' + (r[21] > 0 ? 'LOCK' : 'SRCH') }); card.screens = true; }
  const foes = seen.targets.filter(t => t.side > 0 && t.dist < 9000).length; sound.mood(state === 'title' ? 1 : state === 'play' ? 1 : 0, state === 'title' ? .22 : r[24] < 6000 ? 1 : Math.min(1, .30 + foes * .22)); sound.frame(r, { live: state === 'play', gun: g.input[I.GUN] > 0 && own(r[25]), on: (k, far, size) => { if (k === 6) hud.flash('빗나감', '#c9d6cd'); else if (state === 'play' && k === 8) { hud.flash('다리 통과', '#8dffb0', '+500'); sound.click(1500, .08); } else if (state === 'play' && k === 10) discover(size); else if (state === 'play' && k === 11) { hud.flash(`${size + 1} / ${r[962]}`, '#7fe8ff'); sound.click(1700, .09); } else if (state === 'play' && k === 12) { hud.flash('놓침', '#ffb040', '+3초'); sound.click(420, .12); } else if (state === 'play' && k === 9) { hud.flash('타워 피격', '#ff4b3a'); input.rumble(1, .5, 400); } else if (state === 'play' && k === 3) input.rumble(1, .7, 260); else if (state === 'play' && k === 2) input.rumble(.15, .5, 140); } });
  if (state === 'play') { talk(r, real); if (r[31] > 0 && !ended) { ended = 1; setTimeout(() => { if (state === 'play') finish(r[31] === 1); }, r[31] === 1 ? 300 : 500); } }
  if (set.stats && ++count % 12 === 0) $('stats').textContent = `${fps.toFixed(0)} fps  GPU ${card.total.toFixed(1)} ms  CPU ${card.cpu.toFixed(1)} ms\n${w}×${h} → ${ow}×${oh}  ${card.name}`;
}

// Lets the page draw between steps. Timers would crawl in a page that is not in view.
const breathe = () => new Promise(r => { const c = new MessageChannel(); c.port1.onmessage = r; c.port2.postMessage(0); });
async function main() {
  try {
    if (!navigator.gpu) throw new Error('no-webgpu'); say('불러오는 중', .05); g = await load({ progress: () => say('', .25) }); await paint(g); say('기체 조립 중', .35); for (let s = 0; ;) { s = g.call('build', s); say('', .35 + .05 * (s || 6)); await breathe(); if (!s) break; }
    say('셰이더 준비 중', .66); card = await makeCard({ ...g, canvas, kernels: g.kernels, progress: (a, b) => say('', .66 + .28 * a / b) }); say('구름 만드는 중', .95); await card.settle(); g.kernels = null; tier = /intel/i.test(card.name) || touch ? 0 : 2; if (!tier) scale = .7; card.onlost = () => { $('load').hidden = false; $('load').classList.remove('gone'); say('그래픽 장치 연결이 끊겼습니다. 페이지를 새로 고치세요.', 0); };
    hud = makeHud($('hud')); const order = a => { const q = state === 'play' ? g.call('command', 16, a, 0, 0) : 0; if (q > 1) { hud.flash(ORDERS[q - 2], '#8dffb0'); sound.click(900, .06); } return q; }, command = (k, a = 0) => { if (state === 'play') { g.call('command', k, a, 0, 0); if (k === 1 || k === 4 || k === 14) sound.click(k === 4 ? 700 : 1250, .05); } }, playing = () => state === 'play';
    thumbs = makeTouch({ root, set, command, pause, playing, report: g.report, pick }); thumbs.save = () => { $('s-pads').value = set.pads; keep(); }; input = makeInput({ input: g.input, report: g.report, set, command, order, pause, playing, root, touch: thumbs, chart }); thumbs.chart = chart; const travel = k => g.call('command', 15, k, 0, 0); travel.can = () => mission === 0 || mission === 5; map = makeMap({ memory: g.memory, at: g.at(5), report: g.report, found: () => found, go: Object.assign(k => { travel(k); hud.clear(); forget = true; }, { can: travel.can }), closed: () => { if (state === 'pause') resume(); } }); show = displays(g); missions(); apply(); toTitle(); say('', 1); last = performance.now(); requestAnimationFrame(frame); $('load').classList.add('gone'); window.rattler = { g, card, begin, get state() { return state; }, get pace() { return pace; } };
  } catch (e) {
    console.error(e); const m = String(e.message ?? e); say(m === 'no-webgpu' ? '이 게임은 WebGPU가 필요합니다. 최신 크롬이나 엣지, 사파리 26 이상에서 하드웨어 가속을 켜고 열어 주세요.' : m === 'small-buffers' ? '그래픽 메모리가 부족해 실행할 수 없습니다. 데스크톱에서 열어 주세요.' : `시작하지 못했습니다: ${m}`, 0); window.rattler = { failed: m };
  }
}
main();

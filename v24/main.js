// The page around the game: loading, menus, settings, and the loop that asks Rattle for one picture after another.
import { load } from './core.js'; import { makeCard } from './card.js'; import { paint, dress, displays } from './paint.js'; import { makeHud } from './hud.js'; import { makeInput, I } from './input.js'; import { makeSound } from './sound.js'; import { makeTouch } from './touch.js'; import { makeMap } from './map.js'; import { makeGlobe } from './globe.js'; import { makeSorties, SORTIES } from './sortie.js'; import { earth, CREDIT } from './real.js'; import { makeDemo, CHAPTERS, PARTS } from './demo.js'; import { land } from './mask.js'; import { REGIONS, CITIES, arrival, light } from './cities.js'; import { ABROAD, FREE_ABROAD, JETS, SIDES, LINES, SPEAKERS, LESSONS, STEPS, HINTS, ACES, GUARDED, RANKS, MEDALS, MISSIONS, COURSES, FREE, ALL, PLACES, KEYS, SONY, ORDERS, TOUCHES, VIEWS, own } from './text.js';
const $ = i => document.getElementById(i), root = $('root'), canvas = $('view');
const set = Object.assign({ hard: 1, quality: 'auto', shotcam: 1, view: 0, real: false, mouse: false, sense: 1, invert: false, all: .8, music: .5, stats: false, easy: true, way: 'expert', pads: 'on', size: 1, stick: 1, jet: 3, isle: 0, spot: null, sky: 0, blur: true }, (() => { try { return JSON.parse(localStorage.getItem('rattler.set') ?? '{}'); } catch { return {}; } })());
const keep = () => { try { localStorage.setItem('rattler.set', JSON.stringify(set)); } catch { /* it works without */ } };
// Records and places found belong to an island: the one that comes with the game has the plain names.
const read = (k, none) => { try { return JSON.parse(localStorage.getItem(k) ?? 'null') ?? none; } catch { return none; } }, write = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* only for this visit then */ } }, of = k => k + (set.spot ? `.at${set.spot.lat},${set.spot.lon}` : set.isle ? '.' + set.isle : '');
// Latitude and longitude as people write them, or nothing. The tiles end near the poles, and so does the game.
const place = s => { const q = String(s).match(/^\s*(-?\d{1,2}(?:\.\d+)?)\s*°?\s*[, ]\s*(-?\d{1,3}(?:\.\d+)?)\s*°?\s*$/); if (!q) return null; const [lat, lon] = [Math.abs(+q[1]) > 90 ? 99 : +Math.max(-84, Math.min(84, +q[1])).toFixed(4), +(+q[2]).toFixed(4)]; return Math.abs(lat) <= 90 && Math.abs(lon) <= 180 ? { lat, lon, name: CITIES.find(q => q.lat === lat && q.lon === lon)?.name ?? '' } : null; };
{ const q = new URLSearchParams(location.search).get('map'); if (q !== null && /^\d{1,6}$/.test(q)) set.isle = +q; } { const q = new URLSearchParams(location.search).get('at'); if (q !== null) set.spot = place(q) ?? set.spot; } if (!(set.isle >= 0 && set.isle < 1e6)) set.isle = 0; set.spot &&= place(`${set.spot.lat}, ${set.spot.lon}`);
// The places that can be found where one is.
let names = PLACES, sorties = null;
// What can be flown where one is, in the order of the list.
const offers = () => set.spot ? [...sorties?.list ?? [], ...MISSIONS.filter(m => ABROAD.includes(m.id))] : MISSIONS; if (!SIDES.some(([, l]) => l.includes(set.jet))) set.jet = 3;
let best = read(of('rattler.best'), {});
const bar = $('load').querySelector('i'), say = (s, k) => { if (s) $('load-text').textContent = s; bar.style.width = `${k * 100}%`; };
let found = new Set(read(of('rattler.found'), []));
// What has been done on all flights, wherever they were.
const log = Object.assign({ sorties: 0, wins: 0, won: {}, kills: 0, ground: 0, sides: 0, aces: {}, jets: {}, time: 0, points: 0, most: 0, clean: 0, hard: 0, landed: 0, places: [], flared: 0, fired: 0 }, read('rattler.log', {})), note = () => write('rattler.log', log), rank = () => RANKS.filter(([, n]) => log.points >= n).length - 1, stars = n => [1, 2, 4].map(k => n & k ? '★' : '☆').join('');
let state = 'load', tab = log.won[11] || log.sorties || Object.keys(best).length ? set.tab ?? 7 : 7, region = set.region ?? 0, sight = null, map, g, card, hud, input, thumbs, seen = null, sound = makeSound(), show, mission = 1, touch = false;

// ---------------------------------------------------------------- menus
const time = t => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}`, exact = t => `${Math.floor(t / 60)}:${(t % 60).toFixed(2).padStart(5, '0')}`;
const course = id => COURSES.find(q => q.id === id), medal = (q, t) => ['금', '은', '동'][q.medal.findIndex(m => t <= m)] ?? '';
const tabs = [...document.querySelectorAll('#tabs button')], shown_ = b => getComputedStyle(b).display !== 'none'; for (const b of tabs) b.onclick = () => { tab = +b.dataset.tab; if ([0, 1, 2, 6, 7].includes(tab)) { set.tab = tab; keep(); } missions(); };
function missions() { $('tabs').querySelector('[data-tab="1"]').hidden = !!set.spot; if (set.spot && tab === 1 || !shown_(tabs.find(b => +b.dataset.tab === tab))) tab = 0; for (const b of tabs) b.setAttribute('aria-selected', +b.dataset.tab === tab); $('hangar').hidden = tab !== 3; $('records').hidden = tab !== 5; $('world').hidden = tab !== 6; $('title').classList.toggle('wide', tab === 6); $('missions').hidden = [3, 5, 6].includes(tab); if (tab === 3) return hangar(); if (tab === 5) return records(); if (tab === 6) return world(); if (tab === 7) return shows(); const list = [offers(), COURSES, FREE, , LESSONS][tab]; $('missions').classList.toggle('many', list.length > 6); $('missions').replaceChildren(...(set.spot && tab && tab < 3 ? list.filter(m => ABROAD.includes(m.id)).map(m => { const q = FREE_ABROAD[m.id]; return q ? { ...m, name: q[0], goal: q[1], sky: q[2] } : m; }) : list).map(m => { const b = document.createElement('button'), n = document.createElement('b'), s = document.createElement('span'), e = document.createElement('em'); n.textContent = m.name; s.textContent = m.goal; e.textContent = m.id === 0 && !names.length ? m.sky : m.id === 0 ? `장소 ${found.size} / ${names.length}` : !best[m.id] ? m.sky : m.medal ? `${exact(best[m.id])} ${medal(m, best[m.id])}` : `${best[m.id].toLocaleString()}점`; if (tab === 4) e.textContent = log.won[m.id] ? '완료' : m.sky; else if (ACES[m.id]) { const u = make('u', stars(best['star' + m.id] ?? 0)); e.prepend(u); } b.append(n, e, s); b.onclick = () => { sight = null; begin(m.id); }; return b; })); }
// The cities: a card with a picture for each, one part of the world at a time. A click goes there, and one flies at once.
const parts = REGIONS.map(([name], k) => { const b = document.createElement('button'); b.textContent = name; b.dataset.region = k; b.onclick = () => { region = set.region = k; keep(); $('cities').scrollTop = 0; world(); }; return b; }); $('regions').prepend(...parts);
// The show: all of it, or from one of its chapters on.
let demo = null, bare = false, lit = 0;
function shows() {
  $('missions').classList.add('many'); $('missions').replaceChildren(...[{ name: '전체 상영', goal: '', all: true }, ...CHAPTERS].map((c, k) => { const b = make('button'), e = make('em', c.all ? time(CHAPTERS.reduce((a, q) => a + q.long, 0)) : time(c.long)); b.dataset.show = c.id ?? 'all'; b.append(make('b', c.name), e); b.onclick = () => watch(Math.max(0, k - 1), !!c.all); return b; }));
}
async function watch(n, all) {
  if (busy || state !== 'title') return; const load = $('load'); busy = true;
  try {
    if (set.spot || set.isle) { busy = false; await travel(0); busy = true; } if (!card.flock.ready) { load.hidden = false; load.classList.remove('gone'); say('쇼 준비 중', .1); await card.prepare(k => say('', .1 + .8 * k)); }
    demo ??= makeDemo({ g, card, land, forget: () => { forget = true; }, changed: label }); await document.fonts?.load?.('800 250px "Saira Condensed"').catch(() => {}); if (!demo.made) { load.hidden = false; load.classList.remove('gone'); await demo.ready(k => say('쇼 준비 중', .9 + .1 * k)); demo.made = true; card.deepen(); await new Promise(r => setTimeout(r, 1100)); }
  } catch (e) { console.error(e); load.classList.add('gone'); busy = false; return; }
  busy = false; load.classList.add('gone'); $('title').hidden = true; $('demo').hidden = false; go('demo'); demo.go(n, all); bare = false; stir();
}
function label() { if (!demo || demo.at < 0) return; $('demo-name').textContent = demo.chapter.name; $('demo-part').value = demo.part; $('demo').querySelector('[data-d=still] span').textContent = demo.frozen ? '시간 흐름' : '시간 정지'; }
function stir() { lit = performance.now(); $('demo').classList.remove('calm'); }
function unwatch() { demo.stop(); $('demo').hidden = true; toTitle(); }
$('demo-part').replaceChildren(...PARTS.map((n, k) => new Option(n, k))); $('demo-part').onchange = e => demo.show(+e.target.value);
$('demo').onclick = e => { const k = e.target.closest('[data-d]')?.dataset.d; if (k === 'back' || k === 'next') demo.go(demo.at + (k === 'next' ? 1 : -1)); else if (k === 'still') demo.freeze(!demo.frozen); else if (k === 'bare') { bare = true; $('demo').classList.add('calm'); lit = 0; } else if (k === 'out') unwatch(); };
{ let from = null; const near = e => { if (state !== 'demo') return; if (!bare || e.type === 'pointerdown') { bare = false; stir(); } if (from && e.type === 'pointermove') { demo.turn(e.clientX - from[0], e.clientY - from[1]); from = [e.clientX, e.clientY]; } }; canvas.addEventListener('pointerdown', e => { from = [e.clientX, e.clientY]; near(e); if (state === 'demo') canvas.setPointerCapture(e.pointerId); }); addEventListener('pointermove', near); addEventListener('pointerup', () => { from = null; }); }
addEventListener('keydown', e => { if (state !== 'demo' || e.target.tagName === 'SELECT') return; const k = e.key; if (k === 'ArrowRight') demo.go(demo.at + 1); else if (k === 'ArrowLeft') demo.go(demo.at - 1); else if (k === ' ') demo.freeze(!demo.frozen); else if (k === 'Escape') unwatch(); else if (/^[0-8]$/.test(k)) demo.show(+k); else return; e.preventDefault(); });
function facts() { const f = (n, d = 0) => n.toLocaleString('ko-KR', { maximumFractionDigits: d }); $('demo-facts').textContent = [`전투기 ${f(demo.count)}대`, `삼각형 ${f(demo.tris / 1e8, 1)}억 개`, demo.frozen && card.deep ? `점마다 빛의 길 ${f(demo.paths)}개` : `${fps.toFixed(0)} fps`, `GPU ${card.total.toFixed(1)} ms`].join('   '); if (demo.chapter.parts && !demo.frozen) { $('demo-part').value = demo.part; $('demo-name').textContent = PARTS[demo.part]; } }
function world() {
  parts.forEach((b, k) => b.setAttribute('aria-pressed', k === region)); if ($('cities').dataset.region !== String(region)) { $('cities').dataset.region = region; $('cities').replaceChildren(...CITIES.filter(q => q.region === REGIONS[region][0]).map(q => { const b = make('button'), i = make('img'); i.src = q.picture; i.alt = ''; i.width = 384; i.height = 216; b.dataset.city = q.id; b.append(i, make('b', q.name), make('span', q.sight)); b.onclick = () => visit(q); return b; })); }
  for (const b of $('cities').children) b.setAttribute('aria-current', !!set.spot && b.dataset.city === CITIES.find(q => q.lat === set.spot.lat && q.lon === set.spot.lon)?.id);
}
async function visit(q) {
  if (busy) return; const l = $('load'), h = l.querySelector('h1'), go = () => { sight = q; return begin(q.night ? 5 : 0); }; if (set.spot?.lat === q.lat && set.spot.lon === q.lon) return go();
  l.style.setProperty('--sight', `url("${q.picture}")`); h.textContent = q.name; await travel(0, { lat: q.lat, lon: q.lon, name: q.name }, go); setTimeout(() => { l.style.removeProperty('--sight'); h.textContent = 'RATTLER'; }, 800);
}
// The aircraft: a button for each, and what the one at hand can do. It flies behind the menu at once.
const make = (tag, text, name) => { const e = document.createElement(tag); if (text) e.textContent = text; if (name) e.className = name; return e; };
function hangar() {
  const T = g.type(set.jet), bars = [['최고 속도', T.top / 2.83, `마하 ${T.top.toFixed(2)} · ${(Math.round(T.top * 106.2) * 10).toLocaleString()} km/h`], ['가속', (T.push - .75) / .85, ''], ['선회', (T.load - 5.2) / 4.4, `${T.load.toFixed(1)} G`], ['롤', (T.roll - 1.4) / 3.5, ''], ['무장', (T.short * 58 + T.long * 2.2) / 112, `${Math.round(T.short * 58)} + ${T.long}`], ['내구', (T.hull - .6) / .65, T.seen < .8 ? '스텔스' : '']];
  $('jets').replaceChildren(...SIDES.flatMap(([side, list]) => [make('span', side), ...list.map(k => { const [name, nick] = JETS[k], b = make('button'); b.append(make('b', name), make('i', nick)); b.setAttribute('aria-pressed', k === set.jet); b.onclick = () => wear(k); return b; })]));
  $('spec').replaceChildren(...bars.flatMap(([n, v, s]) => { const d = make('dd'), i = make('i'); i.style.width = `${Math.max(6, Math.min(100, v * 100))}%`; d.append(make('span', '', 'much'), make('em', s)); d.firstChild.append(i); return [make('dt', n), d]; }));
}
// Rank, sums, medals, and the enemies with names.
function records() {
  const k = rank(), next = RANKS[k + 1], bar = make('i'), u = make('u'); u.style.width = `${next ? 100 * (log.points - RANKS[k][1]) / (next[1] - RANKS[k][1]) : 100}%`; bar.append(u); $('rank').replaceChildren(make('b', RANKS[k][0]), bar, make('span', next ? `${next[0]}까지 ${(next[1] - log.points).toLocaleString()}점` : ''));
  $('log').replaceChildren(...[['출격', log.sorties], ['승리', log.wins], ['격추', log.kills], ['지상 · 함선', log.ground], ['보조 목표', log.sides], ['비행', `${Math.floor(log.time / 3600)}시간 ${Math.floor(log.time / 60) % 60}분`]].map(([a, b]) => { const d = make('div'); d.append(make('dt', a), make('dd', b.toLocaleString())); return d; }));
  $('medals').replaceChildren(...MEDALS.map(([n, what, has]) => { const d = make('div', '', has(log) ? 'got' : ''); d.append(make('b', n), make('span', what)); return d; })); $('aces').replaceChildren(make('span', '에이스 명부'), ...Object.entries(ACES).filter(([k]) => +k < 20 || log.aces[k]).map(([k, n]) => make(log.aces[k] ? 'b' : 'span', log.aces[k] ? n : '???')));
}
let busy = false;
// Builds the types that a mission needs, where they are not there yet, and hands them to the card.
async function outfit(jet, id) { sound.craft(g.type(jet)); const m = g.call('dress', jet, id); if (!m) return; busy = true; await g.build(g.steps.craft, g.steps.done); await card.idle(); card.send([...g.shapes(false), ...dress(g, m)]); busy = false; }
async function wear(k) { if (busy || k === set.jet) return; set.jet = k; keep(); hangar(); $('jets').querySelector('[aria-pressed=true]').focus(); await outfit(k, mission); g.call('start', 9, 0); forget = true; }
// Another island: its land is made and washed out anew, then the city and everything else is put on it.
async function travel(n, spot = null, then = null) {
  if (busy || (spot ? spot.lat === set.spot?.lat && spot.lon === set.spot?.lon : n === set.isle && !set.spot)) return isle(); const was = [set.isle, set.spot]; busy = true; set.isle = n; set.spot = spot; $('load').classList.remove('gone'); $('load').hidden = false; say(spot ? '지형과 건물 받는 중' : '섬 만드는 중', .02); await breathe(); await breathe();
  // Without the tiles everything stays as it was.
  try { await raise((s, k) => say(s, k)); } catch (e) { console.warn(e); [set.isle, set.spot] = was; busy = false; isle(); $('load').classList.add('gone'); $('climate').textContent = '지도를 받지 못했습니다'; $('climate').classList.add('bad'); return; } keep(); await card.idle(); card.send([g.ground(), ...g.shapes(true)]); map.fresh(); best = read(of('rattler.best'), {}); found = new Set(read(of('rattler.found'), [])); busy = false; missions(); isle(); if (then) await then(); else toTitle(); say('', 1); $('load').classList.add('gone');
}
const raise = async tell => { if (set.spot) { names = (await earth(g, set.spot, { tell: (s, k) => tell(s, .02 + .96 * k) })).names; sorties = makeSorties(g, names); } else { await g.island(set.isle, k => tell('', .02 + .78 * k)); names = PLACES; } tell('도시 세우는 중', .80); await g.build(g.steps.island, g.steps.done, s => tell('', .80 + .2 * ((s || g.steps.done) - g.steps.island) / (g.steps.done - g.steps.island))); };
const climate = () => { const { cold, dry } = g.chart(); return dry > .5 ? '사막' : cold > 1500 ? '겨울' : cold > 500 ? '한랭' : '온대'; };
function isle() {
  const at = set.spot; $('spot').value = at && !at.name ? `${at.lat}, ${at.lon}` : ''; $('credit').hidden = !at; $('credit').textContent = CREDIT; $('where').querySelector('label').textContent = at ? '장소' : '섬';
  for (const e of ['isle', 'dice']) $(e).hidden = !!at; $('home').hidden = !at && !set.isle; $('home').textContent = at ? '섬으로' : '기본'; $('isle').value = set.isle || ''; $('climate').textContent = at ? at.name || `${at.lat}, ${at.lon}` : climate(); $('climate').classList.toggle('at', !!at); $('climate').classList.remove('bad');
}
const globe = makeGlobe({ go: q => travel(0, place(`${q.lat}, ${q.lon}`)) }); $('globe-open').onclick = () => globe.open(set.spot);
$('spot').addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter') e.target.blur(); }); $('spot').addEventListener('change', e => { const q = place(e.target.value); e.target.setAttribute('aria-invalid', !q && !!e.target.value.trim()); if (q) travel(0, q); });
$('isle').addEventListener('input', e => { e.target.value = e.target.value.replace(/\D/g, ''); }); $('isle').addEventListener('change', e => travel(+e.target.value || 0)); $('isle').addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter') e.target.blur(); }); $('dice').onclick = () => travel(1 + Math.floor(Math.random() * 999999)); $('home').onclick = () => travel(0);
const button = s => input?.sony() ? s.replace(/\b(LB|RB|LT|RT|View|Menu|[ABXY])\b/g, q => SONY[q]) : s;
function keys() { $('keys').classList.toggle('wide', !touch); $('key-list').replaceChildren(...(touch ? TOUCHES : [['', '키보드 · 마우스', '게임패드'], ...KEYS.map(([a, b, c]) => [a, b, button(c)])]).flatMap(([k, ...v]) => { const a = document.createElement('dt'); a.textContent = k; return [a, ...v.map(q => { const b = document.createElement('dd'); b.textContent = q; return b; })]; })); }
$('s-view').replaceChildren(...VIEWS.map(([k, n]) => new Option(n, k)));
$('views').replaceChildren(...VIEWS.map(([k, n]) => { const b = document.createElement('button'); b.textContent = n; b.dataset.view = k; b.onclick = () => { if (state === 'play') g.call('command', 8, k, 0, 0); $('views').hidden = true; }; return b; }));
// Fingers and a mouse want different things on the screen and in the settings.
function fingers(on) { touch = on; root.classList.toggle('touching', on); keys(); }
fingers(matchMedia('(pointer: coarse)').matches);
const bind = (id, key, kind) => { const e = $(id); if (kind === 'check') { e.checked = key === 'real' ? !set.real : set[key]; } else e.value = set[key]; e.addEventListener('input', () => { set[key] = kind === 'check' ? (key === 'real' ? !e.checked : e.checked) : kind === 'text' ? e.value : +e.value; keep(); apply(); }); };
bind('s-hard', 'hard'); bind('s-quality', 'quality', 'text'); bind('s-shotcam', 'shotcam'); bind('s-view', 'view'); bind('s-assist', 'real', 'check'); bind('s-way', 'way', 'text'); bind('s-mouse', 'mouse', 'check'); bind('s-sense', 'sense'); bind('s-invert', 'invert', 'check'); bind('s-all', 'all'); bind('s-music', 'music'); bind('s-stats', 'stats', 'check'); bind('s-easy', 'easy', 'check'); bind('s-pads', 'pads', 'text'); bind('s-size', 'size'); bind('s-stick', 'stick'); bind('s-blur', 'blur', 'check'); $('sky').value = set.sky; $('sky').addEventListener('input', e => { set.sky = +e.target.value; keep(); g.call('command', 17, set.sky, 0, 0); forget = true; });
function apply() { thumbs?.looks(); sound.volume(set.all, set.music); $('stats').hidden = !set.stats; if (!set.mouse && document.pointerLockElement) document.exitPointerLock(); }
for (const d of ['settings', 'keys']) { $(d).querySelector('[data-close]').onclick = () => $(d).close(); $(`${d}-open`).onclick = () => { keys(); $(d).showModal(); $(d).scrollTop = 0; }; }
const act = { resume, back: () => begin(mission, true), again: () => begin(mission), title: toTitle, settings: () => $('settings').showModal(), keys: () => { keys(); $('keys').showModal(); $('keys').scrollTop = 0; }, next: () => { if (mission === 11) return begin(12); const l = course(mission) ? COURSES : offers(); begin(l[(l.findIndex(m => m.id === mission) + 1) % l.length].id); } };
for (const b of document.querySelectorAll('[data-go]')) b.onclick = () => act[b.dataset.go]();
document.addEventListener('click', e => { if (e.target.closest?.('button')) { sound.start(); sound.volume(set.all, set.music); if (!e.target.closest('#touch')) sound.ui('tap'); } });

// Everything that changes between flying and the menus.
function go(to) { state = to; root.classList.toggle('play', to === 'play'); menu.was = null; if (to !== 'play' && document.pointerLockElement) document.exitPointerLock(); }
// Aircraft of the other side differ from mission to mission, so they may have to be built first.
function begin(id, half) { if (busy) return; const go = () => fly(id, half); return half ? go() : outfit(set.jet, id).then(go); }
// A flight to a city begins in front of what one comes to see, with the sun behind one's shoulder as far as the hour allows.
function arrive_(id) {
  const p = new Float32Array(g.memory.buffer, g.at(42), 24), q = sight; p[0] = 0; if (!q || !set.spot || id !== (q.night ? 5 : 0)) return; const m = new Uint8Array(g.memory.buffer, g.at(5), 2048 * 2048 * 4), high = (x, z) => { const k = (Math.max(0, Math.min(2047, Math.round(z / 24 + 1024))) * 2048 + Math.max(0, Math.min(2047, Math.round(x / 24 + 1024)))) * 4; return (m[k] * 256 + m[k + 1]) / 65535 * 3700 - 300; };
  p[0] = 99; const from = arrival(q, high, 1700); from[1] = Math.max(from[1] + 40, high(q.x, q.z) + 190, high(from[0], from[2]) + 190); p.set(from, 8); p.set(q.night ? [1.6, 262, -.03, 1] : [34, light(q), -.05, 0], 13);
}
function fly(id, half) {
  const old = half && g.call('command', 12, 0, 0, 0); mission = id; sound.start(); sound.volume(set.all, set.music); sound.hush(false); if (!old) { if (id > 20) sorties.lay(id, set.hard, best['won' + id] ?? 0); else arrive_(id); g.call('start', id, set.hard); } g.call('command', 8, set.view, 0, 0); g.call('command', 5, 0, 0, 0); input.clear(); input.grab(); hud.clear(); const r = g.report; said = old ? r[32] : 0; kills = old ? [r[30], r[59]] : [0, 0]; ended = 0; homed = false; shown = ''; spent = [r[10], r[13]]; queue.length = 0; line = null; $('radio').replaceChildren();
  for (const s of ['title', 'pause', 'end']) $(s).hidden = true; $('touch').hidden = !touch; thumbs.hello(); go('play'); forget = true; calmAt = performance.now() + 1500; document.activeElement?.blur?.(); if (!old && sight && g.report && new Float32Array(g.memory.buffer, g.at(42), 1)[0] === 99) hud.flash(sight.sight, '#f3f1ea', sight.name);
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
  const r = g.report, q = course(mission), t = r[963] + r[964], old = best[mission]; go('end'); queue.length = 0; line = null; $('radio').replaceChildren(); if (!old || t < old) { best[mission] = +t.toFixed(2); write(of('rattler.best'), best); }
  sheet(!old || t < old ? '새 기록' : '완주', [['코스', q.name], ['기체', JETS[set.jet][0]], ['시간', exact(r[963])], ['놓친 링', r[964] ? `${r[964] / 3}개 · +${r[964]}초` : '없음'], ['기록', exact(t)], ['메달', medal(q, t) || '없음'], ['다음 메달', (m => m ? exact(m) : '전부 땄다')([...q.medal].reverse().find(m => t > m))], ['최고', exact(best[mission])]], ['next']);
}
// The map holds the flight still while it is open.
function chart() { if (state !== 'play') return; go('pause'); g.call('command', 5, 1, 0, 0); $('touch').hidden = true; input.clear(); sound.hush(true); map.open(); }
// A lesson, or a line of help for those who are new: what to do, with the keys of what is at hand, and how far it is.
let homed = false, shown = '', spent = [0, 0];
function task(r) {
  let q = null, hint = false; const all = STEPS[mission], hand = touch ? 3 : input.gamepad() ? 2 : 1, on = state === 'play' && r[63] > 0;
  if (on && all) { q = all[r[27]]; if (q && !q[hand]) { g.call('command', 19, 0, 0, 0); q = null; } }
  else if (on && !course(mission)) { hint = true; if (r[13] < spent[1]) { log.flared++; note(); } if (r[10] < spent[0]) { log.fired++; note(); } spent = [r[10], r[13]]; q = r[24] < 3200 && log.flared < 3 ? HINTS.flare : r[21] > 0 && log.fired < 2 ? HINTS.fire : r[968] === 3 && r[53] < .5 && r[0] < 170 && Math.hypot(r[965], r[966], r[967]) < 3500 && log.landed < 2 ? HINTS.wheels : null; }
  const key = q ? `${q[0]}${hand}${hint}` : ''; if (key !== shown) { shown = key; const e = $('task'); e.hidden = !q; if (q) { e.classList.toggle('hint', hint); e.querySelector('b').textContent = q[0]; e.querySelector('span').replaceChildren(...q[hand].map(k => make('kbd', hand === 2 ? button(k) : k))); e.querySelector('button').textContent = touch ? '건너뛰기' : 'Enter  건너뛰기'; } }
  if (q && !hint) $('task').querySelector('u').style.width = `${Math.min(100, 100 * r[1019] / Math.max(r[1020], .01))}%`;
}
$('task').querySelector('button').onclick = () => g.call('command', 19, 0, 0, 0); addEventListener('keydown', e => { if (e.code === 'Enter' && state === 'play' && STEPS[mission] && !e.repeat) g.call('command', 19, 0, 0, 0); });
function finish(won) {
  sound.ui(won ? 'won' : 'lost');
  if (won && course(mission)) return arrive();
  if (won && STEPS[mission]) { log.won[mission] = (log.won[mission] ?? 0) + 1; note(); go('end'); queue.length = 0; line = null; $('radio').replaceChildren(); $('task').hidden = true; tab = 0; return sheet('훈련 완료', [['훈련', LESSONS.find(q => q.id === mission).name], ['시간', time(g.report[28])]], ['next']); }
  const r = g.report, m = ALL.find(q => q.id === mission) ?? { name: SORTIES[mission] }, hp = Math.round(r[9]), score = Math.round(r[29] + (won ? 3000 + hp * 20 + Math.max(0, 600 - r[28]) * 5 : 0)); go('end'); queue.length = 0; line = null; $('radio').replaceChildren(); $('end-name').textContent = won ? '임무 완료' : r[31] === 3 ? '방어 실패' : '격추당함';
  // The log of the pilot, and what is new in it.
  const had = MEDALS.map(([, , has]) => !!has(log)), was = rank(), side = r[1021] === 2, ace = r[1022] === 2, star = won ? 1 + 2 * side + 4 * ace : 0; $('task').hidden = true;
  log.sorties++; log.time += r[28]; log.kills += r[30]; log.ground += r[59]; log.sides += +side; if (ace) log.aces[mission] = (log.aces[mission] ?? 0) + 1; log.points += score; log.most = Math.max(log.most, r[30]); if (homed) log.landed++; if (won) { log.wins++; log.won[mission] = (log.won[mission] ?? 0) + 1; log.jets[set.jet] = (log.jets[set.jet] ?? 0) + 1; if (hp >= 100) log.clean++; if (set.hard > 1) log.hard++; if (set.spot) { const at = `${set.spot.lat},${set.spot.lon}`; if (!log.places.includes(at)) log.places.push(at); } } note();
  if (star && ACES[mission]) best['star' + mission] = (best['star' + mission] ?? 0) | star; const more = []; if (ACES[mission]) { more.push(['보조 목표', side ? '달성' : r[1021] === 3 ? '놓침' : '—'], ['에이스', ace ? ACES[mission] : '—']); if (won) more.push(['별', stars(star)]); } if (rank() > was) more.push(['진급', RANKS[rank()][0]]); const fresh = MEDALS.filter(([, , has], i) => !had[i] && has(log)).map(([n]) => n); if (fresh.length) more.push(['훈장', fresh.join(', ')]);
  if (won && mission > 20) best['won' + mission] = (best['won' + mission] ?? 0) + 1; if (won && score > (best[mission] ?? 0)) best[mission] = score; if (won) write(of('rattler.best'), best);
  $('end-list').replaceChildren(...[['임무', m.name], ['기체', JETS[set.jet][0]], ['시간', time(r[28])], ['격추', r[30]], ['지상 · 함선', r[59]], ['점수', score.toLocaleString()], ...more].flatMap(([a, b]) => { const x = document.createElement('dt'), y = document.createElement('dd'); x.textContent = a; y.textContent = b; return [x, y]; })); $('end').querySelector('[data-go=next]').hidden = !won; $('end').querySelector('[data-go=back]').hidden = won || !r[57]; $('end').hidden = false; $('touch').hidden = true; $('end').querySelector('button:not([hidden])').focus();
}

// A gamepad walks through the menus: up and down, A to choose, B to go back.
const menu = { was: null };
// Among the cards one goes to the one beside, and off the end of a row to the next tab.
const step = (e, turn) => { const to = turn > 0 ? e.nextElementSibling : e.previousElementSibling; if (!to || Math.abs(to.offsetTop - e.offsetTop) > 4) return false; to.focus(); return true; };
// Up and down go to the card above or below.
const climb = (e, way) => { const l = [...e.parentNode.children].filter(q => (q.offsetTop - e.offsetTop) * way > 4); if (!l.length) return false; const y = l.reduce((m, q) => way > 0 ? Math.min(m, q.offsetTop) : Math.max(m, q.offsetTop), way > 0 ? 1e9 : -1e9), to = l.filter(q => q.offsetTop === y).sort((a, b) => Math.abs(a.offsetLeft - e.offsetLeft) - Math.abs(b.offsetLeft - e.offsetLeft))[0]; to.focus(); to.scrollIntoView({ block: 'nearest' }); return true; };
function padMenu() {
  const q = input.gamepad(); if (!q) return; const b = n => q.buttons[n]?.pressed ?? false, now = [b(12) || q.axes[1] < -.55, b(13) || q.axes[1] > .55, b(14) || q.axes[0] < -.55, b(15) || q.axes[0] > .55, b(0), b(1), b(9), b(8) || b(17)], was = menu.was; menu.was = now; if (!was) return; const hit = now.map((v, i) => v && !was[i]); if (!hit.includes(true)) return; root.classList.add('pad');
  // On the map every way goes to the next place that has been found.
  if ($('map').open) { const n = +(hit[1] || hit[3]) - +(hit[0] || hit[2]); if (n) map.step(n); else if (hit[4] && !$('map-go').hidden) $('map-go').click(); else if (hit[5] || hit[6] || hit[7]) $('map').close(); return; }
  const open = [$('settings'), $('keys'), $('globe')].find(d => d.open), box = open ?? ['pause', 'end', 'title'].map($).find(s => !s.hidden); if (!box) return; const list = [...box.querySelectorAll('button, select, input')].filter(e => e.offsetParent && !e.dataset.tab), i = list.indexOf(document.activeElement), e = list[i], turn = +hit[3] - +hit[2];
  // On the title, left and right go from one tab to the next.
  if (turn && box === $('title') && !e?.closest('.row') && !(e?.closest('#cities') && step(e, turn))) { const l = tabs.filter(shown_), i = l.findIndex(b => +b.dataset.tab === tab); l[(i + turn + l.length) % l.length].click(); (tab === 3 ? $('jets').querySelector('[aria-pressed=true]') : tab === 6 ? $('cities').querySelector('[aria-current=true]') ?? $('cities').firstElementChild : tab === 5 ? tabs.find(b => +b.dataset.tab === 5) : $('missions').firstElementChild)?.focus(); }
  else if (turn && e?.tagName === 'SELECT') { e.selectedIndex = Math.max(0, Math.min(e.length - 1, e.selectedIndex + turn)); e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })); } else if (turn && e?.type === 'range') { if (turn > 0) e.stepUp(2); else e.stepDown(2); e.dispatchEvent(new Event('input', { bubbles: true })); }
  else if ((hit[0] || hit[1]) && e?.closest('#cities') && climb(e, hit[1] ? 1 : -1)) { /* went there */ }
  else if (hit[0] || hit[1] || turn) { const to = list[i < 0 ? 0 : (i + (hit[1] || turn > 0 ? 1 : -1) + list.length) % list.length]; to?.focus(); to?.scrollIntoView({ block: 'nearest' }); }
  else if (hit[4]) e?.click(); else if (hit[5]) { if (open) open.close(); else if (state === 'pause') resume(); } else if (hit[6] && !open && state === 'pause') resume();
  // The page may be without focus of its own in its frame, so the choice is marked by hand.
  for (const q of document.querySelectorAll('.on')) q.classList.remove('on'); document.activeElement?.classList.add('on'); if (!hit[4]) sound.ui('move');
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
  if (!line && queue.length) { const [who, what] = queue.shift(); line = { t: 1.5 + what.length * .085 }; const p = document.createElement('p'), b = document.createElement('b'); p.style.margin = 0; b.textContent = SPEAKERS[who]; p.append(b, what); if (who === 'x') p.className = 'foe'; $('radio').replaceChildren(p); sound.radio(line.t - .35); }
  if (r[30] > kills[0]) { hud.flash('격추', '#f4fff8', `${r[30]}`); sound.ui('kill'); } if (r[59] > kills[1]) { hud.flash('파괴', '#f4fff8'); sound.ui('kill'); } kills = [r[30], r[59]];
}

function discover(k) { if (found.has(k) || k >= names.length) return; found.add(k); write(of('rattler.found'), [...found]); hud.flash(names[k], '#ffd27a', `장소 발견 ${found.size} / ${names.length}`); sound.ui('found'); }
// A finger on an enemy, or close to it, makes it the target.
function pick(x, y) {
  const b = root.getBoundingClientRect(), k = $('hud').width / b.width; let to = null, best = 46; for (const t of seen?.targets ?? []) { if (t.side <= 0) continue; const p = seen.at(t.p), d = Math.hypot(p.x / k + b.x - x, p.y / k + b.y - y); if (p.front && d < best) { best = d; to = t; } }
  if (to) { g.call('command', 14, to.id, 0, 0); sound.ui('target'); } return !!to;
}

// ---------------------------------------------------------------- pictures
// More points than that nobody sees, and the card stays cooler.
const FULL = .85; let forget = true, scale = .72, tier = 2, highest = 2, last = 0, count = 0, fps = 60, shownAt = 0;
function sizes() {
  const frozen = state === 'demo' && demo.frozen && card.deep;
  const w = root.clientWidth, h = root.clientHeight, d = devicePixelRatio || 1, tiers = [540, 900, 1080, 1300], q = set.quality === 'auto' ? tier : +set.quality; let ow = w * d, oh = h * d; const most = Math.min(1, tiers[q] / Math.min(ow, oh), Math.sqrt(2_390_000 / (ow * oh))); ow = Math.max(64, Math.floor(ow * most)); oh = Math.max(64, Math.floor(oh * most));
  const k = Math.min(frozen ? 1 : set.quality === 'auto' ? scale : [.5, .67, .85, 1][q], Math.sqrt(1_470_000 / (ow * oh))); if (canvas.width !== ow || canvas.height !== oh) { canvas.width = ow; canvas.height = oh; } return [Math.max(48, Math.round(ow * k / 8) * 8), Math.max(48, Math.round(oh * k / 8) * 8), ow, oh, q];
}
// Looks for the size that the card manages. What counts is whether pictures are missing, since a card that has
// little to do slows itself down and then seems to be busy.
let pace = {}, calmAt = 0, ticks = 0, drew = 0, since = 0, roof = 9, roofAt = 0;
function adapt(now) {
  if (now - since < 800) return; const s = (now - since) / 1000, rate = drew / s, hz = ticks / s, load = card.total; ticks = drew = 0; since = now; pace = { fps: Math.round(rate), hz: Math.round(hz), load: +load.toFixed(1), scale: +scale.toFixed(2), tier }; if (now < calmAt) return; if (set.quality !== 'auto' || s > 2 || state === 'pause' || card.seen < 5) return;
  const goal = Math.min(tier ? 56 : 36, hz * .92), least = tier ? .45 : .62, was = scale; if (now - roofAt > 12000) roof = 9;
  if (rate < goal && load > (tier ? 7 : 14)) { roof = scale; roofAt = now; scale *= Math.max(.82, rate / goal * .97); if (scale < least && tier > 0) { tier--; scale = .75; roof = 9; } } else if (load < (tier ? 10 : 20)) { const to = scale * 1.09; if (to < roof * .98) scale = to; if (scale > FULL * 1.02 && tier && tier < highest) { tier++; scale = .72; } }
  scale = Math.max(least, Math.min(FULL, scale)); if (Math.abs(scale - was) < .015) scale = was; else card.forget();
}
function frame(now) {
  requestAnimationFrame(frame); ticks++; if (!g || busy || card.lost || document.hidden) return; const real = Math.min((now - last) / 1000, .1); if (state !== 'play' && state !== 'demo') padMenu(); if (card.busy > 1) return; last = now; drew++; fps += (1 / Math.max(real, .001) - fps) * .05;
  if (state === 'title' || state === 'demo') { g.input.fill(0); g.input[I.BLUR] = set.blur ? 1 : 0; g.input[I.FAR] = root.clientWidth > 900 ? (tab === 3 ? -5 : -3.4) : 0; } else if (state === 'end') g.input.fill(0); else input.poll(real); if (state === 'demo') { g.call('step', Math.max(1, demo.frame(real) * 1e6)); if (++count % 15 === 0) facts(); if (now - lit > 3200) $('demo').classList.add('calm'); } else if (state !== 'pause') g.call('step', Math.max(1, real * 1e6)); else g.call('step', 1);
  const [w, h, ow, oh, q] = sizes(); card.draw(w, h, ow, oh, (forget ? 1 : 0) | (q === 0 ? 2 : 0)); forget = false; if (state === 'demo') demo.after(); if (state !== 'demo' || !demo.frozen) adapt(now); const r = g.report; root.classList.toggle('pit', state === 'play' && r[25] === 1);
  const bare = touch && set.pads === 'off' && !$('touch').classList.contains('intro'); if (touch && state === 'play') thumbs.show(r);
  seen = hud.draw(r, real, { hidden: state !== 'play', touch, bare, stats: set.stats, stick: input.stick(), rudder: touch ? (bare ? ['‹', '›'] : null) : input.gamepad() ? [button('LB'), button('RB')] : ['Q', 'E'] }); if (now - shownAt > (r[25] === 1 ? 66 : 400)) { shownAt = now; const b = Math.asin(Math.max(-1, Math.min(1, -r[83]))); show(r, { targets: seen.targets, shots: seen.shots, pitch: b, bank: Math.atan2(-r[77], r[80]), line: r[24] < 9000 ? 'MISSILE' : r[14] ? 'MRM  ' + (r[21] > 0 ? 'LOCK' : 'SRCH') : 'SRM  ' + (r[21] > 0 ? 'LOCK' : 'SRCH') }); card.screens = true; }
  const foes = seen.targets.filter(t => t.side > 0 && t.dist < 9000).length; sound.mood(state === 'title' || state === 'demo' ? 1 : state === 'play' ? 1 : 0, state === 'title' ? .22 : state === 'demo' ? (demo.frozen ? .12 : .75) : r[24] < 6000 ? 1 : Math.min(1, .30 + foes * .22)); sound.frame(r, { live: state === 'play', gun: g.input[I.GUN] > 0 && own(r[25]), on: (k, far, size) => { if (k === 6) hud.flash('빗나감', '#c9d6cd'); else if (state === 'play' && k === 8) { hud.flash('다리 통과', '#8dffb0', '+500'); sound.ui('under'); } else if (state === 'play' && k === 10) discover(size); else if (state === 'play' && k === 11) { hud.flash(STEPS[mission] ? `${size}` : `${size + 1} / ${r[962]}`, '#7fe8ff'); sound.ui('gate', size); } else if (state === 'play' && k === 12) { hud.flash('놓침', '#ffb040', STEPS[mission] ? '' : '+3초'); sound.ui('bad'); } else if (state === 'play' && k === 14) { homed = true; hud.flash('착륙', '#8dffb0', '+2000'); sound.ui('side'); } else if (state === 'play' && k === 15) { hud.flash('보조 목표', '#7fd4ff', '+1500 · 수리 · 재무장'); sound.ui('side'); } else if (state === 'play' && k === 16) { hud.flash(ACES[mission] ?? '에이스', '#ffc65c', '격추 +2500'); sound.ui('named'); } else if (state === 'play' && k === 17) { hud.flash('좋아', '#8dffb0'); sound.ui('good'); } else if (state === 'play' && k === 9) { hud.flash(`${GUARDED[mission] ?? '방어 목표'} 피격`, '#ff4b3a'); input.rumble(1, .5, 400); } else if (state === 'play' && k === 3) input.rumble(1, .7, 260); else if (state === 'play' && k === 2) input.rumble(.15, .5, 140); } });
  task(r); if (state === 'play') { talk(r, real); if (r[31] > 0 && !ended) { ended = 1; setTimeout(() => { if (state === 'play') finish(r[31] === 1); }, r[31] === 1 ? 300 : 500); } }
  if (set.stats && ++count % 12 === 0) $('stats').textContent = `${fps.toFixed(0)} fps  GPU ${card.total.toFixed(1)} ms  CPU ${card.cpu.toFixed(1)} ms\n${w}×${h} → ${ow}×${oh}  ${card.name}`;
}

// Lets the page draw between steps. Timers would crawl in a page that is not in view.
const breathe = () => new Promise(r => { const c = new MessageChannel(); c.port1.onmessage = () => { c.port1.close(); r(); }; c.port2.postMessage(0); });
async function main() {
  try {
    if (!navigator.gpu) throw new Error('no-webgpu'); say('불러오는 중', .05); g = await load({ progress: () => say('', .2) }); await paint(g); if (set.spot) { try { names = (await earth(g, set.spot, { tell: (s, k) => say(s, .2 + .4 * k) })).names; sorties = makeSorties(g, names); } catch (e) { console.warn(e); set.spot = null; } } if (set.isle && !set.spot) say('섬 만드는 중', .2); if (!set.spot) await g.island(set.isle, k => say('', .2 + .25 * k)); say('기체 조립 중', .45); g.call('dress', set.jet, mission); await g.build(0, 0, s => say('', .45 + .009 * (s || 23))); dress(g);
    say('셰이더 준비 중', .66); card = await makeCard({ ...g, canvas, kernels: g.kernels, progress: (a, b) => say('', .66 + .28 * a / b) }); say('구름 만드는 중', .95); await card.settle(); g.kernels = null; tier = /intel/i.test(card.name) || touch ? 0 : 2; if (!tier) scale = .7; card.onlost = () => { $('load').hidden = false; $('load').classList.remove('gone'); say('그래픽 장치 연결이 끊겼습니다. 페이지를 새로 고치세요.', 0); };
    hud = makeHud($('hud')); const order = a => { const q = state === 'play' ? g.call('command', 16, a, 0, 0) : 0; if (q > 1) { hud.flash(ORDERS[q - 2], '#8dffb0'); sound.ui('order'); } return q; }, command = (k, a = 0) => { if (state === 'play') { g.call('command', k, a, 0, 0); if (k === 1 || k === 4 || k === 14) sound.ui(k === 4 ? 'weapon' : 'target'); } }, playing = () => state === 'play';
    thumbs = makeTouch({ root, set, command, pause, playing, report: g.report, pick }); thumbs.save = () => { $('s-pads').value = set.pads; keep(); }; input = makeInput({ input: g.input, report: g.report, set, command, order, pause, playing, root, touch: thumbs, chart }); thumbs.chart = chart; const hop = k => g.call('command', 15, k, 0, 0); hop.can = () => mission === 0 || mission === 5; map = makeMap({ memory: g.memory, at: g.at(5), chart: g.chart, report: g.report, found: () => found, go: Object.assign(k => { hop(k); hud.clear(); forget = true; }, { can: hop.can }), names: () => names, closed: () => { if (state === 'pause') resume(); } }); show = displays(g); missions(); isle(); apply(); g.call('command', 17, set.sky, 0, 0); toTitle(); say('', 1); last = performance.now(); requestAnimationFrame(frame); $('load').classList.add('gone'); sound.carve(); window.rattler = { watch, get demo() { return demo; }, sound, g, card, begin, wear, travel, visit: id => visit(CITIES.find(q => q.id === id)), get names() { return names; }, get sorties() { return sorties; }, get set() { return set; }, get busy() { return busy; }, get state() { return state; }, get pace() { return pace; } };
  } catch (e) {
    console.error(e); const m = String(e.message ?? e); say(m === 'no-webgpu' ? '이 게임은 WebGPU가 필요합니다. 최신 크롬이나 엣지, 사파리 26 이상에서 하드웨어 가속을 켜고 열어 주세요.' : m === 'small-buffers' ? '그래픽 메모리가 부족해 실행할 수 없습니다. 데스크톱에서 열어 주세요.' : `시작하지 못했습니다: ${m}`, 0); window.rattler = { failed: m };
  }
}
main();

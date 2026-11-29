// Trailboard website: the page is a board and the scroll drives a camera
// along one trail of cards. Each stop shows one thing the app does, by doing
// it. No libraries.
//
// Scroll position P is in stops: stop i holds from P = i to i + 0.5, then the
// camera flies to stop i + 1 (P = i + 0.5 to i + 1) on a smooth zoom path
// (van Wijk & Nuij, "Smooth and efficient zooming and panning", 2003: the
// path a zoomable interface takes so a long move zooms out on the way).
// Each stop's own animation runs on its local progress p (0..1), so
// scrolling back plays it backwards. `?at=3.2` opens at P = 3.2 (screenshots).
(() => {
  'use strict';
  const root = document.documentElement;
  const $ = (s, el = document) => el.querySelector(s);
  const $$ = (s, el = document) => [...el.querySelectorAll(s)];
  const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
  const lerp = (a, b, t) => a + (b - a) * t;
  const ease = t => t < .5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
  const easeOut = t => 1 - Math.pow(1 - t, 3);
  const back = t => { const c = 1.7; return 1 + (c + 1) * Math.pow(t - 1, 3) + c * Math.pow(t - 1, 2); };
  const seg = (p, a, b) => clamp((p - a) / (b - a));

  setupCopy();
  if (!root.classList.contains('board')) { $('.hud-panel').hidden = true; return; }

  const world = $('#world');
  const svg = $('.links', world);
  const NS = 'http://www.w3.org/2000/svg';

  // ---------- The board's cards ----------
  const PAGES = [
    // The first trail: the one the reader follows.
    { id: 'a', r: [1310, 300, 600, 400], c: 'blue', kind: 'article', title: 'Turbofan', tag: 'Jet engines', ch: 0,
      text: 'A jet engine with a large fan ahead of its core. Most of the air it moves flows <span class="lk">around the core</span>, which makes it quieter and thriftier.' },
    { id: 'b', r: [2030, 300, 600, 400], c: 'mag', kind: 'article', title: 'Jet engine', ch: 1, from: 'a',
      text: 'Squeeze air, burn fuel in it, throw it out of the back. The idea rests on a <span class="lk">pressure cycle</span> and on <span class="lk">one stubborn engineer</span>.' },
    { id: 'c', r: [2750, 300, 600, 400], c: 'orange', kind: 'gallery', title: 'Brayton cycle', ch: 2, from: 'b' },
    { id: 'd', r: [2750, 790, 600, 400], c: 'yellow', kind: 'profile', title: 'Frank Whittle', ch: 2, from: 'b' },
    // The rest of the afternoon, for the zoomed-out view.
    { id: 's1', r: [200, 1500, 600, 400], c: 'green', kind: 'picture', title: 'Sourdough starter', tag: 'Bread', ch: 3 },
    { id: 's2', r: [920, 1500, 600, 400], c: 'green', kind: 'article', title: 'Hydration', ch: 3, from: 's1' },
    { id: 's3', r: [920, 1990, 600, 400], c: 'green', kind: 'gallery', title: 'Autolyse', ch: 3, from: 's2' },
    { id: 'r1', r: [1640, 1500, 600, 400], c: 'blue', kind: 'article', title: 'async and await', tag: 'Rust async', ch: 3 },
    { id: 'r2', r: [2360, 1500, 600, 400], c: 'orange', kind: 'article', title: 'Futures explained', ch: 3, from: 'r1' },
    { id: 'r3', r: [3080, 1500, 600, 400], c: 'mag', kind: 'profile', title: 'Pinning', ch: 3, from: 'r2' },
    { id: 'r4', r: [3080, 1990, 600, 400], c: 'yellow', kind: 'picture', title: 'Wakers', ch: 3, from: 'r2' },
    // Tidy: a messy coffee trail.
    ...['Moka pot', 'Espresso', 'Crema', 'Pour-over', 'Roasting', 'Burr grinder'].map((t, k) => ({
      id: 't' + k, r: [4920 + (k % 3) * 400, 1500 + Math.floor(k / 3) * 290, 360, 240], c: ['orange', 'yellow', 'orange', 'blue', 'mag', 'blue'][k],
      kind: ['article', 'picture', 'gallery', 'article', 'profile', 'picture'][k], title: t, tag: k ? '' : 'Coffee', ch: 4,
      from: [null, 't0', 't1', 't0', 't3', 't3'][k],
      mess: [[260, 140, -7], [-180, 260, 5], [-560, 40, -3], [420, -120, 8], [-120, -230, -6], [-640, -160, 4]][k] })),
    // Fold: a trail that becomes a stack.
    ...['Tide pool', 'Sea anemone', 'Hermit crab', 'Barnacle', 'Intertidal zone'].map((t, k) => ({
      id: 'f' + k, r: [[4920, 2640], [5280, 2640], [5280, 2910], [5640, 2910], [6000, 2910]][k].concat([320, 210]),
      c: ['blue', 'mag', 'orange', 'yellow', 'green'][k], kind: ['picture', 'article', 'profile', 'gallery', 'article'][k],
      title: t, tag: k ? '' : 'Shore', ch: 5, from: k ? 'f' + (k - 1) : null })),
    // Keys: four cards to move between.
    ...['Lighthouse', 'Fresnel lens', 'Foghorn', 'Lightship'].map((t, k) => ({
      id: 'k' + k, r: [7520 + (k % 2) * 370, 2420 + Math.floor(k / 2) * 270, 320, 210], c: ['yellow', 'blue', 'orange', 'mag'][k],
      kind: k === 2 ? 'links' : ['picture', 'article', 'links', 'profile'][k], title: t, tag: k ? '' : 'Coast', ch: 6,
      from: [null, 'k0', 'k0', 'k1'][k] })),
  ];

  const kinds = {
    article: p => `<div class="pg-nav"><i></i><i></i><i></i></div><h3 class="pg-h">${p.title}</h3>` +
      (p.text ? `<p class="pg-t">${p.text}</p>` : '') +
      `<div class="pg-lines"><i></i><i style="--w:88%"></i><i></i><i style="--w:56%"></i></div><figure class="pg-img"></figure>` +
      `<div class="pg-lines wide"><i></i><i style="--w:94%"></i><i></i><i style="--w:72%"></i><i></i><i style="--w:84%"></i></div>`,
    gallery: p => `<div class="pg-nav"><i></i><i></i><i></i></div><h3 class="pg-h">${p.title}</h3>` +
      `<div class="grid6">${[0, 1, 2, 3, 4, 5].map(k => `<i style="--k:${(k * 7) % 5}"></i>`).join('')}</div>` +
      `<div class="pg-lines"><i></i><i style="--w:60%"></i></div>`,
    profile: p => `<div class="pg-nav"><i></i><i></i><i></i></div><div class="prof"><b></b><h3 class="pg-h">${p.title}</h3></div>` +
      `<div class="pg-lines"><i></i><i style="--w:92%"></i><i></i><i style="--w:70%"></i><i></i><i style="--w:40%"></i></div>` +
      `<div class="pg-lines"><i></i><i style="--w:86%"></i><i></i><i style="--w:52%"></i></div>`,
    picture: p => `<div class="pic"></div><h3 class="pg-h">${p.title}</h3><div class="pg-lines"><i></i><i style="--w:66%"></i><i></i><i style="--w:80%"></i></div>`,
    links: p => `<div class="pg-nav"><i></i><i></i><i></i></div><h3 class="pg-h">${p.title}</h3>` +
      `<p class="pg-t">Sounded in <span class="lk">fog</span> from <span class="lk">headlands</span> and <span class="lk">ships</span>.</p>` +
      `<div class="pg-lines"><i></i><i style="--w:70%"></i><i></i></div>`,
  };

  const cards = {};
  for (const p of PAGES) {
    const el = document.createElement('article');
    el.className = 'card page deco' + (p.r[2] < 500 ? ' small' : '');
    el.setAttribute('aria-hidden', 'true');
    el.dataset.id = p.id;
    el.style.cssText = `--c:var(--${p.c});--u:${p.r[2] / 600};--cw:${p.r[2]}px`;
    el.innerHTML = `<div class="lbl"><span class="lbl-in">${p.tag ? `<b class="tag">${p.tag}</b>` : ''}<i class="fav"></i><span>${p.title}</span></span></div>` +
      `<div class="sheet kind-${p.kind}">${kinds[p.kind](p)}</div>`;
    world.appendChild(el);
  }
  // A small desktop window, recoloured by the theme stop.
  const desk = document.createElement('div');
  desk.className = 'card desk deco';
  desk.dataset.id = 'desk';
  desk.dataset.rect = '9360 4260 760 480';
  desk.setAttribute('aria-hidden', 'true');
  desk.innerHTML = `<div class="desk-bar"><i></i><i></i><i></i><span>Space 1</span></div><div class="desk-board">` +
    `<svg viewBox="0 0 760 434" aria-hidden="true"><path d="M262 104C300 104 300 104 338 104" style="stroke:var(--mag)"/><path d="M558 104C600 104 560 270 602 270" style="stroke:var(--orange)"/></svg>` +
    [['blue', 42, 70], ['mag', 338, 70], ['orange', 520, 236]].map(([c, x, y]) => `<div class="mini" style="--c:var(--${c});left:${x}px;top:${y}px"><b></b><i></i><i></i><i style="--w:60%"></i></div>`).join('') + '</div>';
  world.appendChild(desk);
  // The dotted board itself, big enough for any zoom.
  const plane = document.createElement('div');
  plane.className = 'plane';
  plane.style.cssText = 'position:absolute;left:-6000px;top:-6000px;width:24000px;height:18000px;' +
    'background-image:radial-gradient(var(--dot) 1.6px,transparent 1.8px);background-size:28px 28px;pointer-events:none';
  world.prepend(plane);

  for (const el of $$('[data-id]', world)) {
    const id = el.dataset.id;
    const spec = PAGES.find(p => p.id === id);
    const r = spec ? spec.r : el.dataset.rect.split(' ').map(Number);
    el.style.left = r[0] + 'px';
    el.style.top = r[1] + 'px';
    el.style.width = r[2] + 'px';
    if (r[3]) el.style.height = r[3] + 'px';
    cards[id] = { el, spec, x: r[0], y: r[1], w: r[2], h: r[3] || 0, dx: 0, dy: 0, rot: 0, sc: 1, op: 1, z: 0 };
  }
  const measure = () => { for (const c of Object.values(cards)) c.h = c.el.offsetHeight; };

  function place(c) {
    c.el.style.transform = `translate(${c.dx}px,${c.dy}px) rotate(${c.rot}deg) scale(${c.sc})`;
    c.el.style.opacity = c.op;
    c.el.style.visibility = c.op < .01 ? 'hidden' : '';
    if (c.z) c.el.style.zIndex = c.z;
  }
  const rect = id => { const c = cards[id]; return { x: c.x + c.dx, y: c.y + c.dy, w: c.w, h: c.h }; };

  // Grow a card out of where it was opened from.
  function reveal(id, s, fromX = -60, fromY = 0) {
    const c = cards[id], e = s >= 1 ? 1 : back(clamp(s));
    c.op = clamp(s * 2.5);
    c.sc = lerp(.82, 1, e);
    c.dx = lerp(fromX, 0, easeOut(clamp(s)));
    c.dy = lerp(fromY, 0, easeOut(clamp(s)));
    place(c);
  }

  // ---------- Trail lines ----------
  const links = [];
  for (const p of PAGES) if (p.from) {
    const path = document.createElementNS(NS, 'path');
    path.setAttribute('pathLength', '1');
    path.style.stroke = `var(--${p.c})`;
    path.style.strokeWidth = p.r[2] < 500 ? 4 : 5;
    path.style.strokeDasharray = '1 1';
    svg.appendChild(path);
    links.push({ from: p.from, to: p.id, path, prog: 1, op: 1 });
  }
  function linkD(a, b) {
    const k = Math.min(56, a.h * .15);
    if (b.x >= a.x + a.w - 20) {
      const sx = a.x + a.w, sy = a.y + k, ex = b.x, ey = b.y + Math.min(56, b.h * .15), m = (ex - sx) * .55;
      return `M${sx} ${sy}C${sx + m} ${sy} ${ex - m} ${ey} ${ex} ${ey}`;
    }
    const sx = a.x + Math.min(48, a.w * .15), sy = a.y + a.h, ex = b.x + Math.min(48, b.w * .15), ey = b.y - 34, m = (ey - sy) * .55;
    return `M${sx} ${sy}C${sx} ${sy + m} ${ex} ${ey - m} ${ex} ${ey}`;
  }
  function drawLinks() {
    for (const l of links) {
      l.path.setAttribute('d', linkD(rect(l.from), rect(l.to)));
      l.path.style.strokeDashoffset = 1 - l.prog;
      l.path.style.opacity = l.prog > 0 ? l.op : 0;
    }
  }
  const link = (from, to) => links.find(l => l.from === from && l.to === to);

  // The site's own trail: a dotted path from stop to stop.
  const SITE = ['hero', 'n-follow', 'n-branch', 's1', 'n-tidy', 'n-fold', 'n-keys', 'n-find', 'n-private', 'n-desk', 'install'];
  const sitePaths = SITE.slice(1).map((id, k) => {
    const path = document.createElementNS(NS, 'path');
    path.setAttribute('class', 'site');
    path.style.stroke = `var(--${['mag', 'orange', 'green', 'orange', 'blue', 'yellow', 'blue', 'green', 'mag', 'yellow'][k]})`;
    svg.prepend(path);
    return { a: SITE[k], b: id, path };
  });
  function drawSite() {
    for (const s of sitePaths) {
      const a = rect(s.a), b = rect(s.b);
      const sx = a.x + a.w / 2, sy = a.y + a.h / 2, ex = b.x + b.w / 2, ey = b.y + b.h / 2;
      s.path.setAttribute('d', `M${sx} ${sy}C${lerp(sx, ex, .5)} ${sy} ${lerp(sx, ex, .5)} ${ey} ${ex} ${ey}`);
    }
  }

  // Headings the scroll writes, word by word.
  for (const h of $$('.note h2, .install h2', world)) {
    let i = 0;
    for (const n of [...h.childNodes]) {
      if (n.nodeType === 3) {
        const frag = document.createDocumentFragment();
        n.textContent.split(/(\s+)/).forEach(w => {
          if (!w) return;
          if (/^\s+$/.test(w)) { frag.append(w); return; }
          const s = document.createElement('span');
          s.className = 'w'; s.style.setProperty('--i', i++); s.textContent = w; frag.append(s);
        });
        n.replaceWith(frag);
      } else { n.classList.add('w'); n.style.setProperty('--i', i++); }
    }
  }
  $$('.hero-title span').forEach((s, i) => s.style.setProperty('--i', i));

  // ---------- Stops ----------
  const key = k => $$(`[data-key="${k}"]`).forEach(e => e.classList.add('on'));
  const keyOff = k => $$(`[data-key="${k}"]`).forEach(e => e.classList.remove('on'));
  const keyIf = (k, on) => (on ? key : keyOff)(k);

  // The pointer that clicks the first link.
  const ptr = document.createElement('div');
  ptr.className = 'ptr';
  ptr.innerHTML = '<svg viewBox="0 0 24 24" width="34" height="34"><path d="M4 2.5v17.2l4.6-4.3 3.1 6.9 3.1-1.4-3.1-6.8h6.4z" fill="#fff" stroke="#161826" stroke-width="1.4" stroke-linejoin="round"/></svg>';
  world.appendChild(ptr);
  const ring = document.createElement('div');
  ring.className = 'ring';
  world.appendChild(ring);

  // Where an element sits inside its card (layout offsets ignore transforms),
  // measured once per layout.
  const offs = new Map();
  const inCard = (el, id) => {
    let o = offs.get(el);
    if (!o) {
      let x = 0, y = 0, n = el;
      while (n && n !== cards[id].el) { x += n.offsetLeft; y += n.offsetTop; n = n.offsetParent; }
      offs.set(el, o = { x, y, w: el.offsetWidth, h: el.offsetHeight });
    }
    return { x: rect(id).x + o.x, y: rect(id).y + o.y, w: o.w, h: o.h };
  };
  const notesOf = j => $$(`[data-ch="${j}"]`, world).filter(e => e.matches('.note, .install'));

  const ROWS = [
    { t: 'Frank Whittle', k: 'Card', c: 'yellow', w: 'whittle' },
    { t: 'Power Jets W.1', k: 'Closed last week', c: 'blue', w: 'whittle' },
    { t: 'Jet engine', k: 'Card', c: 'mag', w: 'whittle' },
    { t: 'Gloster E.28/39', k: 'History', c: 'orange', w: 'whittle' },
    { t: 'Turbofan', k: 'Card', c: 'blue', w: '' },
    { t: 'Tidy the board', k: 'Command', c: 'green', w: '' },
    { t: 'Bread', k: 'Space', c: 'green', w: '' },
  ];
  let palQ = null;
  function palette(q, sel) {
    if (q === palQ) return;
    palQ = q;
    $('.pal-q').textContent = q;
    const hits = ROWS.filter(r => !q || r.t.toLowerCase().includes(q) || r.w.startsWith(q)).slice(0, 5);
    $('.pal-rows').innerHTML = hits.map((r, i) => {
      const at = q ? r.t.toLowerCase().indexOf(q) : -1;
      const t = at < 0 ? r.t : r.t.slice(0, at) + '<b>' + r.t.slice(at, at + q.length) + '</b>' + r.t.slice(at + q.length);
      const why = q && at < 0 ? `${r.k}, “${q}” on the page` : r.k;
      return `<li class="${i === 0 && sel ? 'sel' : ''}"><i class="fav" style="--c:var(--${r.c})"></i><span>${t}</span><em>${why}</em></li>`;
    }).join('');
  }

  const THEMES = [
    { board: '#161826', dot: '#2b2e45', note: '#1f2234', line: '#353a55', text: '#e4e7f6', text2: '#a6abc8', text3: '#70759a', page: '#eef0f8', ink: '#d0d4e6', ink2: '#8a90ab', blue: '#7aa2f7', mag: '#bb9af7', orange: '#ff9e64', yellow: '#ffd60a', green: '#9ece6a', r: 14 },
    { board: '#1d2021', dot: '#34302c', note: '#282828', line: '#45403b', text: '#ebdbb2', text2: '#bdae93', text3: '#857a6d', page: '#fbf1c7', ink: '#e3d3a8', ink2: '#928374', blue: '#83a598', mag: '#d3869b', orange: '#fe8019', yellow: '#fabd2f', green: '#b8bb26', r: 0 },
    { board: '#242933', dot: '#363d4b', note: '#2e3440', line: '#434c5e', text: '#eceff4', text2: '#c2c9d6', text3: '#7d8799', page: '#eceff4', ink: '#d8dee9', ink2: '#81899b', blue: '#88c0d0', mag: '#b48ead', orange: '#d08770', yellow: '#ebcb8b', green: '#a3be8c', r: 8 },
    { board: '#ece7e1', dot: '#d8cfc8', note: '#fffaf3', line: '#dcd2cc', text: '#2a2640', text2: '#575279', text3: '#8b86a3', page: '#ffffff', ink: '#ebe5df', ink2: '#9893a5', blue: '#286983', mag: '#907aa9', orange: '#d7827e', yellow: '#ea9d34', green: '#56949f', r: 22 },
  ];
  const hex = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
  const mix = (a, b, t) => { const x = hex(a), y = hex(b); return `rgb(${x.map((v, i) => Math.round(lerp(v, y[i], t))).join(' ')})`; };
  let themeAt = -1;
  function theme(v) { // v: 0..4 along the cycle, 4 = back to the first
    if (v === themeAt) return;
    themeAt = v;
    const i = Math.floor(v) % 4, j = (i + 1) % 4, t = ease(clamp((v - Math.floor(v) - .55) / .45));
    const A = THEMES[i], B = THEMES[j];
    if (v <= 0 || v >= 4) { for (const k in A) if (k !== 'r') root.style.removeProperty('--' + k); root.style.removeProperty('--r'); root.style.colorScheme = ''; }
    else {
      for (const k in A) if (k !== 'r') root.style.setProperty('--' + k, mix(A[k], B[k], t));
      root.style.setProperty('--r', lerp(A.r, B.r, t) + 'px');
      root.style.colorScheme = (t < .5 ? i : j) === 3 ? 'light' : 'dark';
    }
    const cur = Math.round(v) % 4;
    $$('.themes li').forEach(li => li.classList.toggle('on', +li.dataset.t === cur && v > 0 && v < 4));
  }

  const STOPS = [
    { name: 'Browse on a board', c: 'pale', frame: ['hero', 'a'], tall: ['hero'] },
    { name: 'Follow a link', c: 'mag', frame: ['a', 'b', 'n-follow'], tall: ['a', 'b'], note: 'n-follow',
      run(p) {
        const a = $('.lk', cards.a.el), at = inCard(a, 'a');
        a.classList.toggle('on', p > .2);
        const m = ease(seg(p, 0, .22));
        const x0 = rect('a').x + 520, y0 = rect('a').y + 360;
        ptr.style.transform = `translate(${lerp(x0, at.x + at.w * .55, m)}px,${lerp(y0, at.y + at.h * .6, m)}px)`;
        ptr.style.opacity = p > 0 && p < .62 ? 1 : 0;
        ptr.style.setProperty('--click', p > .22 && p < .45 ? 1 - seg(p, .22, .45) : 0);
        reveal('b', seg(p, .26, .62), -(rect('b').x - at.x) * .55, at.y - rect('b').y);
        link('a', 'b').prog = ease(seg(p, .28, .7));
      } },
    { name: 'Leave a trail', c: 'orange', frame: ['c', 'd', 'n-branch'], tall: ['c', 'd'], note: 'n-branch',
      run(p) {
        const [l1, l2] = $$('.lk', cards.b.el);
        l1.classList.toggle('on', p > .06 && p < .5);
        l2.classList.toggle('on', p > .36);
        reveal('c', seg(p, .1, .42), -160, 40);
        reveal('d', seg(p, .38, .7), -160, -200);
        link('b', 'c').prog = ease(seg(p, .1, .45));
        link('b', 'd').prog = ease(seg(p, .38, .74));
      } },
    { name: 'Zoom out', c: 'green', frame: [150, 120, 3550, 2330], tall: [150, 120, 3550, 2330], tilt: 30, caption: true,
      text: 'Zoom out and the whole afternoon is still there: every trail you followed, saved on your disk for tomorrow.',
      run(p) {
        ['s1', 's2', 's3', 'r1', 'r2', 'r3', 'r4'].forEach((id, k) => {
          const s = seg(p, .06 + k * .07, .3 + k * .07);
          reveal(id, s, 0, 120);
          const sp = PAGES.find(q => q.id === id);
          if (sp.from) link(sp.from, id).prog = ease(s);
        });
      } },
    { name: 'Tidy', c: 'orange', frame: ['n-tidy', [4900, 1440, 1180, 600]], tall: [[4900, 1440, 1180, 600]], note: 'n-tidy',
      run(p) {
        keyIf('T', p > .2 && p < .36);
        PAGES.filter(q => q.mess).forEach((q, k) => {
          const c = cards[q.id], s = seg(p, k * .025, .12 + k * .025);
          const t = ease(seg(p, .26 + k * .04, .62 + k * .04));
          c.op = clamp(s * 2); c.sc = lerp(.9, 1, easeOut(s));
          c.dx = lerp(q.mess[0], 0, t); c.dy = lerp(q.mess[1], 0, t); c.rot = lerp(q.mess[2], 0, t);
          c.z = 2 + ((k * 3) % 6); place(c);
          if (q.from) { const l = link(q.from, q.id); l.prog = 1; l.op = lerp(.35, 1, t) * clamp(s * 2); }
        });
      } },
    { name: 'Fold', c: 'blue', frame: ['n-fold', [4900, 2600, 1440, 540]], tall: [[4900, 2600, 1440, 540]], note: 'n-fold',
      run(p) {
        keyIf('S', p > .22 && p < .38);
        const q = ease(seg(p, .28, .72));
        PAGES.filter(s => s.id[0] === 'f').forEach((s, k) => {
          const c = cards[s.id], v = seg(p, k * .03, .14 + k * .03);
          c.op = clamp(v * 2); c.sc = lerp(.9, 1, easeOut(v));
          c.dx = lerp(0, cards.f0.x - c.x + k * 12, q); c.dy = lerp(0, cards.f0.y - c.y + k * 12, q);
          c.rot = Math.sin(q * Math.PI) * (k % 2 ? 3 : -3);
          c.z = 10 - k; place(c);
          if (k) $('.lbl', c.el).style.opacity = 1 - q;
          if (s.from) { const l = link(s.from, s.id); l.prog = ease(v); l.op = 1 - q; }
        });
        $('.count', cards.f0.el).style.setProperty('--b', back(seg(p, .7, .84)));
      } },
    { name: 'Keys', c: 'yellow', frame: ['n-keys', [7500, 2400, 710, 500]], tall: [[7500, 2400, 710, 500]], note: 'n-keys',
      run(p) {
        ['k0', 'k1', 'k2', 'k3'].forEach((id, k) => {
          const s = seg(p, k * .03, .14 + k * .03); reveal(id, s, 0, 30);
          const sp = PAGES.find(q => q.id === id);
          if (sp.from) link(sp.from, id).prog = ease(s);
        });
        const steps = [[0, null, 'k0'], [.22, 'l', 'k1'], [.4, 'j', 'k3'], [.58, 'h', 'k2'], [.76, 'f', 'k2']];
        let a = 0; while (a < steps.length - 1 && p >= steps[a + 1][0]) a++;
        const from = rect(a ? steps[a - 1][2] : 'k0'), to = rect(steps[a][2]), t = ease(seg(p, steps[a][0], steps[a][0] + .08));
        ring.style.left = lerp(from.x, to.x, t) - 8 + 'px'; ring.style.top = lerp(from.y, to.y, t) - 8 + 'px';
        ring.style.width = to.w + 16 + 'px'; ring.style.height = to.h + 16 + 'px';
        ring.style.opacity = p > .1 ? 1 : 0;
        for (const [t0, k] of steps) if (k) keyIf(k, p >= t0 && p < t0 + .12);
        hints.forEach((h, i) => h.style.setProperty('--hs', back(seg(p, .78 + i * .03, .86 + i * .03))));
      } },
    { name: 'Find anything', c: 'blue', frame: ['n-find', 'palette'], tall: ['palette'], note: 'n-find',
      run(p) {
        keyIf('ctrl', p > .04 && p < .16); keyIf('K', p > .04 && p < .16);
        const q = 'whittle'.slice(0, Math.floor(seg(p, .16, .62) * 7.99));
        palette(q, p > .2);
        cards.palette.op = clamp(p * 6); cards.palette.sc = lerp(.96, 1, easeOut(seg(p, 0, .2))); place(cards.palette);
      } },
    { name: 'Private', c: 'green', frame: ['n-private', 'shop'], tall: ['shop'], note: 'n-private',
      run(p) {
        const ads = $$('.ad', cards.shop.el), cookie = $('.cookie', cards.shop.el);
        ads.forEach((ad, k) => {
          const t = ease(seg(p, .18 + k * .14, .42 + k * .14));
          ad.style.height = lerp(k ? 6.2 : 4.6, 0, t) + 'em';
          ad.style.marginBottom = lerp(1, 0, t) + 'em';
          ad.style.opacity = 1 - t;
        });
        const c = ease(seg(p, .52, .8));
        cookie.style.transform = `translateY(${c * 140}%)`;
        cookie.style.opacity = 1 - c;
        $('.blocked', cards.shop.el).textContent = Math.round(seg(p, .15, .8) * 37) + ' blocked';
      } },
    { name: 'Your desktop', c: 'mag', frame: ['n-desk', 'desk'], tall: ['desk'], note: 'n-desk',
      run(p) { theme(p <= .05 ? 0 : p >= .97 ? 4 : seg(p, .05, .97) * 4); } },
    { name: 'One trail', c: 'yellow', frame: 'all', tall: 'all', tilt: 16, caption: true,
      text: 'That was one trail, eleven stops long, and the line still leads back to the start. Trailboard keeps every one of yours like that.' },
    { name: 'Install', c: 'blue', frame: ['install'], tall: ['install'] },
  ];
  const N = STOPS.length;
  cards.install.el.dataset.ch = N - 2; // shown from the overview of everything

  const count = document.createElement('span');
  count.className = 'count'; count.textContent = '5'; count.style.setProperty('--c', 'var(--blue)');
  cards.f0.el.appendChild(count);
  const hints = $$('.lk', cards.k2.el).map((lk, i) => {
    const h = document.createElement('span');
    h.className = 'hint'; h.textContent = 'asd'[i];
    lk.style.position = 'relative'; h.style.left = '0'; h.style.top = '0';
    lk.appendChild(h); return h;
  });

  let mapBox = null;

  // ---------- Camera ----------
  let vw = innerWidth, vh = innerHeight, step = 1, narrow = false;
  function bbox(list) {
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    const add = (x, y, w, h) => { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + w); y1 = Math.max(y1, y + h); };
    if (list === 'all') for (const c of Object.values(cards)) add(c.x, c.y - 40, c.w, c.h + 40);
    else if (typeof list[0] === 'number') add(...list);
    else for (const it of list) typeof it === 'string' ? add(cards[it].x, cards[it].y - (cards[it].spec ? 40 : 0), cards[it].w, cards[it].h + (cards[it].spec ? 40 : 0)) : add(...it);
    return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
  }
  // A view: [centre x, centre y, width of the viewport in world units].
  const views = [];
  function computeViews() {
    narrow = vw / vh < .8;
    root.classList.toggle('narrow', narrow);
    const top = narrow ? 76 : 84, side = narrow ? 16 : Math.max(32, vw * .045);
    for (let i = 0; i < N; i++) {
      const s = STOPS[i], b = bbox(narrow ? s.tall : s.frame);
      // On a phone the note's words move to the bottom sheet; frame above it.
      const bottom = narrow ? (s.note ? vh * .44 : s.caption ? 190 : 24) : s.caption ? 170 : 48;
      let z = Math.min((vw - side * 2) / b.w, (vh - top - bottom) / b.h, narrow ? 1 : 1.15);
      if (s.tilt) z *= 1.04;
      const cy = b.y + b.h / 2 - ((top - bottom) / 2) / z;
      views[i] = [b.x + b.w / 2, cy, vw / z];
    }
  }
  function zoomPath(p0, p1, rho = 1.35) {
    const [ux0, uy0, w0] = p0, [ux1, uy1, w1] = p1, dx = ux1 - ux0, dy = uy1 - uy0, d2 = dx * dx + dy * dy;
    const r2 = rho * rho, r4 = r2 * r2;
    if (d2 < 1e-6) { const S = Math.log(w1 / w0) / rho; return t => [ux0 + t * dx, uy0 + t * dy, w0 * Math.exp(rho * t * S)]; }
    const d1 = Math.sqrt(d2);
    const b0 = (w1 * w1 - w0 * w0 + r4 * d2) / (2 * w0 * r2 * d1), b1 = (w1 * w1 - w0 * w0 - r4 * d2) / (2 * w1 * r2 * d1);
    const R0 = Math.log(Math.sqrt(b0 * b0 + 1) - b0), R1 = Math.log(Math.sqrt(b1 * b1 + 1) - b1), S = (R1 - R0) / rho;
    return t => {
      const s = t * S, c0 = Math.cosh(R0), u = w0 / (r2 * d1) * (c0 * Math.tanh(rho * s + R0) - Math.sinh(R0));
      return [ux0 + u * dx, uy0 + u * dy, w0 * c0 / Math.cosh(rho * s + R0)];
    };
  }
  const paths = [];
  const pathFor = i => paths[i] || (paths[i] = zoomPath(views[i], views[i + 1], [1.3, 1.1, 1.5, 1.6, 1.2, 1.5, 1.3, 1.2, 1.4, 1.6, 1.7][i] || 1.4));

  // ---------- Scroll and the frame loop ----------
  const scroller = $('.scroller');
  let frozen = null, P = 0, shownP = -1, cur = 0, target = 0, flight = null, still = 0, view = null, tilt = 0;
  function layout() {
    vw = innerWidth; vh = innerHeight;
    step = vh * (vw < 720 ? 1.15 : 1.3);
    scroller.style.height = ((N - 1) * step + vh * 1.4) + 'px';
    measure(); offs.clear(); mapBox = null; computeViews(); paths.length = 0; drawSite(); shownP = -1; lastStop = -1;
  }
  const hudStep = $('.hud-step');
  const caption = $('.caption');
  let lastStop = -1;
  const ptOf = i => i === 0 ? 0 : (i + .28) * step;

  function render() {
    const n = N - 1;
    const p = clamp(P, 0, n + .4);
    const i = Math.min(n, Math.floor(p)), f = p - i;
    let v, t;
    if (i >= n || f <= .5) { v = views[i]; t = STOPS[i].tilt || 0; }
    else { const g = ease((f - .5) / .5); v = pathFor(i)(g); t = lerp(STOPS[i].tilt || 0, STOPS[i + 1].tilt || 0, g); }
    if (flight) {
      const ft = clamp((performance.now() - flight.t0) / flight.dur);
      v = flight.path(ease(ft)); t = lerp(flight.tilt0, t, ease(ft));
      if (ft >= 1) flight = null;
    }
    view = v; tilt = t;
    const z = vw / v[2];
    world.style.transform = `translate(${vw / 2}px,${vh / 2}px) rotateX(${t}deg) translate(${-v[0] * z}px,${-v[1] * z}px) scale(${z})`;
    world.style.setProperty('--iz', Math.min(14, 1 / z));
    world.classList.toggle('far', z < .3);

    if (p !== shownP) {
      for (let j = 1; j < N; j++) {
        const lp = j === 0 ? 1 : seg(p, j - .3, j + .42);
        for (const el of notesOf(j)) el.style.setProperty('--p', lp);
        if (STOPS[j].run) STOPS[j].run(lp);
      }
      drawLinks();
      sitePaths.forEach((s, k) => (s.path.style.opacity = seg(p, k + .5, k + 1) * .5));
      shownP = p;
    }
    const active = f > .72 && i < n ? i + 1 : i;
    if (active !== lastStop) {
      lastStop = active;
      hudStep.textContent = `${active + 1}/${N} ${STOPS[active].name}`;
      const st = STOPS[active], note = narrow && st.note && cards[st.note].el;
      if (note) {
        caption.replaceChildren(...[...note.children].map(n => n.cloneNode(true)));
        caption.classList.add('sheet-note');
      } else { caption.textContent = st.text || ''; caption.classList.remove('sheet-note'); }
      caption.classList.toggle('on', !!(st.caption || note));
      $$('.trail-list button').forEach((b, k) => k === active ? b.setAttribute('aria-current', 'step') : b.removeAttribute('aria-current'));
    }
    drawMap();
  }

  function frame(now) {
    const dt = Math.min(64, now - (frame.t || now)); frame.t = now;
    target = frozen ?? scrollY / step;
    const d = target - cur;
    cur = Math.abs(d) < .0005 ? target : cur + d * (1 - Math.exp(-dt / 140));
    const moving = cur !== P || flight;
    if (moving) {
      P = cur; render(); still = 0;
      world.style.willChange = 'transform';
    } else if (++still === 8) world.style.willChange = 'auto'; // re-raster sharp at rest
    requestAnimationFrame(frame);
  }

  function go(i) {
    i = clamp(i, 0, N - 1);
    const from = view ? [...view] : views[0];
    flight = { path: zoomPath(from, views[i], 1.4), t0: performance.now(), dur: 1100, tilt0: tilt };
    cur = target = ptOf(i) / step; P = cur;
    scrollTo({ top: ptOf(i), behavior: 'instant' });
  }

  // ---------- The minimap ----------
  const map = $('.minimap'), mx = map.getContext('2d');
  function drawMap() {
    if (!map.offsetWidth || !view) return;
    const dpr = devicePixelRatio || 1, W = map.clientWidth, H = map.clientHeight;
    if (map.width !== W * dpr) { map.width = W * dpr; map.height = H * dpr; }
    mx.setTransform(dpr, 0, 0, dpr, 0, 0);
    mx.clearRect(0, 0, W, H);
    if (!mapBox) mapBox = bbox('all');
    const s = Math.min((W - 20) / mapBox.w, (H - 20) / mapBox.h);
    const ox = (W - mapBox.w * s) / 2 - mapBox.x * s, oy = (H - mapBox.h * s) / 2 - mapBox.y * s;
    const cs = getComputedStyle(root);
    for (const c of Object.values(cards)) {
      if (c.el.style.visibility === 'hidden') continue;
      mx.globalAlpha = .9 * (+c.el.style.opacity || 1);
      mx.fillStyle = c.spec ? cs.getPropertyValue('--' + c.spec.c) : cs.getPropertyValue('--text3');
      mx.fillRect(ox + (c.x + c.dx) * s, oy + (c.y + c.dy) * s, Math.max(2, c.w * s), Math.max(2, c.h * s));
    }
    mx.globalAlpha = 1;
    const vw2 = view[2], vh2 = view[2] * vh / vw;
    mx.strokeStyle = cs.getPropertyValue('--text'); mx.lineWidth = 1.5;
    mx.strokeRect(ox + (view[0] - vw2 / 2) * s, oy + (view[1] - vh2 / 2) * s, vw2 * s, vh2 * s);
    map._t = { s, ox, oy };
  }
  map.addEventListener('click', e => {
    const { s, ox, oy } = map._t, r = map.getBoundingClientRect();
    const x = (e.clientX - r.left - ox) / s, y = (e.clientY - r.top - oy) / s;
    let best = 0, bd = Infinity;
    views.forEach((v, i) => { if (STOPS[i].frame === 'all') return; const d = Math.hypot(v[0] - x, v[1] - y) / v[2]; if (d < bd) { bd = d; best = i; } });
    go(best);
  });

  // ---------- The trail list (HUD button, Ctrl+K), keys ----------
  setupTrailList(go, STOPS.map(s => [s.name, s.c]));
  addEventListener('keydown', e => {
    if (e.target.closest('input, textarea, [contenteditable]') || e.altKey || e.metaKey || e.ctrlKey) return;
    if (e.key === 'j') go(lastStop + 1);
    else if (e.key === 'k') go(lastStop - 1);
  });

  addEventListener('resize', () => { const keep = P; layout(); scrollTo({ top: keep * step, behavior: 'instant' }); });
  const start = () => {
    layout();
    const at = parseFloat(new URLSearchParams(location.search).get('at'));
    if (!isNaN(at)) { frozen = cur = target = at; } // a still frame, for screenshots
    else if (location.hash === '#install') { scrollTo({ top: ptOf(N - 1), behavior: 'instant' }); cur = target = ptOf(N - 1) / step; }
    P = cur; render();
    root.classList.add('ready');
    requestAnimationFrame(frame);
  };
  (document.fonts ? document.fonts.ready : Promise.resolve()).then(start);
  history.scrollRestoration = 'manual';
  $$('a[href="#install"]').forEach(a => a.addEventListener('click', e => { e.preventDefault(); go(N - 1); }));

  // ---------- Shared with the plain column ----------
  function setupTrailList(jump, items) {
    const btn = $('.hud-panel'), panel = $('#trail'), list = $('.trail-list'), input = $('input', panel);
    list.innerHTML = items.map(([n, c], i) => `<li><button type="button" style="--c:var(--${c === 'pale' ? 'text2' : c})">${n}</button></li>`).join('');
    const buttons = $$('button', list);
    let sel = 0;
    const visible = () => buttons.filter(b => !b.parentElement.hidden);
    const mark = () => { const v = visible(); buttons.forEach(b => b.classList.remove('sel')); if (v[sel]) v[sel].classList.add('sel'); };
    const open = (on = panel.hidden) => {
      panel.hidden = !on; btn.setAttribute('aria-expanded', on);
      if (on) { input.value = ''; filter(); input.focus(); } else btn.focus();
    };
    const filter = () => {
      const q = input.value.trim().toLowerCase();
      buttons.forEach(b => b.parentElement.hidden = !!q && !b.textContent.toLowerCase().includes(q));
      sel = 0; mark();
    };
    buttons.forEach((b, i) => b.addEventListener('click', () => { open(false); jump(i); }));
    btn.addEventListener('click', () => open());
    input.addEventListener('input', filter);
    input.addEventListener('keydown', e => {
      const v = visible();
      if (e.key === 'ArrowDown') { sel = Math.min(v.length - 1, sel + 1); mark(); e.preventDefault(); }
      else if (e.key === 'ArrowUp') { sel = Math.max(0, sel - 1); mark(); e.preventDefault(); }
      else if (e.key === 'Enter' && v[sel]) v[sel].click();
    });
    addEventListener('keydown', e => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); open(); }
      else if (e.key === 'Escape' && !panel.hidden) open(false);
    });
    document.addEventListener('pointerdown', e => { if (!panel.hidden && !panel.contains(e.target) && !btn.contains(e.target)) open(false); });
  }

  function setupCopy() {
    for (const b of document.querySelectorAll('[data-copy]')) {
      b.addEventListener('click', async () => {
        const text = document.getElementById(b.dataset.copy).textContent;
        try { await navigator.clipboard.writeText(text); b.textContent = 'Copied'; }
        catch { getSelection().selectAllChildren(document.getElementById(b.dataset.copy)); b.textContent = 'Selected'; }
        setTimeout(() => (b.textContent = 'Copy'), 2000);
      });
    }
  }
})();

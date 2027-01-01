// The board in 3D. Every movement is something Trailboard does, acted out by
// one set of pages: a tower of tabs bursts onto a board, a link's words lift
// off and a new page unrolls from them, threads remember the way, T tidies,
// S folds, keys press, a search makes pages rise, trackers bounce off, a theme
// sweeps across, and at the end the pages turn over into the app's icon.
//
// The board is the plane z = 0 and z points at the reader; a page is 6 x 4.
// Everything is a pure function of the scroll position P (see site.js), so
// scrolling back plays it backwards. Words are HTML beside the scene.
import * as T from './vendor/three.js';

const W = 6, H = 4, THICK = .09, TAU = Math.PI * 2;

export function start({ root, $, $$, clamp, lerp, ease, easeOut, back, seg, PAGES, THEMES, theme, palette, keyIf, setupTrailList }) {
  const canvas = $('.scene');
  const gl = new T.WebGLRenderer({ canvas, antialias: true, powerPreference: 'high-performance' });
  gl.toneMapping = T.NoToneMapping;
  gl.shadowMap.enabled = true;
  gl.shadowMap.type = T.PCFShadowMap;
  root.classList.add('gl');
  const scene = new T.Scene(), cam = new T.PerspectiveCamera(32, 1, .5, 600);

  // Light: a page lying flat shows its picture's own colours exactly.
  const sunDir = new T.Vector3(-.42, .5, 1).normalize(), AMB = [1.72, 2.0, 2.36]; // shadows lean blue
  const sun = new T.DirectionalLight(0xffffff, 1);
  sun.color.setRGB(...AMB.map(a => (Math.PI - a) / sunDir.z), T.LinearSRGBColorSpace);
  const sky = new T.AmbientLight(0xffffff, 1); sky.color.setRGB(...AMB, T.LinearSRGBColorSpace);
  sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048); sun.shadow.radius = 5; sun.shadow.bias = -.0012; sun.shadow.normalBias = .03;
  scene.add(sky, sun, sun.target);

  let paint = true, fresh = true; // colours to read again; something to draw
  const css = n => getComputedStyle(root).getPropertyValue('--' + n).trim();
  const rnd = (n => () => (n = (n * 16807) % 2147483647) / 2147483647)(20261);

  // ---------- Canvas pictures: labels, keys, the article ----------
  function picture(w, h, draw) {
    const c = document.createElement('canvas'); c.width = w; c.height = h;
    const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; t.anisotropy = 8;
    t.redraw = (...a) => { const x = c.getContext('2d'); x.clearRect(0, 0, w, h); draw(x, ...a); t.needsUpdate = true; };
    return t;
  }
  const box = (x, a, b, w, h, r, fill) => { x.fillStyle = fill; x.beginPath(); x.roundRect(a, b, w, h, r); x.fill(); };
  const SANS = '"Funnel Sans", system-ui, sans-serif', HEAD = '"National Park", system-ui, sans-serif';
  const flatMat = (map, o = {}) => new T.MeshBasicMaterial({ map, transparent: true, depthWrite: false, ...o });
  const quad = new T.PlaneGeometry(1, 1);

  // ---------- A page: a sheet with a front, a back and an edge ----------
  // Built in columns so that it can roll up, and refilled in place when the
  // corner radius (a theme) or the width (the icon) changes.
  const COLS = 56;
  function sheetGeometry() {
    const g = new T.BufferGeometry(), rows = 8, n = COLS * rows + 8;
    for (const [k, s] of [['position', 3], ['normal', 3], ['uv', 2]]) g.setAttribute(k, new T.BufferAttribute(new Float32Array(n * s), s));
    const ix = [], strip = (a, b, flip) => { for (let i = 0; i < COLS - 1; i++) { const q = [a + i, b + i, b + i + 1, a + i, b + i + 1, a + i + 1]; ix.push(...(flip ? q.reverse() : q)); } };
    const R = k => k * COLS;
    strip(R(0), R(1)); const f = ix.length;              // front: top, bottom
    strip(R(2), R(3), true); const b = ix.length;        // back
    strip(R(5), R(4)); strip(R(6), R(7));                // top and bottom edges
    const e = COLS * rows; ix.push(e, e + 1, e + 2, e + 2, e + 1, e + 3, e + 6, e + 5, e + 4, e + 7, e + 5, e + 6);
    g.setIndex(ix); g.addGroup(0, f, 0); g.addGroup(f, b - f, 1); g.addGroup(b, ix.length - b, 2);
    g.shape = '';
    g.fill = (w, h, r) => {
      const key = [w, h, r].map(v => v.toFixed(3)).join(); if (g.shape === key) return; g.shape = key;
      r = Math.max(.001, Math.min(r, h / 2 - .01, w / 2 - .01));
      const P = g.attributes.position, N = g.attributes.normal, U = g.attributes.uv, d = THICK / 2;
      for (let i = 0; i < COLS; i++) {
        const c = 8; let x, a = Math.PI / 2;
        if (i < c) { a = Math.PI - (i / (c - 1)) * Math.PI / 2; x = -w / 2 + r + Math.cos(a) * r; }
        else if (i >= COLS - c) { a = ((COLS - 1 - i) / (c - 1)) * Math.PI / 2; x = w / 2 - r + Math.cos(a) * r; }
        else x = lerp(-w / 2 + r, w / 2 - r, (i - c + 1) / (COLS - c * 2 + 1));
        const y = h / 2 - r + Math.sin(a) * r, u = x / w + .5;
        [[y, d, 0, 0, 1], [-y, d, 0, 0, 1], [y, -d, 0, 0, -1], [-y, -d, 0, 0, -1], [y, d, Math.cos(a), Math.sin(a), 0], [y, -d, Math.cos(a), Math.sin(a), 0], [-y, d, Math.cos(a), -Math.sin(a), 0], [-y, -d, Math.cos(a), -Math.sin(a), 0]].forEach(([yy, z, nx, ny, nz], k) => {
          const v = k * COLS + i; P.setXYZ(v, x, yy, z); N.setXYZ(v, nx, ny, nz); U.setXY(v, k === 2 || k === 3 ? 1 - u : u, yy / h + .5);
        });
      }
      const y = h / 2 - r;
      [-1, 1].forEach((s, k) => [[y, d], [y, -d], [-y, d], [-y, -d]].forEach(([yy, z], j) => { const v = COLS * 8 + k * 4 + j; P.setXYZ(v, s * w / 2, yy, z); N.setXYZ(v, s, 0, 0); }));
      P.needsUpdate = N.needsUpdate = U.needsUpdate = true; g.computeBoundingSphere(); g.boundingSphere.radius *= 1.6;
    };
    return g;
  }
  const sheet = sheetGeometry();
  let sheetW = W, sheetR = .07;
  sheet.fill(W, H, sheetR);
  // uRoll: how much is unrolled (1 flat), the rest wound in a scroll at its end.
  const BEND = `uniform float uRoll, uBend, uWide;
    void bend(inout vec3 p, inout vec3 n) {
      if (uRoll < .999) {
        float s = p.x + uWide * .5, L = uRoll * uWide;
        if (s > L) {
          float a = (s - L) / .42, r = .42 * (1. - .035 * a); vec3 m = vec3(-sin(a), 0., cos(a));
          p = vec3(L - uWide * .5 + r * sin(a), p.y, r * (1. - cos(a))) + m * p.z; n = vec3(m.x * n.z, n.y, m.z * n.z);
        }
      }
      float q = p.x / uWide * 2.; p.z += uBend * q * q; n = normalize(n - vec3(uBend * 4. * q / uWide, 0., 0.) * n.z);
    }\n`;
  function bendable(m, u) {
    m.onBeforeCompile = s => {
      Object.assign(s.uniforms, u);
      s.vertexShader = BEND + s.vertexShader
        .replace('#include <beginnormal_vertex>', '#include <beginnormal_vertex>\nvec3 bp = position; bend(bp, objectNormal);')
        .replace('#include <begin_vertex>', '#include <begin_vertex>\nvec3 bn = normal; bend(transformed, bn);');
    };
    m.customProgramCacheKey = () => 'bend';
    return m;
  }

  const edgeMat = u => bendable(new T.MeshLambertMaterial({ color: '#c9d5e8' }), u);
  const pages = {}, list = [];
  const wait = []; // pictures, loaded a few at a time, the first page first
  const load = () => {
    const c = wait.shift(); if (!c) return;
    const img = new Image();
    img.onload = () => {
      const t = new T.Texture(img); t.colorSpace = T.SRGBColorSpace; t.anisotropy = gl.capabilities.getMaxAnisotropy(); t.needsUpdate = true;
      c.front.map = t; c.front.needsUpdate = true; for (const l of c.words) { l.material.map = t; l.material.needsUpdate = true; } fresh = true; load();
    };
    img.onerror = load; img.src = `assets/pages/${c.spec.pic}.webp`;
  };

  // Where each trail sits once tidied: [pages in order], column, row.
  const TRAILS = [
    { ids: ['a', 'b', 'c', 'd'], at: [0, 0], put: [[0, 0], [1, 0], [2, 0], [2, 1]] },
    { ids: ['r1', 'r2', 'r3', 'r4'], at: [25, 0], put: [[0, 0], [1, 0], [2, 0], [2, 1]] },
    { ids: ['s1', 's2', 's3'], at: [0, -13.6], put: [[0, 0], [1, 0], [1, 1]] },
    { ids: ['k0', 'k1', 'k2', 'k3'], at: [25, -13.6], put: [[0, 0], [1, 0], [0, 1], [1, 1]] },
    { ids: ['f0', 'f1', 'f2', 'f3', 'f4'], at: [0, -27.2], put: [[0, 0], [1, 0], [1, 1], [2, 0], [2, 1]] },
    { ids: ['t0', 't1', 't2', 't3', 't4', 't5'], at: [25, -27.2], put: [[0, 0], [1, 0], [2, 0], [0, 1], [1, 1], [2, 1]] },
  ];
  const ALL = [-3, -34.5, 43, 2.6]; // the whole board, x0 y0 x1 y1
  const first = new Set(['a', 'b', 'c', 'd']);

  // The app's icon: five tiles on a stepped trail. Each trail folds into one.
  const ICON_AT = [20, -16], TILE = 4, STEP = 4.67;
  const ICON = [
    { t: [0], c: '#a9b1d6', d: '#63687d', g: [[16, 16, 64, 10, 5], [16, 34, 64, 46, 8]] },
    { t: [1], c: '#7aa2f7', d: '#536ea8', g: [[18, 22, 60, 12, 6], [18, 44, 44, 10, 5], [18, 62, 52, 10, 5]] },
    { t: [2, 3], c: '#bb9af7', d: '#7f69a8', g: [[18, 20, 24, 24, 12], [50, 24, 30, 8, 4], [18, 58, 60, 9, 4], [18, 72, 44, 9, 4]] },
    { t: [4], c: '#ff9e64', d: '#ad6b44', g: [[16, 16, 28, 28, 7], [52, 16, 28, 28, 7], [16, 52, 28, 28, 7], [52, 52, 28, 28, 7]] },
    { t: [5], c: '#ffd60a', d: '#ad9207', g: [[16, 16, 64, 32, 8], [16, 58, 60, 9, 4], [16, 72, 40, 9, 4]] },
  ].map((s, k) => ({ ...s, x: ICON_AT[0] + [-1, 0, 0, 1, 1][k] * STEP, y: ICON_AT[1] + [1, 1, 0, 0, -1][k] * STEP,
    map: picture(384, 384, x => { box(x, 0, 0, 384, 384, 0, s.c); x.scale(4, 4); for (const g of s.g) box(x, ...g, s.d); x.setTransform(1, 0, 0, 1, 0, 0); }) }));
  ICON.forEach(s => s.map.redraw());

  const paperMap = picture(8, 8, x => box(x, 0, 0, 8, 8, 0, '#e9eff8')); paperMap.redraw(); // a page's back, until it is a tile
  let messN = 0;
  TRAILS.forEach((tr, ti) => tr.ids.forEach((id, k) => {
    const spec = PAGES.find(p => p.id === id), u = { uRoll: { value: 1 }, uBend: { value: 0 }, uWide: { value: W } };
    const tile = ICON.findIndex(s => s.t.includes(ti)), deck = ICON[tile].t.flatMap(t => TRAILS[t].ids);
    const front = bendable(new T.MeshLambertMaterial({ color: '#fff' }), u), rear = bendable(new T.MeshLambertMaterial({ map: paperMap }), u);
    const mesh = new T.Mesh(sheet, [front, rear, edgeMat(u)]), group = new T.Group();
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.customDepthMaterial = bendable(new T.MeshDepthMaterial({ depthPacking: T.RGBADepthPacking, side: T.DoubleSide }), u);
    group.add(mesh); scene.add(group);
    const home = [tr.at[0] + tr.put[k][0] * 7.4, tr.at[1] - tr.put[k][1] * 5.4];
    const c = pages[id] = { id, spec, k, ti, tile, deep: deck.indexOf(id), group, mesh, front, rear, u, home, words: [], n: list.length, s: {} };
    if (!first.has(id)) { // where it was left during the afternoon: anywhere
      let x, y, tries = 0;
      do { x = home[0] + (rnd() - .5) * 15; y = home[1] + (rnd() - .5) * 11; } while (tries++ < 60 && ((x < 22.5 && y > -12.5) || x < -2 || x > 43 || y < -35 || (Math.abs(x - 15) < 6.5 && Math.abs(y + 16.8) < 5)));
      c.mess = { x, y, z: .12 + messN++ * .12, r: (rnd() - .5) * .62 };
    }
    // Its label above: the trail's name on the first page, then the title.
    c.title = picture(768, 72, x => {
      x.font = `600 42px ${SANS}`; x.textBaseline = 'middle';
      box(x, 2, 18, 36, 36, 8, css(spec.c)); x.fillStyle = css('text'); x.fillText(spec.title, 54, 38);
    });
    c.label = new T.Mesh(quad, flatMat(c.title)); c.label.scale.set(5.33, .5, 1); group.add(c.label);
    if (spec.tag) {
      c.tagMap = picture(320, 88, x => {
        x.font = `700 48px ${SANS}`; x.textBaseline = 'middle'; const w = x.measureText(spec.tag).width + 40;
        box(x, 0, 2, w, 84, 14, css(spec.c)); x.fillStyle = css(spec.c === 'yellow' ? 'on-y' : 'on-c'); x.fillText(spec.tag, 20, 46); c.tagW = w / 320;
      });
      c.tag = new T.Mesh(quad.clone().translate(.5, .5, 0), flatMat(c.tagMap)); c.tag.renderOrder = 3; group.add(c.tag);
    }
    list.push(c); wait.push(c);
  }));
  const tower = [...list.filter(c => !first.has(c.id)), pages.a]; // the tabs, page a in front
  tower.forEach((c, i) => { const n = tower.length - 1 - i; c.pile = { x: -1.5 + n * .1, y: -3.4 + n * .34, z: .1 + i * .36, r: (i % 3 - 1) * .012, i }; });

  // ---------- The board ----------
  const wave = { uA: { value: new T.Color() }, uB: { value: new T.Color() }, uDa: { value: new T.Color() }, uDb: { value: new T.Color() }, uRim: { value: new T.Color() }, uWave: { value: new T.Vector3(0, 0, -1) } };
  const ground = new T.MeshLambertMaterial({ color: '#fff' });
  ground.onBeforeCompile = s => {
    Object.assign(s.uniforms, wave);
    s.vertexShader = 'varying vec2 vAt;\n' + s.vertexShader.replace('#include <begin_vertex>', '#include <begin_vertex>\nvAt = (modelMatrix * vec4(position, 1.)).xy;');
    s.fragmentShader = `varying vec2 vAt; uniform vec3 uA, uB, uDa, uDb, uRim, uWave;
      float dots(float gap, float r) { vec2 g = (fract(vAt / gap) - .5) * gap; float a = length(fwidth(vAt)) * .75; return smoothstep(r + a, r - a, length(g)) * (1. - smoothstep(gap * .12, gap * .3, a)); }
      ` + s.fragmentShader.replace('#include <color_fragment>', `
      float far = length(fwidth(vAt)), e = length(vAt - uWave.xy) - uWave.z, inW = smoothstep(.15, -.15, e);
      float d = max(dots(.56, .034), dots(2.8, .1) * smoothstep(.02, .07, far));
      diffuseColor.rgb = mix(mix(uA, uDa, d), mix(uB, uDb, d), inW);
      diffuseColor.rgb = mix(diffuseColor.rgb, uRim, smoothstep(1.1, 0., abs(e)) * step(0., uWave.z) * .85);`);
  };
  const board = new T.Mesh(new T.PlaneGeometry(700, 700), ground); board.receiveShadow = true; scene.add(board);

  // ---------- Threads: a round line along a curve, drawn up to uTo ----------
  const tube = (() => {
    const g = new T.BufferGeometry(), N = 40, M = 7, p = [], ix = [];
    for (let i = 0; i <= N; i++) for (let k = 0; k < M; k++) p.push(i / N, k / M * TAU, 0);
    for (let i = 0; i < N; i++) for (let k = 0; k < M; k++) { const a = i * M + k, b = i * M + (k + 1) % M; ix.push(a, b, a + M, b, b + M, a + M); }
    g.setAttribute('position', new T.BufferAttribute(new Float32Array(p), 3)); g.setIndex(ix); return g;
  })();
  const threads = [];
  function thread(color) {
    const u = { a: { value: new T.Vector3() }, b: { value: new T.Vector3() }, c: { value: new T.Vector3() }, d: { value: new T.Vector3() }, uR: { value: .09 }, uTo: { value: 0 }, uPulse: { value: -1 }, uC: { value: new T.Color() } };
    const m = new T.Mesh(tube, new T.ShaderMaterial({ uniforms: u, side: T.DoubleSide,
      vertexShader: `uniform vec3 a, b, c, d; uniform float uR, uPulse; varying float t; varying vec3 n;
        void main() { t = position.x; float s = 1. - t;
          vec3 p = a*s*s*s + b*3.*s*s*t + c*3.*s*t*t + d*t*t*t, q = normalize((b-a)*s*s + (c-b)*2.*s*t + (d-c)*t*t + vec3(1e-4, 0., 0.));
          vec3 x = normalize(cross(q, abs(q.z) > .95 ? vec3(0.,1.,0.) : vec3(0.,0.,1.))), y = cross(x, q);
          n = x * cos(position.y) + y * sin(position.y);
          float r = uR * (1. + 1.6 * smoothstep(.1, 0., abs(t - uPulse)) * step(0., uPulse));
          gl_Position = projectionMatrix * viewMatrix * vec4(p + n * r, 1.); }`,
      fragmentShader: `uniform vec3 uC; uniform float uTo, uPulse; varying float t; varying vec3 n;
        void main() { if (t > uTo) discard;
          vec3 c = uC * (.72 + .34 * clamp(dot(normalize(n), vec3(-.35, .42, .83)), 0., 1.));
          gl_FragColor = vec4(mix(c, vec3(1.), .8 * smoothstep(.07, 0., abs(t - uPulse)) * step(0., uPulse)), 1.);
          #include <colorspace_fragment>
        }` }));
    m.frustumCulled = false; scene.add(m);
    const t = { m, u, color }; threads.push(t); return t;
  }
  const joins = PAGES.filter(p => p.from).map(p => ({ ...thread(p.c), from: pages[p.from], to: pages[p.id] }));
  const join = (a, b) => joins.find(j => j.from.id === a && j.to.id === b);
  const steps = [0, 1, 2, 3].map(k => thread(ICON[k + 1].c));

  // ---------- The words of a link, lifted off their page ----------
  function lifted(id, n) {
    const c = pages[id], [x, y, w, h] = c.spec.lk[n], g = quad.clone(), uv = g.attributes.uv;
    for (let i = 0; i < 4; i++) uv.setXY(i, x + uv.getX(i) * w, 1 - y - h + uv.getY(i) * h);
    const m = new T.Mesh(new T.BoxGeometry(1, 1, 1), new T.MeshLambertMaterial({ color: '#ffe27a' })), f = new T.Mesh(g, flatMat(null, { depthWrite: true }));
    f.position.z = .52; m.add(f); m.scale.set(w * W + .1, h * H + .07, .07); m.castShadow = true;
    m.position.set((x + w / 2 - .5) * W, (.5 - y - h / 2) * H, 0); c.group.add(m); c.words.push(f);
    return m;
  }
  const word = { b: lifted('a', 0), c: lifted('b', 0), d: lifted('b', 1) };

  // ---------- Solid things: keys, the pointer, the ring ----------
  const rounded = (w, h, r, S = T.Shape) => { const s = new S(), x = w / 2, y = h / 2; s.moveTo(-x + r, -y); s.lineTo(x - r, -y); s.quadraticCurveTo(x, -y, x, -y + r); s.lineTo(x, y - r); s.quadraticCurveTo(x, y, x - r, y); s.lineTo(-x + r, y); s.quadraticCurveTo(-x, y, -x, y - r); s.lineTo(-x, -y + r); s.quadraticCurveTo(-x, -y, -x + r, -y); return s; };
  const keyGeo = {};
  const keys = [];
  function keycap(text, j, x, y, size, wide = 1, name = text) {
    const g = keyGeo[wide] ||= new T.ExtrudeGeometry(rounded(1.5 * wide, 1.5, .28), { depth: .55, bevelEnabled: true, bevelSize: .16, bevelThickness: .22, bevelSegments: 5, curveSegments: 6 });
    const group = new T.Group(), cap = new T.Group(), body = new T.Mesh(g, new T.MeshLambertMaterial());
    const map = picture(256 * wide, 256, (c, on) => { c.fillStyle = on ? '#17264f' : css('text'); c.font = `700 ${text.length > 1 ? 104 : 150}px ${SANS}`; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(text, 128 * wide, 138); });
    const face = new T.Mesh(quad, flatMat(map)); face.scale.set(1.5 * wide, 1.5, 1); face.position.z = .79;
    body.castShadow = body.receiveShadow = true; cap.add(body, face); group.add(cap); group.position.set(x, y, 0); scene.add(group);
    keys.push({ name, j, group, cap, body, map, size, x, y, w: wide, on: 0 });
  }
  keycap('T', 4, 15, -16.8, 2.7);
  keycap('S', 5, .2, -33.4, 1.5);
  ['h', 'j', 'k', 'l'].forEach((k, i) => keycap(k, 6, 23.2 + i * 2.2, -22.7, .95));
  keycap('f', 6, 33.6, -22.7, .95);
  keycap('Ctrl', 7, 4.6, -10.4, 1.3, 1.9, 'ctrl'); keycap('K', 7, 8.6, -10.4, 1.3);

  const arrow = (() => {
    const map = picture(256, 256, x => { x.scale(10.6, 10.6); const p = new Path2D('M4 2.5v17.2l4.6-4.3 3.1 6.9 3.1-1.4-3.1-6.8h6.4z'); x.lineJoin = 'round'; x.lineWidth = 2.6; x.strokeStyle = '#17264f'; x.stroke(p); x.fillStyle = '#fff'; x.fill(p); x.setTransform(1, 0, 0, 1, 0, 0); });
    map.redraw(); const m = new T.Mesh(quad.clone().translate(.335, -.395, 0), new T.MeshBasicMaterial({ map, alphaTest: .5, side: T.DoubleSide })); // its tip is the origin
    m.castShadow = true; scene.add(m); return m;
  })();
  const click = new T.Mesh(new T.RingGeometry(.86, 1, 40), flatMat(null)); scene.add(click);
  const ring = (() => {
    const s = rounded(W + .5, H + .5, .3); s.holes.push(rounded(W + .16, H + .16, .16, T.Path));
    const m = new T.Mesh(new T.ExtrudeGeometry(s, { depth: .1, bevelEnabled: false }), new T.MeshLambertMaterial()); m.castShadow = true; scene.add(m); return m;
  })();
  const hints = pages.k2.spec.lk.map(([x, y, w], i) => {
    const map = picture(96, 96, c => { box(c, 2, 2, 92, 92, 18, '#f6bd16'); c.fillStyle = '#17264f'; c.font = `700 66px ${SANS}`; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('asd'[i], 48, 50); });
    map.redraw(); const m = new T.Mesh(quad, flatMat(map)); m.renderOrder = 4; m.position.set((x + w / 2 - .5) * W - .1, (.5 - y) * H, .4); pages.k2.group.add(m); return m;
  });
  const count = (() => {
    const map = picture(128, 128, c => { c.fillStyle = css('blue'); c.beginPath(); c.arc(64, 64, 62, 0, TAU); c.fill(); c.fillStyle = css('on-c'); c.font = `700 78px ${SANS}`; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('5', 64, 69); });
    const m = new T.Mesh(quad, flatMat(map)); m.renderOrder = 4; m.map = map; scene.add(m); return m;
  })();

  // ---------- The article with ads, and what tries to load with it ----------
  const SHOP = [61, -15], art = new T.Group(), DOME = 5.6; scene.add(art);
  const artGeo = sheetGeometry(); artGeo.fill(6.4, 7.2, .1);
  {
    const u = { uRoll: { value: 1 }, uBend: { value: 0 }, uWide: { value: 6.4 } }, white = bendable(new T.MeshLambertMaterial({ color: '#fff' }), u);
    const m = new T.Mesh(artGeo, [white, white, edgeMat(u)]); m.castShadow = m.receiveShadow = true; art.add(m);
  }
  const block = (w, h, draw, solid) => {
    const map = picture(w * 128, h * 128, draw); map.redraw();
    const m = solid ? new T.Mesh(new T.BoxGeometry(w, h, .14), [0, 1, 2, 3, 4, 5].map(i => new T.MeshLambertMaterial(i === 4 || i === 5 ? { map } : { color: solid }))) : new T.Mesh(new T.PlaneGeometry(w, h), flatMat(map));
    m.castShadow = !!solid; m.h = h; art.add(m); return m;
  };
  const lines = (x, text, y, gap) => { x.font = `400 27px ${SANS}`; x.fillStyle = '#444e66'; text.forEach((t, i) => x.fillText(t, 0, y + i * gap)); };
  const story = [
    block(5.6, .95, x => { x.fillStyle = '#141b30'; x.font = `800 58px ${HEAD}`; x.fillText('A week with a tiling desktop', 0, 78, 716); }),
    block(5.6, .95, x => lines(x, ['Day four, and I have stopped reaching for the mouse. My', 'hands have learnt where each new window lands.'], 40, 42)),
    block(5.6, 2.75, x => { box(x, 0, 6, 716, 240, 10, '#0e4f63'); box(x, 18, 24, 400, 204, 6, '#0b7a8a'); box(x, 436, 24, 262, 94, 6, '#fff'); box(x, 436, 134, 124, 94, 6, '#fff'); box(x, 574, 134, 124, 94, 6, '#fff'); [130, 210, 150, 90, 170].forEach((w, i) => box(x, 44 + (i % 2) * 24, 52 + i * 32, w, 7, 4, '#0e4f63')); lines(x, ['The config is one text file. I change a line, save it, and', 'the desktop has changed before I look up.'], 290, 42); }),
  ];
  const ads = [[.85, 'Ad: 70% off everything'], [1.05, 'Sponsored: one weird trick']].map(([h, t]) => block(5.6, h, x => { box(x, 0, 0, 720, 140, 0, '#ffd2c2'); x.fillStyle = '#a33210'; x.font = `700 40px ${SANS}`; x.textAlign = 'center'; x.textBaseline = 'middle'; x.fillText(t, 358, h * 64); }, '#f0a78f'));
  const cookie = block(5.8, 1.3, x => { box(x, 0, 0, 760, 180, 0, '#1c2540'); x.fillStyle = '#fff'; x.font = `600 34px ${SANS}`; x.fillText('We value your privacy', 34, 60); box(x, 34, 86, 190, 56, 8, '#fff'); x.fillStyle = '#1c2540'; x.font = `700 28px ${SANS}`; x.fillText('Accept all', 62, 124); x.strokeStyle = '#7481a0'; x.lineWidth = 3; x.strokeRect(246, 88, 150, 52); x.fillStyle = '#fff'; x.fillText('Manage', 270, 124); }, '#121a30');
  const blockedMap = picture(864, 72, (x, n) => { x.font = `600 42px ${SANS}`; x.textBaseline = 'middle'; box(x, 2, 18, 36, 36, 8, css('orange')); x.fillStyle = css('text'); x.fillText('A week with a tiling desktop', 54, 38); x.font = `700 42px ${SANS}`; x.fillText(`${n} blocked`, 620, 38); });
  const blocked = new T.Mesh(quad, flatMat(blockedMap)); blocked.scale.set(6.6, .55, 1); blocked.position.set(.1, 3.96, .05); art.add(blocked);
  const HITS = 37, dummy = new T.Object3D();
  const darts = new T.InstancedMesh(new T.BoxGeometry(.46, .46, .46), new T.MeshLambertMaterial(), HITS), rings = new T.InstancedMesh(new T.RingGeometry(.8, 1, 32), flatMat(null, { side: T.DoubleSide, opacity: .8 }), HITS);
  darts.castShadow = true; darts.frustumCulled = rings.frustumCulled = false; scene.add(darts, rings);
  const shots = Array.from({ length: HITS }, (_, i) => {
    const a = -2.5 + 2.7 * ((i * .618) % 1), e = .25 + .85 * rnd(); // from the reader's side
    return { dir: new T.Vector3(Math.cos(a) * Math.cos(e), Math.sin(a) * Math.cos(e), Math.sin(e)), at: .16 + .46 * i / HITS, side: rnd() - .5, spin: rnd() * 9 };
  });
  const dome = new T.Mesh(new T.SphereGeometry(DOME, 48, 32), new T.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: { uC: { value: new T.Color() }, uO: { value: 0 } },
    vertexShader: 'varying vec3 n, v; void main() { vec4 p = modelViewMatrix * vec4(position, 1.); n = normalMatrix * normal; v = -p.xyz; gl_Position = projectionMatrix * p; }',
    fragmentShader: 'uniform vec3 uC; uniform float uO; varying vec3 n, v; void main() { float f = 1. - abs(dot(normalize(n), normalize(v))); gl_FragColor = vec4(uC, (pow(f, 2.6) * .75 + .035) * uO);\n#include <colorspace_fragment>\n}' }));
  scene.add(dome);

  // ---------- The stops ----------
  const pts = (x0, y0, x1, y1, z = 0) => [[x0, y0, 0], [x1, y0, 0], [x0, y1, 0], [x1, y1, 0], [x0, y0, z], [x1, y1, z]];
  const about = (...ids) => ids.flatMap(id => { const [x, y] = pages[id].home; return pts(x - 3, y - 2, x + 3, y + 2.6, .6); });
  const STOPS = [
    { name: 'Browse on a board', c: 'pale', note: 'hero', yaw: -.62, pitch: .36, see: [...pts(-4.5, -5.4, 1.6, -1, 8.4), [-4.5, -1, 8.4], [3.6, 6.2, .1], [-2.4, 6.2, .1]] },
    { name: 'Follow a link', c: 'mag', note: 'n-follow', yaw: -.66, pitch: .44, see: about('a', 'b') },
    { name: 'Leave a trail', c: 'orange', note: 'n-branch', yaw: .5, pitch: .5, see: about('b', 'c', 'd') },
    { name: 'Zoom out', c: 'green', yaw: -.2, pitch: .72, see: pts(-3, -37, 46, 2.6), wide: true, text: 'Zoom out and the whole afternoon is still there: every trail you followed, saved on your disk for tomorrow.' },
    { name: 'Tidy', c: 'orange', note: 'n-tidy', yaw: .24, pitch: .6, see: pts(...ALL) },
    { name: 'Fold', c: 'blue', note: 'n-fold', yaw: -.34, pitch: .66, see: pts(-3, -35, 12.5, -24.6) },
    { name: 'Keys', c: 'yellow', note: 'n-keys', yaw: .22, pitch: .74, see: pts(22, -23.8, 35.6, -10.8, 1) },
    { name: 'Find anything', c: 'blue', note: 'n-find', yaw: -.2, pitch: .86, see: [...pts(-2, -12, 18, -6), [-2, -2, 5.4], [18, -2, 5.4]], low: true },
    { name: 'Private', c: 'green', note: 'n-private', yaw: -.5, pitch: .5, see: pts(SHOP[0] - 5.4, SHOP[1] - 5.4, SHOP[0] + 5.4, SHOP[1] + 5.4, 8.6) },
    { name: 'Your desktop', c: 'mag', note: 'n-desk', yaw: .3, pitch: .9, see: pts(...ALL) },
    { name: 'Install', c: 'blue', note: 'install', yaw: -.4, pitch: .42, see: pts(ICON_AT[0] - 7.2, ICON_AT[1] - 7.2, ICON_AT[0] + 7.2, ICON_AT[1] + 7.2, 1) },
  ];
  const N = STOPS.length, notes = STOPS.map(s => s.note && $(`[data-id="${s.note}"]`));
  const pal = $('.palette');

  // ---------- Camera ----------
  let vw = 1, vh = 1, step = 1, narrow = false, poses = [];
  const v3 = new T.Vector3(), look = new T.Vector3();
  function aim(q, yaw = q.yaw, pitch = q.pitch) {
    look.set(q.x, q.y, q.z);
    cam.position.set(q.x + Math.sin(yaw) * Math.cos(pitch) * q.d, q.y - Math.sin(pitch) * q.d, q.z + Math.cos(yaw) * Math.cos(pitch) * q.d);
    cam.up.set(0, 1, 0); cam.lookAt(look); cam.updateMatrixWorld();
  }
  // The pose from which everything in s.see fills the free part of the screen.
  function fit(s, i) {
    const r = narrow
      ? { l: s.low ? 2 : 14, r: vw - (s.low ? 2 : 14), t: s.low ? vh * .4 : 78, b: i === 0 ? vh * .46 : i === N - 1 ? vh * .3 : s.wide ? vh - 200 : vh * (s.low ? .74 : .56) }
      : s.wide ? { l: vw * .06, r: vw * .94, t: 84, b: vh - 170 } : { l: vw * (i === 0 || i === N - 1 ? .5 : .43), r: vw * .965, t: s.low ? Math.max(390, vh * .42) : 84, b: vh - (i && i < N - 1 ? 84 : 48) };
    const q = { x: 0, y: 0, z: 0, yaw: s.yaw * (narrow ? .7 : 1), pitch: s.pitch, d: 40 }, f = vh / 2 / Math.tan(cam.fov * Math.PI / 360);
    q.x = s.see.reduce((a, p) => a + p[0], 0) / s.see.length; q.y = s.see.reduce((a, p) => a + p[1], 0) / s.see.length;
    for (let n = 0; n < 40; n++) {
      aim(q);
      const on = s.see.map(p => { v3.set(...p).project(cam); return [(v3.x + 1) * vw / 2, (1 - v3.y) * vh / 2]; });
      const x0 = Math.min(...on.map(p => p[0])), x1 = Math.max(...on.map(p => p[0])), y0 = Math.min(...on.map(p => p[1])), y1 = Math.max(...on.map(p => p[1]));
      const ex = ((x0 + x1) - (r.l + r.r)) / 2 * q.d / f * .8, ey = ((y0 + y1) - (r.t + r.b)) / 2 * q.d / f * .8, e = cam.matrixWorld.elements;
      q.x += e[0] * ex - e[4] * ey; q.y += e[1] * ex - e[5] * ey; q.z += e[2] * ex - e[6] * ey;
      q.d *= lerp(1, Math.max((x1 - x0) / (r.r - r.l), (y1 - y0) / (r.b - r.t)), .7);
    }
    return q;
  }
  // Between two poses: back off in the middle of a long move, as the app does.
  function between(a, b) {
    const far = Math.hypot(a.x - b.x, a.y - b.y) / Math.max(a.d, b.d), lift = Math.min(.5, far * .55);
    return t => {
      const q = {}; for (const k of ['x', 'y', 'z', 'yaw', 'pitch']) q[k] = lerp(a[k], b[k], t);
      q.d = Math.exp(lerp(Math.log(a.d), Math.log(b.d), t)) * (1 + lift * Math.sin(Math.PI * t)); return q;
    };
  }

  // ---------- Everything at scroll position P ----------
  const L = (P, j) => seg(P, j - .3, j + .42); // a stop's own progress
  const hop = t => Math.sin(Math.PI * t);
  let opened = 1, themeNow = 0, shownN = -1, wordsSeen = '';
  const QUERY = 'torvalds', FOUND = { d: 0, b: 1, a: 2 };

  function pose(c, P) {
    const s = c.s, i = c.pile?.i ?? 0;
    s.ry = s.rx = s.bend = 0; s.sc = 1; s.roll = 1; s.seen = true; s.sunk = 0;
    // The tower of tabs, page after page landing on it, and its burst.
    if (c.pile) {
      const land = easeOut(seg(opened, i * .03, i * .03 + .28)), b = ease(seg(P, .1 + (tower.length - i) * .009, .5 + (tower.length - i) * .009));
      const to = c.mess || { x: c.home[0], y: c.home[1], z: .05, r: 0 };
      s.x = lerp(c.pile.x, to.x, b); s.y = lerp(c.pile.y, to.y, b); s.z = lerp(c.pile.z + (1 - land) * 26, to.z, b) + hop(b) * (4 + i % 5);
      s.rz = lerp(c.pile.r + (1 - land) * .5, to.r, b); s.ry = hop(b) * (i % 2 ? 1.1 : -1.1); s.rx = hop(b) * .7; s.bend = hop(b) * .9 + (1 - land) * .6; s.seen = land > 0;
    } else { s.x = c.home[0]; s.y = c.home[1]; s.z = .05; s.rz = 0; }
    // A new page unrolls out of the link that opened it.
    if (c.id === 'b' || c.id === 'c' || c.id === 'd') {
      const p = c.id === 'b' ? seg(L(P, 1), .3, .78) : c.id === 'c' ? seg(L(P, 2), .1, .46) : seg(L(P, 2), .36, .72);
      const from = c.id === 'b' ? pages.a : pages.b, w = word[c.id].position, g = easeOut(seg(p, 0, .45));
      s.seen = p > 0; s.roll = Math.max(.001, ease(seg(p, .3, 1)));
      s.x = lerp(from.home[0] + w.x + 2.6, c.home[0], g); s.y = lerp(from.home[1] + w.y, c.home[1], g); s.z = .05 + hop(g) * 1.6 + (1 - g) * .6; s.sc = lerp(.2, 1, g);
    }
    // T: every page finds its trail.
    if (c.mess) {
      const t = ease(seg(L(P, 4), .24 + c.n * .009, .54 + c.n * .009));
      if (t > 0) { s.x = lerp(s.x, c.home[0], t); s.y = lerp(s.y, c.home[1], t); s.z = lerp(s.z, .05, t) + hop(t) * (2 + c.n % 4); s.rz = lerp(s.rz, 0, t); s.rx += hop(t) * .5; s.bend += hop(t) * .5; }
    }
    // S: a trail becomes a stack.
    if (c.ti === 4) {
      const q = ease(seg(L(P, 5), .28 + c.k * .05, .58 + c.k * .05)), f = pages.f0.home;
      s.x = lerp(s.x, f[0] + c.k * .11, q); s.y = lerp(s.y, f[1] - c.k * .11, q); s.z += q * (4 - c.k) * .16 + (c.k ? hop(q) * (1.5 + c.k) : 0); s.rz += hop(q) * (c.k % 2 ? .5 : -.5) * (c.k ? 1 : 0);
      s.fold = c.k ? q : 0;
    }
    // h j k l: the current page comes up to meet you.
    if (c.ti === 3) { const w = held(P)[c.k]; s.z += w * .9; s.rx += w * .1; }
    // Ctrl+K: what matches rises, the rest sinks into the board.
    const p7 = L(P, 7), typed = seg(p7, .14, .6) * QUERY.length, back7 = 1 - ease(seg(P, 7.55, 7.85));
    if (p7 > 0 && back7 > 0) {
      const hit = FOUND[c.id];
      if (hit === undefined) { s.sunk = ease(clamp((typed - 1 - (c.n * 5 % 7) * .8) / 1.2)) * back7; s.z -= s.sunk * (c.ti === 4 ? 1.6 : 1.1) + (c.mess ? s.sunk * .3 : 0); s.sc *= 1 - s.sunk * .12; }
      else { const q = ease(seg(p7, .46 + hit * .06, .76 + hit * .06)) * back7; s.x = lerp(s.x, [1.2, 8, 14.8][hit], q); s.y = lerp(s.y, -4.4, q); s.z += q * 3.4; s.rx += q * .55; }
    }
    // A theme passing under a page rocks it.
    const e = wave.uWave.value; if (e.z > 0) { const q = Math.hypot(s.x - e.x, s.y - e.y) - e.z, r = Math.exp(-q * q / 9); s.z += r * 1.3; s.ry += r * .22; }
    // The end: trails fold into decks and turn over into the icon.
    const g = ease(seg(L(P, 10), .04 + c.deep * .035, .5 + c.deep * .035));
    if (g > 0) {
      const t = ICON[c.tile]; s.x = lerp(s.x, t.x, g); s.y = lerp(s.y, t.y, g); s.z = lerp(s.z, .08 + (7 - c.deep) * .1, g) + hop(g) * (3 + c.deep * .6); s.ry += g * Math.PI; s.rz = lerp(s.rz, 0, g); s.fold = Math.max(s.fold || 0, g);
    } else if (c.ti !== 4) s.fold = 0;
    return s;
  }
  // How much each of the four Keys pages is the current one.
  const MOVES = [[0, null, 0], [.3, 'l', 1], [.44, 'j', 3], [.58, 'h', 2], [.74, 'f', 2]];
  function held(P) {
    const p = L(P, 6), w = [0, 0, 0, 0], on = ease(seg(p, .14, .26)) * (1 - ease(seg(P, 6.55, 6.75)));
    let a = 0; while (a < MOVES.length - 1 && p >= MOVES[a + 1][0]) a++;
    const t = ease(seg(p, MOVES[a][0], MOVES[a][0] + .09));
    w[MOVES[Math.max(0, a - 1)][2]] += (1 - t) * on; w[MOVES[a][2]] += t * on; return w;
  }

  function colours() {
    paint = false;
    for (const c of list) { c.title.redraw(); c.tagMap?.redraw(); if (c.tag) c.tagSize = [320 / 88, 1]; }
    for (const t of threads) t.u.uC.value.set(t.color[0] === '#' ? t.color : css(t.color));
    for (const k of keys) { k.map.redraw(k.lit); k.body.material.color.set(k.lit ? '#f6bd16' : css('key')); }
    count.map.redraw(); blockedMap.redraw(shownN = Math.max(0, shownN));
    ring.material.color.set(css('yellow')); click.material.color.set(css('orange')); darts.material.color.set(css('orange')); rings.material.color.set(css('blue')); dome.material.uniforms.uC.value.set(css('blue'));
  }
  const SITE = { board: css('board'), dot: css('dot'), blue: css('blue') }, look0 = n => n % 5 ? THEMES[n % 5 - 1] : SITE;

  function draw(q, P) {
    // The theme sweeps over the board; the page's own colours follow it.
    const p9 = L(P, 9), w = seg(p9, .2, .97) * 5, n = Math.min(4, Math.floor(w)), wf = w >= 5 ? 1 : w - n, far = ease(clamp(wf / .8));
    const sweep = p9 > .2 && p9 < .97, A = sweep ? look0(n) : SITE, B = sweep ? look0(n + 1) : SITE;
    wave.uA.value.set(A.board); wave.uDa.value.set(A.dot); wave.uB.value.set(B.board); wave.uDb.value.set(B.dot); wave.uRim.value.set(B.blue); // from the words' side of the board
    wave.uWave.value.set(-14, -16, sweep && wf > 0 ? far * 95 : -9);
    const th = sweep ? (far > .22 ? (n + 1) % 5 : n) : 0;
    if (th !== themeNow) { theme(themeNow = th); paint = true; }
    if (paint) colours();

    const g10 = ease(seg(L(P, 10), .14, .6)), r = sweep ? (look0(far > .22 ? n + 1 : n).r ?? 6) / 90 : .07;
    sheetR += (lerp(r, 1, g10) - sheetR) * (frozen === null ? .2 : 1); if (Math.abs(lerp(r, 1, g10) - sheetR) > .004) fresh = true;
    sheetW = lerp(W, TILE, g10); sheet.fill(sheetW, H, sheetR);

    for (const c of list) {
      const s = pose(c, P); c.group.visible = s.seen; if (!s.seen) continue;
      c.group.position.set(s.x, s.y, s.z); c.group.rotation.set(s.rx, s.ry, s.rz); c.group.scale.setScalar(s.sc);
      c.u.uRoll.value = s.roll; c.u.uBend.value = s.bend; c.u.uWide.value = sheetW;
      c.rear.map = g10 > 0 ? ICON[c.tile].map : paperMap;
      c.group.updateMatrixWorld();
      const away = (c.pile && c.ti ? seg(P, .5, .7) : 1) * (1 - seg(q.d, 46, 60)) * (1 - (s.fold || 0)) * clamp(s.roll * 3 - 1.6) * (1 - s.sunk), big = clamp(q.d / 26, 1, 2.7);
      const tagW = c.tag ? c.tagW * 1.75 * big : 0;
      c.label.material.opacity = away; c.label.visible = away > .01; c.label.position.set(-W / 2 + 2.67 + (c.tag ? tagW + .12 : 0), H / 2 + .36, .02);
      if (c.tag) { const o = (1 - s.sunk) * (1 - g10); c.tag.material.opacity = o; c.tag.visible = o > .01; c.tag.scale.set(1.75 * big, .48 * big, 1); c.tag.position.set(-W / 2, H / 2 + .12, .04); }
    }

    // Links lift, and threads run from them (or from edge to edge).
    const rise = { b: seg(L(P, 1), .2, .36), c: seg(L(P, 2), 0, .14), d: seg(L(P, 2), .26, .4) };
    for (const k in word) { const m = word[k], o = ease(rise[k]), on = o > 0 && g10 < .01; m.visible = on; m.position.z = THICK / 2 + lerp(-.02, .05, o) + hop(Math.min(1, rise[k])) * .55 + o * .16; }
    const fat = Math.max(.075, q.d * .0017);
    for (const j of joins) {
      const a = j.from.s, b = j.to.s, u = j.u, k = j.to.id, w0 = word[k], fresh0 = !!w0;
      let to = fresh0 ? (k === 'b' ? seg(L(P, 1), .3, .62) : k === 'c' ? seg(L(P, 2), .1, .36) : seg(L(P, 2), .36, .62)) : j.to.ti === 0 ? 1 : seg(P, .5, .66);
      to *= (1 - Math.max(a.sunk, b.sunk)) * (1 - (b.fold || 0)) * (1 - seg(g10, 0, .15)) * (1 - (fresh0 ? ease(seg(L(P, 7), .4, .6)) * (1 - ease(seg(P, 7.6, 7.85))) : 0));
      j.m.visible = to > .001 && a.seen && b.seen; if (!j.m.visible) continue;
      u.uTo.value = to; u.uR.value = fat;
      const down = !fresh0 && Math.abs(j.to.home[0] - j.from.home[0]) < 1;
      const A1 = fresh0 ? [w0.position.x + w0.scale.x / 2, w0.position.y, w0.position.z] : down ? [-1.6, -H / 2, 0] : [W / 2, .9, 0], B1 = down ? [-1.6, H / 2, 0] : [-W / 2, .9, 0];
      u.a.value.set(...A1).applyMatrix4(j.from.group.matrixWorld); u.d.value.set(...B1).applyMatrix4(j.to.group.matrixWorld);
      const m = Math.max(.9, u.a.value.distanceTo(u.d.value) * .42);
      u.b.value.set(...(down ? [A1[0], A1[1] - m, .25] : [A1[0] + m, A1[1], A1[2] + .5])).applyMatrix4(j.from.group.matrixWorld); u.c.value.set(...(down ? [B1[0], B1[1] + m, .25] : [B1[0] - m, B1[1], .5])).applyMatrix4(j.to.group.matrixWorld);
      // The way back: a light runs from the last page to the first.
      const home = seg(L(P, 2), .72, 1); u.uPulse.value = home > 0 && home < 1 && (k === 'd' || k === 'b') ? 1 - (k === 'd' ? seg(home, 0, .5) : seg(home, .5, 1)) : -1; if (u.uPulse.value === 1 || u.uPulse.value === 0) u.uPulse.value = -1;
    }
    steps.forEach((t, k) => {
      const o = ease(seg(L(P, 10), .5 + k * .07, .62 + k * .07)), a = ICON[k], b = ICON[k + 1]; t.m.visible = o > 0; t.u.uTo.value = o; t.u.uR.value = .46;
      t.u.a.value.set(a.x, a.y, .22); t.u.d.value.set(b.x, b.y, .22); t.u.b.value.copy(t.u.a.value).lerp(t.u.d.value, .33); t.u.c.value.copy(t.u.a.value).lerp(t.u.d.value, .66);
    });

    // The pointer presses the first link.
    const p1 = L(P, 1), m = ease(seg(p1, 0, .2)), press = hop(seg(p1, .18, .28)), lw = word.b.position, ax = pages.a.home[0], ay = pages.a.home[1];
    arrow.visible = p1 > 0 && p1 < .7; arrow.scale.setScalar(1.7 * (1 - seg(p1, .6, .7)) + .001); arrow.rotation.set(-.2, -.2, 0);
    arrow.position.set(lerp(ax + 4.6, ax + lw.x + .1, m), lerp(ay - 3, ay + lw.y - .02, m), lerp(2.4, .75, m) - press * .45);
    const cl = seg(p1, .22, .42); click.visible = cl > 0 && cl < 1; click.position.set(ax + lw.x, ay + lw.y, .24); click.scale.setScalar(.15 + cl * 1.1); click.material.opacity = 1 - cl;

    // Keys.
    const p4 = L(P, 4), p5 = L(P, 5), p6 = L(P, 6), p7 = L(P, 7), hit = (p, t, d = .13) => p > t && p < t + d;
    const down = { T: hit(p4, .18), S: hit(p5, .22), ctrl: hit(p7, .05), K: hit(p7, .05) };
    for (const [t, k] of MOVES) if (k) down[k] = hit(p6, t, .11);
    for (const k of keys) {
      const s = back(seg(P, k.j - .45, k.j - .2)) * (1 - ease(seg(P, k.j + .55, k.j + .8))), on = !!down[k.name];
      k.group.visible = s > .01; k.group.scale.setScalar(Math.max(.01, s) * k.size);
      k.on += ((on ? 1 : 0) - k.on) * (frozen === null ? .4 : 1); if (Math.abs(k.on - on) > .01) fresh = true;
      k.cap.position.z = .22 - k.on * .5; if (k.lit !== on) { k.lit = on; keyIf(k.name, on); k.map.redraw(on); k.body.material.color.set(on ? '#f6bd16' : css('key')); }
    }
    const hw = held(P), ht = hw[0] + hw[1] + hw[2] + hw[3]; ring.visible = ht > .01;
    if (ht > .01) { let x = 0, y = 0; [0, 1, 2, 3].forEach(i => { x += pages['k' + i].home[0] * hw[i] / ht; y += pages['k' + i].home[1] * hw[i] / ht; }); ring.position.set(x, y, .05 + .9 * ht); ring.rotation.x = .1 * ht; }
    hints.forEach((h, i) => { const o = back(seg(p6, .78 + i * .04, .88 + i * .04)) * (1 - seg(P, 6.55, 6.7)); h.visible = o > .01; h.scale.setScalar(Math.max(.01, o) * .72); });
    const cs = back(seg(p5, .66, .8)) * (1 - seg(P, 6.9, 7.1)) + back(seg(P, 7.9, 8)) * (1 - seg(g10, 0, .1)); count.visible = cs > .01; count.scale.setScalar(Math.max(.01, cs) * Math.max(1.3, q.d * .03)); count.position.set(pages.f0.home[0] + 3, pages.f0.home[1] + 2, 1.1);

    // The page that is being watched, and its shield.
    const p8 = L(P, 8), up = ease(seg(P, 7.55, 7.95)) * (1 - ease(seg(P, 9.55, 9.8))), shield = ease(seg(p8, .06, .2)) * (1 - seg(P, 8.55, 8.8));
    art.visible = up > .01; darts.visible = rings.visible = dome.visible = P > 7.6 && P < 8.95;
    if (art.visible) {
      art.position.set(SHOP[0], SHOP[1], lerp(-2, 2.9, up)); art.rotation.set(.38, -.16, 0); art.scale.setScalar(Math.max(.01, up));
      const t = [ease(seg(p8, .24, .48)), ease(seg(p8, .38, .62))], y0 = 3.3; let y = y0;
      const put = m => { m.position.set(0, y - m.h / 2, .06); y -= m.h; };
      put(story[0]); const g1 = y; y -= (ads[0].h + .12) * (1 - t[0]); put(story[1]); const g2 = y; y -= (ads[1].h + .12) * (1 - t[1]); put(story[2]);
      [[ads[0], g1, t[0], -1], [ads[1], g2, t[1], 1]].forEach(([a, yy, k, s]) => { a.position.set(s * k * 9, yy - a.h / 2 - .06 - k * k * 2, .13 + hop(k * .8) * 5); a.rotation.set(-k * 2.2, s * k * 2.6, s * k); a.visible = k < .999; a.scale.setScalar(1 - seg(k, .8, 1) * .9); });
      const c = ease(seg(p8, .5, .74)); cookie.position.set(0, -2.8 - c * 3.5, .2 + hop(c * .8) * 2.6); cookie.rotation.set(c * 2.4, 0, c * .5); cookie.visible = c < .999; cookie.scale.setScalar(1 - seg(c, .8, 1) * .9);
    }
    if (dome.visible) {
      dome.position.set(SHOP[0], SHOP[1], 2.9); dome.material.uniforms.uO.value = shield; dome.visible = shield > .01;
      let hits = 0;
      shots.forEach((d, i) => {
        const t = p8 - d.at, z0 = 2.9; if (t > 0) hits++;
        dummy.rotation.set(d.spin + p8 * 14, d.spin * 2 + p8 * 9, 0); dummy.scale.setScalar(t < -.3 ? 0 : 1);
        if (t <= 0) dummy.position.copy(d.dir).multiplyScalar(DOME + .3 - t * 62);
        else { const k = t * 9; dummy.position.copy(d.dir).multiplyScalar(DOME + .3 + 3.4 * Math.min(k, 1.5)); dummy.position.x += d.side * 4 * k; dummy.position.z += 2.2 * k - 3.4 * k * k; }
        dummy.position.x += SHOP[0]; dummy.position.y += SHOP[1]; dummy.position.z += z0;
        if (dummy.position.z < .24) { dummy.position.z = .24; dummy.rotation.set(0, 0, d.spin); }
        dummy.scale.multiplyScalar(1 - seg(P, 8.55, 8.8)); dummy.updateMatrix(); darts.setMatrixAt(i, dummy.matrix);
        const o = seg(t, 0, .1); dummy.position.copy(d.dir).multiplyScalar(DOME + .02); dummy.position.x += SHOP[0]; dummy.position.y += SHOP[1]; dummy.position.z += z0;
        v3.copy(dummy.position).add(d.dir); dummy.lookAt(v3); dummy.scale.setScalar(o > 0 && o < 1 ? hop(o) * .7 + .01 : 0); dummy.updateMatrix(); rings.setMatrixAt(i, dummy.matrix);
      });
      darts.instanceMatrix.needsUpdate = rings.instanceMatrix.needsUpdate = true;
      if (hits !== shownN) blockedMap.redraw(shownN = hits);
    }

    // The palette is on the screen, not on the board, as in the app.
    const open = ease(seg(p7, .06, .16)) * (1 - seg(P, 7.5, 7.62)); pal.style.opacity = open; pal.style.transform = `scale(${lerp(.96, 1, open)})`; pal.style.visibility = open > .01 ? 'visible' : 'hidden';
    if (open > .01) palette(QUERY.slice(0, Math.floor(seg(p7, .14, .6) * 8.99)), true);

    // The light follows the view, with a shadow map no bigger than it needs.
    const sz = Math.min(46, Math.max(9, q.d * .5)), sc = sun.shadow.camera;
    if (Math.abs(sc.right - sz) > .01) { sc.left = sc.bottom = -sz; sc.right = sc.top = sz; sc.near = 1; sc.far = 190; sc.updateProjectionMatrix(); }
    const sx = narrow || STOPS[Math.round(P)]?.wide ? q.x : q.x + sz * .2; sun.target.position.set(sx, q.y + sz * .15, 0); sun.position.copy(sunDir).multiplyScalar(80).add(sun.target.position);

    aim(q, q.yaw + lean.x * .16, clamp(q.pitch + lean.y * .1, .05, 1.05));
    gl.render(scene, cam);
  }

  // ---------- Scroll and the frame loop ----------
  const scroller = $('.scroller'), hud = $('.hud-step'), caption = $('.caption'), stage = $('.stage');
  const lean = { x: 0, y: 0, tx: 0, ty: 0 };
  if (matchMedia('(pointer: fine)').matches) addEventListener('pointermove', e => { lean.tx = e.clientX / innerWidth - .5; lean.ty = e.clientY / innerHeight - .5; }, { passive: true });
  let frozen = null, P = -1, cur = 0, flight = null, view = null, lastStop = -1, ratio = 0, slow = 0;
  const ptOf = i => i === 0 ? 0 : (i + .28) * step;

  function layout() {
    vw = innerWidth; vh = innerHeight; narrow = vw / vh < .8; root.classList.toggle('narrow', narrow);
    step = vh * (vw < 720 ? 1.25 : 1.5); scroller.style.height = (N - 1) * step + vh * 1.4 + 'px';
    ratio ||= Math.min(devicePixelRatio || 1, 2); gl.setPixelRatio(ratio); gl.setSize(vw, vh, false);
    cam.aspect = vw / vh; cam.updateProjectionMatrix();
    poses = STOPS.map(fit); lastStop = -1; fresh = true;
  }

  function render() {
    const p = clamp(P, 0, N - .6), i = Math.min(N - 1, Math.floor(p)), f = p - i;
    let q = i >= N - 1 || f <= .5 ? { ...poses[i] } : between(poses[i], poses[i + 1])(ease((f - .5) / .5));
    if (flight) { const t = clamp((performance.now() - flight.t0) / flight.dur); q = flight.path(ease(t)); if (t >= 1) flight = null; }
    if (opened < 1) q.d *= 1 + .25 * Math.pow(1 - opened, 3);
    view = q; draw(q, p);

    notes.forEach((el, j) => {
      if (!el) return;
      const a = j ? seg(p, j - .32, j + .08) : 1, z = j === N - 1 ? 1 : 1 - seg(p, j + (j ? .55 : .3), j + (j ? .72 : .5));
      el.style.setProperty('--p', Math.min(a, z)); if (!j) el.style.opacity = z;
      el.classList.toggle('here', Math.min(a, z) > .4);
    });
    const active = f > .72 && i < N - 1 ? i + 1 : i, st = STOPS[active];
    map.classList.toggle('gone', active === N - 1);
    stage.classList.toggle('veil', !narrow && !!st.note);
    if (active !== lastStop) {
      lastStop = active; hud.textContent = `${active + 1}/${N} ${st.name}`;
      const note = narrow && active && active < N - 1 && notes[active];
      if (note) caption.replaceChildren(...[...note.children].map(n => n.cloneNode(true))); else caption.textContent = st.text || '';
      caption.classList.toggle('sheet-note', !!note); caption.classList.toggle('on', !!(st.text || note));
      $$('.trail-list button').forEach((b, k) => k === active ? b.setAttribute('aria-current', 'step') : b.removeAttribute('aria-current'));
    }
    drawMap();
  }

  function frame(now) {
    const dt = Math.min(64, now - (frame.t || now)); frame.t = now;
    const target = frozen ?? scrollY / step, d = target - cur;
    cur = Math.abs(d) < .0005 ? target : cur + d * (1 - Math.exp(-dt / 140));
    const k = 1 - Math.exp(-dt / 220); lean.x += (lean.tx - lean.x) * k; lean.y += (lean.ty - lean.y) * k;
    if (Math.abs(lean.tx - lean.x) + Math.abs(lean.ty - lean.y) > .002) fresh = true;
    if (opened < 1) { opened = Math.min(1, opened + dt / 2200); fresh = true; }
    if (cur !== P || flight || fresh) {
      fresh = false; P = cur; render();
      // Too slow for this GPU: draw the scene (never the words) less finely.
      slow = frame.busy ? slow * .94 + (dt > 21 ? 1 : 0) * .06 : slow;
      if (slow > .6 && ratio > .8) { ratio = Math.max(.75, ratio * .8); slow = 0; gl.setPixelRatio(ratio); gl.setSize(vw, vh, false); fresh = true; }
      frame.busy = true;
    } else frame.busy = false;
    requestAnimationFrame(frame);
  }

  function go(i) {
    i = clamp(i, 0, N - 1);
    flight = { path: between(view || poses[0], poses[i]), t0: performance.now(), dur: 1400 };
    cur = ptOf(i) / step; scrollTo({ top: ptOf(i), behavior: 'instant' }); fresh = true;
  }

  // ---------- The minimap: the board from above, and what you can see of it ----------
  const map = $('.minimap'), mx = map.getContext('2d'); let mt = null;
  function drawMap() {
    if (!map.offsetWidth) return;
    const dpr = devicePixelRatio || 1, w = map.clientWidth, h = map.clientHeight;
    if (map.width !== w * dpr) { map.width = w * dpr; map.height = h * dpr; }
    mx.setTransform(dpr, 0, 0, dpr, 0, 0); mx.clearRect(0, 0, w, h);
    const s = Math.min((w - 20) / lerp(50, 74, seg(P, 7.4, 7.7)), (h - 20) / 46), ox = w / 2 - lerp(20, 31, seg(P, 7.4, 7.7)) * s, oy = h / 2 - 16 * s;
    mt = { s, ox, oy };
    for (const c of list) {
      if (!c.s.seen || c.s.sunk > .9) continue;
      mx.save(); mx.translate(ox + c.s.x * s, oy - c.s.y * s); mx.rotate(-c.s.rz); mx.fillStyle = css(TINT[c.ti]); mx.fillRect(-3 * s, -2 * s, 6 * s, 4 * s); mx.restore();
    }
    if (P > 7.5 && P < 9.7) { mx.fillStyle = css('text3'); mx.fillRect(ox + (SHOP[0] - 3) * s, oy - (SHOP[1] + 3) * s, 6 * s, 6 * s); }
    mx.strokeStyle = css('text'); mx.lineWidth = 1.5; mx.beginPath();
    for (const [x, y] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { v3.set(x, y, .5).unproject(cam).sub(cam.position); const k = -cam.position.z / Math.min(-.02, v3.z); mx.lineTo(ox + (cam.position.x + v3.x * k) * s, oy - (cam.position.y + v3.y * k) * s); }
    mx.closePath(); mx.stroke();
  }
  const TINT = ['blue', 'orange', 'green', 'yellow', 'blue', 'mag'];
  const CENTRE = { 1: [3, 0], 2: [13, -4], 9: [20, -16], 5: [8, -30], 6: [29, -16], 8: SHOP };
  map.addEventListener('click', e => {
    const b = map.getBoundingClientRect(), x = (e.clientX - b.left - mt.ox) / mt.s, y = -(e.clientY - b.top - mt.oy) / mt.s;
    go(+Object.entries(CENTRE).sort((p, q) => Math.hypot(p[1][0] - x, p[1][1] - y) - Math.hypot(q[1][0] - x, q[1][1] - y))[0][0]);
  });

  setupTrailList(go, STOPS.map(s => [s.name, s.c]));
  addEventListener('keydown', e => {
    if (e.target.closest?.('input, textarea, [contenteditable]') || e.altKey || e.metaKey || e.ctrlKey) return;
    if (e.key === 'j') go(lastStop + 1); else if (e.key === 'k') go(lastStop - 1);
  });
  addEventListener('resize', () => { const keep = cur; layout(); if (frozen === null) scrollTo({ top: keep * step, behavior: 'instant' }); });
  canvas.addEventListener('webglcontextrestored', () => { paint = fresh = true; });
  // Tabbing to a control brings its stop into view.
  notes[0].addEventListener('focusin', () => { if (lastStop !== 0) go(0); });
  notes[N - 1].addEventListener('focusin', () => { if (lastStop !== N - 1) go(N - 1); });
  history.scrollRestoration = 'manual';
  $$('a[href="#install"]').forEach(a => a.addEventListener('click', e => { e.preventDefault(); go(N - 1); }));

  return Promise.all([document.fonts?.load(`600 42px ${SANS}`), document.fonts?.load(`800 42px ${HEAD}`)]).catch(() => {}).then(() => {
    layout();
    const at = parseFloat(new URLSearchParams(location.search).get('at'));
    if (!isNaN(at)) frozen = cur = at; // a still frame, for screenshots
    else if (location.hash === '#install') { scrollTo({ top: ptOf(N - 1), behavior: 'instant' }); cur = ptOf(N - 1) / step; }
    else if (scrollY < 4) opened = 0; // the tabs pile up, once
    for (let i = 0; i < 4; i++) load();
    root.classList.add('ready'); requestAnimationFrame(frame);
  });
}

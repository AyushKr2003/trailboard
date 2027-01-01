// Takes the page pictures on the board: node tools/capture.mjs [id ...]
// Needs Chromium and Node 22+. Writes site/assets/pages/<id>.webp and prints,
// for each page with `links`, where those links are (fractions of the picture:
// x, y, width, height), for LINKS in site.js.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const W = 'https://en.wikipedia.org/wiki/', H = 'https://wiki.hypr.land/', A = 'https://archlinux.org/';
// size: big cards are 3:2 at 900 px, small ones 3:2 at 720 px.
const PAGES = {
  'linux': { url: W + 'Linux', big: 1, links: ['/wiki/Linux_kernel'] },
  'linux-kernel': { url: W + 'Linux_kernel', big: 1, links: ['/wiki/Linux_distribution', '/wiki/Linus_Torvalds'] },
  'linux-distribution': { url: W + 'Linux_distribution', big: 1 },
  'linus-torvalds': { url: W + 'Linus_Torvalds', big: 1 },
  'hyprland': { url: 'https://hypr.land/', big: 1 },
  'hyprland-wiki': { url: H, big: 1 },
  'hyprland-install': { url: H + 'getting-started/installation/', big: 1 },
  'rust': { url: 'https://www.rust-lang.org/', big: 1 },
  'rust-book': { url: 'https://doc.rust-lang.org/book/', big: 1 },
  'rust-ownership': { url: 'https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html', big: 1 },
  'rust-async': { url: 'https://doc.rust-lang.org/book/ch17-00-async-await.html', big: 1 },
  'wayland': { url: W + 'Wayland_(protocol)' },
  'wayland-site': { url: 'https://wayland.freedesktop.org/' },
  'wayland-book': { url: 'https://wayland-book.com/' },
  'sway': { url: 'https://swaywm.org/' },
  'xwayland': { url: 'https://wayland.freedesktop.org/docs/book/Xwayland.html' },
  'mesa': { url: 'https://www.mesa3d.org/' },
  'arch': { url: A },
  'arch-hyprland': { url: A + 'packages/extra/x86_64/hyprland/' },
  'arch-rust': { url: A + 'packages/extra/x86_64/rust/' },
  'arch-news': { url: A + 'news/' },
  'arch-packages': { url: A + 'packages/' },
  'hypr-config': { url: H + 'configuring/' },
  'hypr-binds': { url: H + 'configuring/core/binds/' },
  'hypr-core': { url: H + 'configuring/core/', links: ['/configuring/', '/'] },
  'hypr-rules': { url: H + 'configuring/core/rules/window-rules/' },
};
const out = path.resolve(import.meta.dirname, '../site/assets/pages');
fs.mkdirSync(out, { recursive: true });
const profile = fs.mkdtempSync(path.join(os.homedir(), '.cache/tb-capture-'));
const sleep = t => new Promise(r => setTimeout(r, t));
const chrome = spawn('chromium', ['--headless=new', '--remote-debugging-port=9355', `--user-data-dir=${profile}`, '--no-first-run', '--hide-scrollbars', 'about:blank'], { stdio: 'ignore' });
const base = 'http://127.0.0.1:9355/json';
for (let i = 0; i < 60; i++) { try { await fetch(base); break; } catch { await sleep(250); } }

async function shoot(id) {
  const { url, big, links } = PAGES[id], w = big ? 900 : 720, h = w * 2 / 3;
  const tab = await (await fetch(`${base}/new?about:blank`, { method: 'PUT' })).json();
  const ws = new WebSocket(tab.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
  let n = 0, status = 0; const wait = {};
  ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id) wait[m.id](m.result ?? m); else if (m.method === 'Network.responseReceived' && m.params.type === 'Document' && !status) status = m.params.response.status; };
  const cmd = (method, params = {}) => new Promise(r => { wait[++n] = r; ws.send(JSON.stringify({ id: n, method, params })); });
  const js = async expression => (await cmd('Runtime.evaluate', { expression, returnByValue: true })).result?.value;
  await cmd('Page.enable'); await cmd('Network.enable');
  await cmd('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: big ? 1.4 : 1.2, mobile: false });
  await cmd('Page.navigate', { url });
  for (let i = 0; i < 40 && await js('document.readyState') !== 'complete'; i++) await sleep(250);
  await sleep(2000);
  // Pictures in view, up to 10 s. Background tabs never load lazy ones.
  await js("document.querySelectorAll('img[loading=lazy]').forEach(m => { m.loading = 'eager'; })");
  for (let i = 0; i < 40 && !await js('[...document.images].every(m => m.complete || m.getBoundingClientRect().top > innerHeight)'); i++) await sleep(250);
  await sleep(500);
  const title = await js('document.title');
  const rects = links && await js(`[...document.querySelectorAll('a[href]')].filter(a => ${JSON.stringify(links)}.some(l => decodeURIComponent(a.pathname) === l)).map(a => [a.textContent.trim().slice(0, 40), ...(r => [r.x / ${w}, r.y / ${h}, r.width / ${w}, r.height / ${h}].map(v => +v.toFixed(4)))(a.getClientRects()[0] || new DOMRect())]).filter(r => r[3] && r[2] > 0 && r[2] < .95 && r[1] < .95)`);
  const shot = await cmd('Page.captureScreenshot', { format: 'webp', quality: 80 });
  fs.writeFileSync(path.join(out, id + '.webp'), Buffer.from(shot.data, 'base64'));
  console.log(status, id, '|', title, rects ? JSON.stringify(rects) : '');
  ws.close(); await fetch(`${base}/close/${tab.id}`);
}
const ids = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(PAGES);
await Promise.all(Array.from({ length: 4 }, async () => { for (let id; (id = ids.shift());) await shoot(id).catch(e => console.log('failed', id, e.message)); }));
chrome.kill(); await sleep(500); fs.rmSync(profile, { recursive: true, force: true });
process.exit(0);

# Trailboard website

This branch holds only the website, <https://ayushkr2003.github.io/trailboard/>.
It shares no history with `master`. Every push here publishes `site/` to
GitHub Pages (`.github/workflows/pages.yml`).

## The idea

**Pages come out of pages.** The site is one board in 3D with one set of 26
pages, and every movement is something the browser does. Nothing is there only
for show: if a new animation isn't a behaviour of the app, leave it out.

| Stop | What the pages do |
|---|---|
| Browse on a board | tabs pile into a tower, which bursts onto the board |
| Follow a link | the link's words lift off and the new page unrolls from them |
| Leave a trail | threads join the pages; a light runs back to the first one |
| Zoom out | the whole afternoon's mess |
| Tidy | the `T` key goes down and every page flies to its trail |
| Fold | a trail becomes a deck |
| Keys | `h j k l f` go down, and the current page comes up |
| Find anything | pages that match rise, the rest sink into the board |
| Private | trackers bounce off a shield; ads are thrown off the page |
| Your desktop | a theme sweeps over the board, with its corner rounding |
| Install | the trails fold, turn over and become the app's icon |

## The look

Words are set straight on the board, web pages are white sheets, and signs
(site bar, captions, install) are dark navy plates. The coloured trails are the
one loud thing; keep the rest quiet.

- **Colour:** ice `#dce7f5`, navy `#17264f`, water `#a9cdf0`, white, and
  the trail colours: red `#d23a14`, blue `#1d5bd6`, yellow `#f6bd16`, plum
  `#a3348c`, teal `#0b7a8a`. All are variables at the top of `site.css`.
- **Type:** National Park (drawn from routed wooden park signs) for headings,
  Funnel Sans for text.
- **Themes:** the theme stop switches whole themes and never blends them, so
  text stays readable.
- **Pages:** the cards show real pages about Linux, Rust, Hyprland, Wayland and
  Arch, as pictures served from here. Wikipedia's are CC BY-SA 4.0; the
  install sign credits every source. The page in the Private stop is our own
  sample, because its ads are made up and must not be put on a real site.
- **Design skill:** `.claude/skills/frontend-design/` is Anthropic's
  [frontend-design](https://github.com/anthropics/skills/tree/main/skills/frontend-design)
  skill (licence beside it). Use it for design changes here.

## How it behaves

- **3D (`space.js`):** three.js, loaded only when WebGL2 runs on a real GPU.
  Everything is a pure function of the scroll position, so scrolling back plays
  it backwards. It draws only when something changes, and lowers the scene's
  resolution (never the text's) on a slow GPU.
- **Words are HTML** beside the scene, so they stay sharp, selectable and
  readable by screen readers.
- **Camera:** each stop lists what it must `see`, with a yaw and a pitch;
  `fit()` finds the distance that fills the free part of the screen.
- **No GPU:** the flat board in `site.js` tells the same story in HTML and SVG.
- **Phones:** the scene is above, and the note's words sit in a sheet below.
- **Reduced motion or no JavaScript:** the same content as a plain column.
- **Keys:** `j` / `k` next and previous stop, `Ctrl+K` the list of stops;
  the minimap (bottom right) jumps to where you click.
- No trackers and no third-party requests. three.js (MIT) and the fonts
  (National Park and Funnel Sans, SIL OFL) are served from here.

## Files

| File | Does |
|---|---|
| `site/index.html` | the content: hero, notes, palette, install card |
| `site/assets/space.js` | the board in 3D: pages, threads, keys, camera, stops |
| `site/assets/site.js` | the pages and themes both boards use, and the flat board |
| `site/assets/vendor/three.js` | three.js r188, cut down to the parts used |
| `site/assets/site.css` | the look, the board mode and the plain column |
| `site/assets/pages/` | pictures of the real pages on the cards |
| `tools/capture.mjs` | takes those pictures again (needs Chromium and Node) |
| `site/assets/fonts/` | National Park and Funnel Sans (Latin), with `OFL.txt` |
| `site/assets/icon.svg` | the app icon, from `share/trailboard.svg` on `master` |

## Working on it

```sh
python3 -m http.server -d site 8765    # http://127.0.0.1:8765/
```

`?at=3.2` opens a still frame at that scroll position (in stops, from 0),
which is handy for screenshots. The stops are the `STOPS` lists in `space.js`
(3D) and `site.js` (flat).

To rebuild `vendor/three.js` (after using another class, or for a new version):
`npm pack three@0.188.0`, unpack it, write an `entry.js` that exports the names
in the vendored file's last line from `./package/build/three.module.js`, and run
`npx esbuild entry.js --bundle --minify --format=esm`. Keep the licence comment
at the top.

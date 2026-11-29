# Trailboard website

This branch holds only the website, <https://ayushkr2003.github.io/trailboard/>.
It shares no history with `master`. Every push here publishes `site/` to
GitHub Pages (`.github/workflows/pages.yml`).

## The idea

The page is a Trailboard board. Scrolling moves a camera along one trail of
cards, and each stop shows one thing the app does by doing it: a link opens
a card beside its page, the board zooms out and tilts, Tidy sorts a mess, a
trail folds into a stack, keys move between cards, Ctrl+K narrows a list, ads
collapse, the theme changes. The last stops zoom out to the whole page, which
was itself one trail, and end on the install command.

- **Camera:** between stops it follows the smooth zoom path from van Wijk and
  Nuij (2003), so long moves pull back on the way. Scroll position is
  smoothed, and scrolling back plays everything backwards.
- **Phones:** the camera frames each demo, and the note's words move to a
  sheet at the bottom.
- **Reduced motion or no JavaScript:** the same content as a plain column.
- **Keys:** `j` / `k` next and previous stop, `Ctrl+K` the list of stops;
  the minimap (bottom right) jumps to where you click.
- No libraries, no trackers, no third-party requests. The fonts (Funnel
  Display and Funnel Sans, SIL OFL) are served from here.

## Files

| File | Does |
|---|---|
| `site/index.html` | the content: hero, notes, palette, install card |
| `site/assets/site.js` | the board: cards, trail lines, camera, stops |
| `site/assets/site.css` | the look, the board mode and the plain column |
| `site/assets/fonts/` | Funnel Display and Funnel Sans (Latin), with `OFL.txt` |
| `site/assets/icon.svg` | the app icon, from `share/trailboard.svg` on `master` |

## Working on it

```sh
python3 -m http.server -d site 8765    # http://127.0.0.1:8765/
```

`?at=3.2` opens a still frame at that scroll position (in stops, from 0),
which is handy for screenshots. The stops are the `STOPS` list in
`site.js`. Each has a `frame` (cards or a rectangle the camera fits), a
`tall` frame for phones, and a `run(p)` that draws its animation for local
progress `p` from 0 to 1.

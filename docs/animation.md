# Animation, shared pond, and website embeds

Stage 4 exports two modes from saved snapshots: a LeetCode betta alone or a
GitHub koi and LeetCode betta in one pond. Rendering is offline. The existing
portrait and original GitHub koi commands remain available.

## Generate the betta

Collect a LeetCode profile as described in the [data guide](leetcode.md), then:

```sh
cargo run --release --locked -- animate-betta target/leetcode.json --output-dir target/animated-betta
```

For an offline synthetic example, use the committed fixture:

```sh
cargo run --release --locked -- animate-betta tests/fixtures/leetcode/betta-snapshot.json --output-dir target/animated-betta
```

![Synthetic animated male Halfmoon betta](animation/betta.gif)

## Generate the shared pond

First collect a GitHub snapshot with the authenticated GitHub CLI and a LeetCode
snapshot; the two usernames can be different. Pass the GitHub snapshot first:

```sh
cargo run --release --locked -- collect YOUR_GITHUB_USERNAME --output target/github.json
cargo run --release --locked -- collect-leetcode YOUR_LEETCODE_USERNAME --output target/leetcode.json
cargo run --release --locked -- animate-pond target/github.json target/leetcode.json --output-dir target/animated-pond
```

The koi's growth, coat, and chosen behavior still come from its GitHub snapshot.
The betta's size, difficulty palette, and topic marbling come from LeetCode.
Each fish has its own swimming space. The betta follows an eight-second
exploration route through the edges and interior, with broad glides and gradual
speed changes. Distance-based timing keeps it from darting between control
points, and it eases down for bends instead of repeatedly stopping. Its head
follows the route's tangent; the body bends smoothly into both left and right
turns, with independent fin motion continuing during the slowdowns. The route
closes seamlessly without mirroring the fish or forcing it around a fixed
circle. The GitHub koi retains its independently selected behavior, retimed to
the eight-second scene loop.

This synthetic example has a juvenile GitHub koi because the inherited fixture
contains few contributions; a mature GitHub profile produces a larger koi:

![Synthetic shared pond with independently sized fish](animation/pond.gif)

## Output files

| File                                | Purpose                                                            |
| ----------------------------------- | ------------------------------------------------------------------ |
| `betta.gif` or `pond.gif`           | Portable 512-square, 120-frame, eight-second looping GIF           |
| `betta.png` / `pond.png` and `.svg` | Fully spread still presentation pose                               |
| `fin-detail.gif`                    | Fixed-camera betta loop for inspecting independent fin motion      |
| `sprites.png`                       | Full-color atlas: five flare states, each with 120 native frames   |
| `widget.js`                         | Local interaction and animation controller                         |
| `embed.html`                        | Standalone interactive website widget                              |
| `preview.html`                      | The same widget for previewing locally                             |
| `animation.json`                    | Mode, source observation dates, activity, frame rate, atlas layout |

GIFs use deterministic per-frame median-cut palettes with at most 255 opaque
colors plus transparency. This approximates colors for GIF export only; the PNG,
SVG, and website atlas keep full color. The original exact-color GitHub koi
encoder is unchanged. GIFs swim in a relaxed pose; hover flaring is a website
feature, not a GIF feature.

The tail membrane sweeps behind the body; dorsal and anal fin tips ripple with
separate phase delays, the ventral fins trail, and the pectoral fin beats
faster. Each deformation is anchored at its root, so the fins flex rather than
moving as a single rigid silhouette. The website includes a “Fin motion
close-up” link to `fin-detail.gif`, which holds the camera and travel direction
fixed.

![Fixed-camera close-up of independent fin movement](animation/fin-detail.gif)

The marbling includes ivory, crimson, indigo, tangerine, and gold, with softer
fin shading. Difficulty influences the base color balance and topics shape
coherent patches; the warm accents do not invent extra activity metrics.

The sprite atlas is 5120 by 7680 pixels and can be several megabytes. It is
loaded once by the widget; interaction never calls LeetCode or GitHub. A bundle
is generated in memory before writes begin, and each output file uses a sibling
temporary replacement. The whole directory is not an atomic transaction if a
later filesystem write fails.

## Preview and embed on a website

Serve the complete generated folder over HTTP. For local testing:

```sh
python3 -m http.server 8000 --directory target/animated-betta
```

Open `http://localhost:8000/preview.html`. For deployment, copy every file from
the generated folder to your static website, for example under `/fish/`. Embed
it in a portfolio using an iframe:

```html
<iframe
  src="/fish/embed.html"
  title="My LeetCode Halfmoon betta"
  width="560"
  height="820"
  style="width: 100%; max-width: 560px; border: 0"
  loading="lazy"
></iframe>
```

The iframe supports multiple independently generated fish widgets on one page.
The bundle has no third-party scripts, tracking, API credentials, or runtime
backend. Keep relative asset paths intact. The JavaScript source must be allowed
by your site's content policy. Direct `file://` previews may use bounding-box
hover fallback when browser canvas security prevents pixel hit testing; HTTP
embeds use actual betta pixels. In pond mode the koi's lane does not trigger the
betta's flare.

- Hover the betta: open the fins, tail, and gill covers across five rendered
  states.
- Leave it: ease back to normal swimming.
- Focus the fish with Tab: flare; move focus away to relax.
- Tap on touch devices: flare briefly, then relax automatically.
- Pause swimming: stop the loop while retaining the ability to inspect a flare.
- Reduced-motion preference: stop swimming and apply flare changes immediately.
- Hidden tabs: stop scheduling animation; resume without a large frame jump.

The still-pose link and no-script text remain available when animation is not
supported. GIFs embedded in a README do not inherit the website's pause button
or reduced-motion handling; use the PNG if you want a motion-free README.

## Activity semantics

Recent accepted submissions within the snapshot's last seven UTC days, or
positive calendar activity in a complete seven-day calendar window, produce a
more energetic fin beat. A complete available calendar window with no activity
produces quiet swimming. Missing activity or an incomplete window across New
Year uses neutral swimming. An empty limited recent-accepts list alone does not
prove inactivity. Calendar attempts remain distinct from unique solved problems,
and endpoint streak values are not reinterpreted as current daily streaks.

## Verification

Verified November 25, 2026, on Apple Silicon macOS with Rust 1.88 and headless
Chrome:

- All 136 Rust tests passed in the release profile, including twelve new motion
  and animation-export tests. Formatting, Clippy with warnings denied, release
  build, and API documentation with warnings denied passed.
- Rust tests cover loop closure, bounds at every flare level, activity fallback,
  atlas layout, escaped widget text, safe lane separation, command usage,
  complete output bundles, GIF frame counts and timing, and preserving existing
  output when an invalid snapshot is supplied.
- Browser tests exercise swimming, pixel hover, pointer leave, keyboard focus,
  pause/resume, reduced motion, and a brief touch flare that returns to idle.
- The initial four-second version was decoded across all 60 frames and verified
  to loop indefinitely. Both atlases decoded successfully.
- The generated betta and pond website previews were visually inspected.

To reproduce the browser tests after generating both synthetic bundles:

```sh
cargo build --release --locked
cargo run --release --locked -- animate-betta tests/fixtures/leetcode/betta-snapshot.json --output-dir target/animated-betta
cargo run --release --locked -- animate-pond tests/fixtures/account-with-history.json tests/fixtures/leetcode/betta-snapshot.json --output-dir target/animated-pond
npm ci
npx playwright install chromium
npm run test:widget
```

For an installed browser, set `LTKOI_BROWSER` to its executable path instead of
installing Chromium. The CI widget job generates both bundles from fixtures and
runs these browser checks without account access.

The [setup guide](getting-started.md) covers the published Action, daily
refresh, and release installation. Static website hosting remains under the
user's control.

Exploration revision verified December 1, 2026: all 141 Rust tests passed,
including route coverage, heading, slowdowns, signed body curvature, fin bounds,
and the rendered head's alignment through turns. Browser controls and both
120-frame, eight-second loops were also verified. Atlas metadata is embedded in
the widget so playback follows the exported loop length and grid dimensions.

## Occasional flaring

The exploring betta briefly opens its fins and gill covers on its own. GIFs
include one smooth display in each eight-second loop. The website starts its
first display after five seconds, then varies the interval between displays (11,
17, and 13 seconds). Swimming and fin motion continue during the display.
Automatic displays stop while paused, hidden, or using reduced motion.

For a website using the exported widget, call `window.LTKoi.flare()` for a brief
display, or `window.LTKoi.flare(2000)` for a two-second display. Call
`window.LTKoi.setAutoFlare(false)` to disable spontaneous displays and pass
`true` to restore them. Hover, keyboard focus, and touch still work
independently. These calls run inside the widget window; an iframe host must use
its same-origin content window. Rust callers can use `betta_flare(frame)` with
`betta_pose`.

Validated December 2, 2026: all 142 Rust tests pass, including the automatic
flare envelope and its seamless return to rest. Both website modes exercise
spontaneous flaring, the public flare function, and existing interaction
controls.

Swimming refinement, December 2, 2026: the route now reaches farther across the
pond, with distance-based pacing and gentler turns. Tail effort increases during
stronger strokes and settles during glides. Occasional flaring remains enabled.

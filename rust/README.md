# PanHandler core, in Rust

The measurement, calibration and SolidCraft-export logic from `src/utils/` as a Rust
workspace. Three crates:

| Crate | What it is |
|---|---|
| `panhandler-core` | The logic. No I/O, no UI. 19 unit tests. |
| `panhandler-cli` | `panhandler build`, `panhandler fit`, `panhandler coins`. |
| `panhandler-wasm` | The same core for the browser; what `web/` loads. |

The TypeScript in `src/utils/` remains the app's implementation. These crates are the
portable copy: same algorithms, same numbers, verified against the same fixtures.

## Build

```bash
cargo test                      # 19 tests: coin fit, geometry, DXF/SVG/script output
cargo build --release
./target/release/panhandler coins quarter
```

WebAssembly (the web app loads `web/wasm/panhandler_bg.wasm`):

```bash
cargo build -p panhandler-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir ../web/wasm --out-name panhandler \
  target/wasm32-unknown-unknown/release/panhandler_wasm.wasm
```

`wasm-bindgen-cli` must match the `wasm-bindgen` version in `Cargo.lock`.

## Commands

```bash
# Session JSON -> <name>.dxf, <name>-trace.svg, <name>.solidcraft.json
panhandler build session.json -o out/ --thickness 3 --photo shot.jpg

# Find a coin's edge and print the scale it implies
panhandler fit shot.png --at 620,430 --coin Quarter

# The coin table (658 coins)
panhandler coins japan
```

The generated script runs in SolidCraft:

```bash
solidcraft-cli run out/Coin_Plate.solidcraft.json --save Coin_Plate.sc
```

`coin_d` is a user parameter. Change it to another coin's diameter and the part rescales
about the traced coin centre; the extrusion thickness is untouched.

## What is verified

- **Coin fit** — synthetic coin, 360 rays, sub-pixel parabolic peak refinement. Centre
  within 0.1 px, radius within 0.1 % on a hard edge.
- **Scale** — a quarter traced at 190 px gives 24.26 mm and 7.8318 px/mm exactly.
- **Geometry** — a 60 × 40 mm plate with an 8 mm hole extrudes to 6596.81 mm³ in
  SolidCraft, matching π arithmetic to five decimals.
- **Parametrics** — `coin_d` 24.26 → 30.61 mm grows the part 60 → 75.705 mm wide at the
  same 3 mm thickness.
- **DXF** — `$INSUNITS = 4`; labels ride in 999 comments because SolidCraft explodes TEXT
  entities into glyph curves.

## The web app (panhandler.app)

`web/` is a static page deployed to Cloudflare Pages. It loads the same wasm, so the
browser and the CLI agree by construction.

```bash
cd web
npx wrangler pages deploy . --project-name panhandler --branch main
```

Live: <https://panhandler.app> · <https://www.panhandler.app> · <https://panhandler.pages.dev>

Pages project `panhandler` (account `d07fa44edc565e1d301df3c287991f93`), zone
`panhandler.app` (`a5a67adff7a574106c748552b823cc8a`). DNS is two proxied CNAMEs to
`panhandler.pages.dev` (apex and `www`). The wrangler OAuth token on this Mac has no
`dns_records` scope — create DNS through Composio
(`composio execute CLOUDFLARE_CREATE_DNS_RECORD -d '{"zone_identifier":"…", …}'`), not
`wrangler` or the REST API.

`web/_headers` must keep `application/wasm` on `*.wasm` only: a `/*` rule in that folder
also served the JS module as wasm and the app failed to import.

## What the web app is

`web/` is the app, not a demo: quote screen → photo → calibrate (tap the coin) → measure →
share or export to SolidCraft. Five tools, the same ones the iOS app has:

| Tool | Gesture | Reading |
|---|---|---|
| Distance | two taps | `49.5 mm` |
| Angle | three taps | `45.0°` |
| Circle | drag from centre | `⌀ 24 mm` |
| Rectangle | drag a corner to corner | `63.5 mm × 47.5 mm` |
| Freehand | trace a path, closed by returning | `124.5 mm (A: 12.3 cm²)` |

Values, units and colours come from `panhandler-core` (`format.rs`, `measure.rs`), so the
browser and the CLI print identical strings. Tapping a label renames it and offers a depth,
which turns the area into a volume; the `mm`/`in` chip re-reads everything in imperial.

### Deploying

```bash
cd web && ./deploy.sh
```

`deploy.sh` stamps `?v=<hash>` onto `app.js` and the wasm URL. Both are required: Pages serves
HTML with `must-revalidate`, but a browser that already holds `/wasm/panhandler_bg.wasm`
will keep using it, and the glue then calls exports the cached binary does not have
(`wasm.read_session_json is not a function`). The stamp changes whenever any of the app files
or the wasm changes.

## Look and feel, ported

The web app now wears the app's clothes, not a generic web skin:

| Ported | From |
|---|---|
| 7 session colour themes (crosshair / bubble / shutter) | `CameraScreen.COLOR_PAIRS` → `theme.rs` |
| Crosshair, centre reticle, level bubble, guidance copy | `CameraScreen` |
| Shutter with glow ring, library + coin buttons | `CameraScreen` |
| Reference circle with breathing glow, coin name/diameter, LOCK IN | `CoinCalibration` |
| Translucent mode pill, icon-over-label, active tool lit in its colour | `DimensionOverlay` mode row |
| Box · Circle · Angle · Free (the app's four, not five) | `DimensionOverlay` |
| Alignment snap (20 px minimum, 8° cone) | `snapCursorToAlignment` → `snap.rs` |
| Polygon auto-detect from 4+ connected lines (30 px tolerance) | `detectAndMergePolygon` → `snap.rs` |
| Label editor with depth → volume | `LabelModal` |
| Spring screen transitions, label pop-in, sheet slide-up | Reanimated timing in the app |

42 Rust tests cover the engine, including snapping and polygon closure.

### The deploy trap that cost the most time

Cloudflare Pages serves each file from the **newest deployment**, so a cached
`/wasm/panhandler.js` from an older deploy can pair with a newer `app.js` — the glue then
calls exports the cached module lacks (`m.snap_json is not a function`). `deploy.sh` stamps
`?v=<hash>` onto `app.js`, the glue and the wasm binary, and the hash covers all four files,
so the three can never disagree.

## Gestures and the level

Both were missing from the first web build. They are now ported:

- **`level.rs`** — `read_level(beta, gamma)` reproduces `CameraScreen`'s DeviceMotion
  handler: horizontal when both angles are under 45°, tilt as `√(β²+γ²)` or `|β−90|`, the
  bubble offset `-(γ/15)·48` and `(β/15)·48` clamped to a 48 pt circle, glow within 15 pt of
  centre, and the app's nudge strings ("Tilt backward", "Tilt left", …).
- **`transform.rs`** — `Transform` with pinch (scale clamped 1–35), pan and rotate, and
  `to_image`/`to_screen` inverses so a tap lands correctly after a pinch.

The web build attaches the motion listener immediately (desktop and Android need no
permission) and raises the iOS 13 prompt on the first tap. With no sensor, dragging the
bubble feeds the same `read_level` so one code path decides.

### Three gesture bugs worth remembering

1. **`setPointerCapture` on the first finger retargets the second** — the pinch never saw
   two pointers. Track on the canvas instead.
2. **A pan handler eats the first move of a pinch**, because finger one moves before finger
   two's `pointerdown` is processed. Hold the pan back until a second finger is ruled out.
3. **`singleFingerPan: true` made every touch a pan**, so the tap-to-fit coin handler never
   fired. A short press is a tap even on a surface that also pans.

## Live camera, auto-capture and every calibration mode

- **Live preview** — `getUserMedia` with `facingMode: environment`, the shutter grabs the
  current frame, and the file pickers remain for desktop.
- **Auto-capture** (`level.rs`) — `align()` gives the app's three-step read (`good` within
  6 pt and 1.5°, `warning` within 12 pt and 5°), `is_stable()` needs three samples with
  angle spread ≤ 1.5° and acceleration spread ≤ 0.2, and `should_auto_capture()` fires when
  the phone is square-on, still and looking down.
- **Map scale** (`calibrate.rs`) — `VerbalScale` reproduces `calculatePixelsPerUnitFromScale`
  with the app's 10.8 cm / 4.25 in screen width and 2× density; distances format with the
  app's K/M/B suffixes. Reachable from the 🗺 button on the calibration screen.
- **Blueprint** — `BlueprintScale` gives the ratio and pixels-per-unit.

`web/deploy.sh` also checks every `$('id')` in `app.js` exists in `index.html` before
uploading: a single missing id throws inside `wire()` and blanks the whole page, which is
how the `cal-help` button took the site down once.

## Haptics and point editing

- **`haptics.rs`** — the app's per-tool bursts (Sonic Spin Dash, Hadouken, Pac-Man, Tetris,
  Mario Paint), the success and warning buzzes, and the calibration "lock in" flourish, each
  expressed as timed pairs and converted to the Vibration API's flat form.
- **Point dragging** — press a measurement's point and move it; the reading updates live
  through the Rust engine, as the app's edit mode does.

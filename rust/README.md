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

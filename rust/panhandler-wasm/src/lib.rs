//! WebAssembly bindings for `panhandler-core`.
//!
//! Two entry points, both returning JSON so the JS side needs no typed bindings:
//!
//!   * `fit_coin_json` — locate a coin from a tap, from an RGBA buffer.
//!   * `build_bundle_json` — turn a PanHandler session into the SolidCraft files.
//!
//! Numbers cross the boundary as `f64`; every struct is `serde`-serialisable, so the shapes
//! match `src/utils/solidcraftBundle.ts` and the TypeScript app can consume them unchanged.

use panhandler_core::fit::{fit_coin, FitOptions, GrayImage};
use panhandler_core::geometry;
use panhandler_core::measure::{palette, read_measurement_in};
use panhandler_core::solidcraft::build_bundle;
use wasm_bindgen::prelude::*;

/// A JSON-encoded result. `{ "ok": true, ... }` or `{ "ok": false, "error": "..." }`.
fn json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|e| format!(r#"{{"ok":false,"error":"serialise: {e}"}}"#))
}

fn error(message: impl std::fmt::Display) -> String {
    format!(r#"{{"ok":false,"error":{}}}"#, serde_json::Value::String(message.to_string()))
}

/// Locates the coin under a tap.
///
/// `rgba` is the photo as 4 bytes per pixel, row-major, `width * height * 4` bytes — exactly
/// what a canvas `getImageData` or Skia `readPixels` produces.
#[wasm_bindgen]
pub fn fit_coin_json(rgba: &[u8], width: u32, height: u32, seed_x: f64, seed_y: f64) -> String {
    let (w, h) = (width as usize, height as usize);
    if w == 0 || h == 0 {
        return error("image has no pixels");
    }
    if rgba.len() != w * h * 4 {
        return error(format!("expected {} bytes of RGBA, got {}", w * h * 4, rgba.len()));
    }
    if !(0.0..w as f64).contains(&seed_x) || !(0.0..h as f64).contains(&seed_y) {
        return error(format!("seed ({seed_x}, {seed_y}) is outside the {w}x{h} image"));
    }

    let img = GrayImage::from_rgba(w, h, rgba);
    let opts = FitOptions {
        r_min: Some((w.min(h) as f64 * 0.02).max(8.0)),
        r_max: Some(w.min(h) as f64 * 0.4),
        ..FitOptions::default()
    };

    match fit_coin(&img, seed_x, seed_y, opts) {
        Some(f) => json(&serde_json::json!({
            "ok": true,
            "cx": f.cx,
            "cy": f.cy,
            "r": f.r,
            "confidence": f.confidence,
            "hits": f.hits,
        })),
        None => json(&serde_json::json!({ "ok": false, "error": "no coin edge found near that point" })),
    }
}

/// Pixels-per-millimetre for a fitted coin.
#[wasm_bindgen]
pub fn calibration_from_fit_json(radius_px: f64, coin_diameter_mm: f64) -> String {
    if !(radius_px > 0.0) || !(coin_diameter_mm > 0.0) {
        return error("radius and diameter must both be above zero");
    }
    json(&serde_json::json!({
        "ok": true,
        "pixels_per_mm": panhandler_core::fit::calibration_from_fit(
            &panhandler_core::fit::CoinFit { cx: 0.0, cy: 0.0, r: radius_px, confidence: 1.0, hits: 0 },
            coin_diameter_mm,
        ),
    }))
}

/// Builds the SolidCraft bundle from a session JSON (`geometry::Session`).
#[wasm_bindgen]
pub fn build_bundle_json(session_json: &str, thickness_mm: f64, photo_base64: Option<String>, photo_mime: Option<String>) -> String {
    let session: geometry::Session = match serde_json::from_str(session_json) {
        Ok(s) => s,
        Err(e) => return error(format!("session: {e}")),
    };
    let photo = photo_base64.map(|b64| (b64, photo_mime.unwrap_or_else(|| "image/jpeg".into())));
    let bundle = build_bundle(&session, thickness_mm, photo.as_ref().map(|(b, m)| (b.as_str(), m.as_str())));

    json(&serde_json::json!({
        "ok": true,
        "name": bundle.name,
        "dxf": bundle.dxf,
        "svg": bundle.svg,
        "script": bundle.script,
        "mm_per_pixel": bundle.mm_per_pixel,
        "bounds_mm": {
            "min_x": bundle.bounds_mm.min_x,
            "min_y": bundle.bounds_mm.min_y,
            "max_x": bundle.bounds_mm.max_x,
            "max_y": bundle.bounds_mm.max_y,
        },
        "coin_mm": bundle.coin_mm.map(|c| serde_json::json!({
            "name": c.name,
            "diameter_mm": c.diameter_mm,
            "traced_diameter_mm": c.traced_diameter_mm,
            "center_mm": [c.center_mm.0, c.center_mm.1],
        })),
        "curves": bundle.curves,
    }))
}

/// Measures every measurement in a session, formatted for display.
///
/// `depths` is a parallel array of depth values (in the calibration unit); pass `null` entries
/// where no depth was entered.
#[wasm_bindgen]
pub fn read_session_json(session_json: &str, depths_json: &str, unit_system: &str) -> String {
    let session: geometry::Session = match serde_json::from_str(session_json) {
        Ok(s) => s,
        Err(e) => return error(format!("session: {e}")),
    };
    let depths: Vec<Option<f64>> = match serde_json::from_str(depths_json) {
        Ok(d) => d,
        Err(e) => return error(format!("depths: {e}")),
    };

    let system = panhandler_core::format::UnitSystem::parse(unit_system);
    let readings: Vec<serde_json::Value> = session
        .measurements
        .iter()
        .enumerate()
        .map(|(i, m)| match read_measurement_in(&session, m, i, depths.get(i).copied().flatten(), system) {
            Some(r) => serde_json::json!({
                "id": m.id,
                "mode": m.mode,
                "text": r.text,
                "area": r.area,
                "volume": r.volume,
                "value": r.value,
                "color": r.color,
            }),
            None => serde_json::json!({ "id": m.id, "mode": m.mode, "text": "—" }),
        })
        .collect();

    json(&serde_json::json!({ "ok": true, "readings": readings }))
}

/// The palette for one mode, as `[{"main": "#3B82F6", "name": "Blue"}, ...]`.
#[wasm_bindgen]
pub fn palette_json(mode: &str) -> String {
    use panhandler_core::geometry::MeasurementMode;
    let mode = match mode {
        "distance" => MeasurementMode::Distance,
        "angle" => MeasurementMode::Angle,
        "circle" => MeasurementMode::Circle,
        "rectangle" => MeasurementMode::Rectangle,
        "freehand" => MeasurementMode::Freehand,
        _ => MeasurementMode::Polygon,
    };
    json(&palette(mode))
}

/// Formats one length with the app's rules, so the UI never re-implements them.
#[wasm_bindgen]
pub fn format_length_json(value: f64, unit: &str, system: &str) -> String {
    use panhandler_core::format::{format_length, UnitSystem};
    use panhandler_core::geometry::Unit;
    let text = format_length(value, Unit::from_str_lossy(unit), UnitSystem::parse(system));
    json(&serde_json::json!({ "ok": true, "text": text }))
}

/// The camera level from device tilt: bubble position, glow and the nudge to show.
#[wasm_bindgen]
pub fn level_json(beta: f64, gamma: f64) -> String {
    json(&panhandler_core::level::read_level(beta, gamma))
}

/// The vibration pattern for a tool switch, in the Vibration API's flat form.
#[wasm_bindgen]
pub fn haptic_json(mode: &str) -> String {
    use panhandler_core::geometry::MeasurementMode;
    use panhandler_core::haptics;
    let pattern = match mode {
        "success" => haptics::success(),
        "warning" => haptics::warning(),
        "lockin" => haptics::lock_in(),
        "distance" => haptics::mode_pattern(MeasurementMode::Distance),
        "angle" => haptics::mode_pattern(MeasurementMode::Angle),
        "circle" => haptics::mode_pattern(MeasurementMode::Circle),
        "rectangle" => haptics::mode_pattern(MeasurementMode::Rectangle),
        "freehand" => haptics::mode_pattern(MeasurementMode::Freehand),
        _ => haptics::mode_pattern(MeasurementMode::Polygon),
    };
    json(&serde_json::json!({ "ok": true, "vibrate": haptics::as_vibration(pattern) }))
}

/// Alignment and stability for the camera screen: the auto-capture decision.
#[wasm_bindgen]
pub fn capture_json(beta: f64, gamma: f64, recent_tilts_json: &str, recent_accel_json: &str) -> String {
    let tilts: Vec<f64> = serde_json::from_str(recent_tilts_json).unwrap_or_default();
    let accel: Vec<f64> = serde_json::from_str(recent_accel_json).unwrap_or_default();
    let level = panhandler_core::level::read_level(beta, gamma);
    let stable = panhandler_core::level::is_stable(&tilts, &accel);
    json(&serde_json::json!({
        "ok": true,
        "alignment": level.alignment,
        "stable": stable,
        "auto_capture": panhandler_core::level::should_auto_capture(&level, stable),
    }))
}

/// Pixels-per-mm for a verbal (map-scale) calibration.
#[wasm_bindgen]
pub fn verbal_scale_json(screen_distance: f64, screen_unit: &str, real_distance: f64, real_unit: &str, image_width: f64) -> String {
    use panhandler_core::calibrate::VerbalScale;
    use panhandler_core::geometry::Unit;
    let s = VerbalScale {
        screen_distance,
        screen_unit: Unit::from_str_lossy(screen_unit),
        real_distance,
        real_unit: Unit::from_str_lossy(real_unit),
    };
    json(&serde_json::json!({ "ok": true, "pixels_per_mm": s.pixels_per_mm(image_width) }))
}

/// Screen → image coordinates under a pinch/pan/rotate transform.
#[wasm_bindgen]
pub fn to_image_json(screen_x: f64, screen_y: f64, scale: f64, tx: f64, ty: f64, rotation: f64) -> String {
    use panhandler_core::geometry::PixelPoint;
    use panhandler_core::transform::Transform;
    let t = Transform { scale, translate_x: tx, translate_y: ty, rotation };
    let p = t.to_image(PixelPoint { x: screen_x, y: screen_y });
    json(&serde_json::json!({ "ok": true, "x": p.x, "y": p.y }))
}

/// The session theme for an index, so the web build wears the app's colours.
#[wasm_bindgen]
pub fn theme_json(index: u32) -> String {
    json(&panhandler_core::theme::theme(index as usize))
}

/// Snaps a cursor to horizontal or vertical alignment with the first point.
#[wasm_bindgen]
pub fn snap_json(first_x: f64, first_y: f64, cursor_x: f64, cursor_y: f64) -> String {
    use panhandler_core::geometry::PixelPoint;
    let r = panhandler_core::snap::snap_to_alignment(
        PixelPoint { x: first_x, y: first_y },
        PixelPoint { x: cursor_x, y: cursor_y },
    );
    json(&serde_json::json!({
        "ok": true,
        "x": r.point.x,
        "y": r.point.y,
        "snapped": r.snapped,
        "axis": r.axis,
    }))
}

/// Detects a closed polygon ending at the last of `segments_json`
/// (`[{"id": "...", "a": [x, y], "b": [x, y]}, ...]`).
#[wasm_bindgen]
pub fn detect_polygon_json(segments_json: &str, last_id: &str) -> String {
    use panhandler_core::geometry::PixelPoint;
    use panhandler_core::snap::{detect_polygon, Segment};

    let raw: Vec<serde_json::Value> = match serde_json::from_str(segments_json) {
        Ok(v) => v,
        Err(e) => return error(format!("segments: {e}")),
    };
    let mut segments = Vec::with_capacity(raw.len());
    for v in raw {
        let point = |k: &str| -> Option<PixelPoint> {
            let a = v.get(k)?.as_array()?;
            Some(PixelPoint { x: a.first()?.as_f64()?, y: a.get(1)?.as_f64()? })
        };
        let (Some(a), Some(b)) = (point("a"), point("b")) else {
            return error("each segment needs a and b as [x, y]");
        };
        segments.push(Segment { id: v.get("id").and_then(|i| i.as_str()).unwrap_or("").to_string(), a, b });
    }

    match detect_polygon(&segments, last_id) {
        Some(p) => json(&serde_json::json!({
            "ok": true,
            "points": p.points,
            "segments": p.segments,
            "perimeter_px": p.perimeter_px,
            "area_px2": p.area_px2,
        })),
        None => json(&serde_json::json!({ "ok": true, "polygon": null })),
    }
}

/// The coin table as JSON, for the web app's picker.
#[wasm_bindgen]
pub fn coins_json() -> String {
    json(&panhandler_core::coins::COIN_CATEGORIES)
}

/// Coin search, matching the app's `searchCoins`.
#[wasm_bindgen]
pub fn search_coins_json(query: &str) -> String {
    json(&panhandler_core::coins::search_coins(query))
}

/// Exact-name lookup, matching the app's `getCoinByName`.
#[wasm_bindgen]
pub fn coin_by_name_json(name: &str) -> String {
    match panhandler_core::coins::coin_by_name(name) {
        Some(coin) => json(&serde_json::json!({ "ok": true, "coin": coin })),
        None => json(&serde_json::json!({ "ok": false })),
    }
}

/// The version this build reports, so the web app can show it and refuse a stale cache.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}


//! PanHandler → SolidCraft bundle: DXF in millimetres, an SVG trace sheet, and the
//! `solidcraft-cli run` script that rebuilds the part and keeps it parametric on `coin_d`.
//!
//! Port of `src/utils/solidcraftBundle.ts`. The generated files are the contract: every test
//! below asserts the numbers SolidCraft would measure, not just that something was produced.

use crate::geometry::{MeasurementMode, Session};
use serde::Serialize;
use serde_json::json;

pub const LAYER_OUTLINE: &str = "OUTLINE";
pub const LAYER_CALIBRATION: &str = "CALIBRATION";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BoundsMm {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl BoundsMm {
    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    pub fn height(&self) -> f64 {
        self.max_y - self.min_y
    }
}

/// A primitive in CAD millimetres, Y up.
#[derive(Debug, Clone, PartialEq)]
pub enum Prim {
    Line { layer: &'static str, a: (f64, f64), b: (f64, f64), note: Option<String> },
    Circle { layer: &'static str, center: (f64, f64), r: f64, note: Option<String> },
    Poly { layer: &'static str, pts: Vec<(f64, f64)>, closed: bool, note: Option<String> },
}

impl Prim {
    fn layer(&self) -> &'static str {
        match self {
            Prim::Line { layer, .. } | Prim::Circle { layer, .. } | Prim::Poly { layer, .. } => layer,
        }
    }

    fn note(&self) -> Option<&str> {
        match self {
            Prim::Line { note, .. } | Prim::Circle { note, .. } | Prim::Poly { note, .. } => note.as_deref(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoinMm {
    pub name: String,
    pub diameter_mm: f64,
    /// Diameter the photo actually traced, in mm.
    pub traced_diameter_mm: f64,
    pub center_mm: (f64, f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bundle {
    pub name: String,
    pub dxf: String,
    pub svg: String,
    pub script: String,
    pub mm_per_pixel: f64,
    pub bounds_mm: BoundsMm,
    pub coin_mm: Option<CoinMm>,
    pub curves: usize,
}

/// Filesystem- and label-safe name, as the app's `safeName`.
pub fn safe_name(raw: Option<&str>) -> String {
    let cleaned: String = raw
        .unwrap_or("PanHandler")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_'))
        .collect();
    let trimmed = cleaned.trim().replace(' ', "_");
    let out: String = trimmed.chars().take(48).collect();
    if out.is_empty() {
        "PanHandler".to_string()
    } else {
        out
    }
}

/// Image pixel → CAD millimetres, Y flipped (image Y grows down, CAD Y grows up).
pub fn project(mm_per_pixel: f64, image_height: u32) -> impl Fn(f64, f64) -> (f64, f64) {
    move |px, py| (px * mm_per_pixel, (image_height as f64 - py) * mm_per_pixel)
}

/// Every primitive the session contributes, coin circle first.
pub fn primitives(session: &Session, mm_per_pixel: f64) -> Vec<Prim> {
    let proj = project(mm_per_pixel, session.image_height);
    let mut out = Vec::new();

    if let Some(coin) = &session.coin_circle {
        out.push(Prim::Circle {
            layer: LAYER_CALIBRATION,
            center: proj(coin.center_x, coin.center_y),
            r: coin.radius * mm_per_pixel,
            note: Some(format!("coin={} dia={}", coin.coin_name, coin.coin_diameter_mm)),
        });
    }

    for m in session.measurements.iter().filter(|m| m.is_part_geometry()) {
        let pts: Vec<(f64, f64)> = m.points.iter().map(|p| proj(p.x, p.y)).collect();
        if pts.is_empty() {
            continue;
        }
        let note = m.label.clone();

        match m.mode {
            MeasurementMode::Circle => {
                let (Some(a), Some(b)) = (pts.first(), pts.get(1)) else { continue };
                let r = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                if r > 0.0 {
                    out.push(Prim::Circle { layer: LAYER_OUTLINE, center: *a, r, note });
                }
            }
            MeasurementMode::Rectangle => {
                if pts.len() >= 3 {
                    out.push(Prim::Poly { layer: LAYER_OUTLINE, pts, closed: true, note });
                }
            }
            MeasurementMode::Polygon | MeasurementMode::Freehand => {
                if pts.len() >= 3 {
                    out.push(Prim::Poly {
                        layer: LAYER_OUTLINE,
                        pts,
                        closed: m.is_closed.unwrap_or(true),
                        note,
                    });
                } else if pts.len() == 2 {
                    out.push(Prim::Line { layer: LAYER_OUTLINE, a: pts[0], b: pts[1], note });
                }
            }
            MeasurementMode::Distance | MeasurementMode::Angle => {
                for pair in pts.windows(2) {
                    out.push(Prim::Line { layer: LAYER_OUTLINE, a: pair[0], b: pair[1], note: note.clone() });
                }
            }
        }
    }

    out
}

pub fn bounds_of(prims: &[Prim]) -> BoundsMm {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in prims {
        match p {
            Prim::Circle { center, r, .. } => {
                min_x = min_x.min(center.0 - r);
                max_x = max_x.max(center.0 + r);
                min_y = min_y.min(center.1 - r);
                max_y = max_y.max(center.1 + r);
            }
            Prim::Line { a, b, .. } => {
                min_x = min_x.min(a.0).min(b.0);
                max_x = max_x.max(a.0).max(b.0);
                min_y = min_y.min(a.1).min(b.1);
                max_y = max_y.max(a.1).max(b.1);
            }
            Prim::Poly { pts, .. } => {
                for &(x, y) in pts {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }
    }
    if !min_x.is_finite() {
        return BoundsMm { min_x: 0.0, min_y: 0.0, max_x: 0.0, max_y: 0.0 };
    }
    BoundsMm { min_x, min_y, max_x, max_y }
}

/// DXF number formatting: fixed 4 dp, no trailing zeros, no `-0`.
fn n(v: f64) -> String {
    if v.abs() < 1e-9 {
        return "0".to_string();
    }
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".to_string() } else { s }
}

/// DXF R12 with `$INSUNITS` = 4 (mm). Labels go in 999 comments: SolidCraft explodes TEXT
/// entities into glyph curves, which would land in the model as real geometry.
pub fn to_dxf(prims: &[Prim], header: &[String]) -> String {
    let mut out: Vec<String> = [
        "0", "SECTION", "2", "HEADER", "9", "$ACADVER", "1", "AC1009", "9", "$INSUNITS", "70", "4", "9",
        "$MEASUREMENT", "70", "1",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for line in header {
        out.push("999".into());
        out.push(line.replace('\n', " "));
    }
    out.push("0".into());
    out.push("ENDSEC".into());

    let mut layers: Vec<&'static str> = Vec::new();
    for p in prims {
        if !layers.contains(&p.layer()) {
            layers.push(p.layer());
        }
    }
    out.extend(["0", "SECTION", "2", "TABLES", "0", "TABLE", "2", "LAYER", "70"].iter().map(|s| s.to_string()));
    out.push(layers.len().to_string());
    for (i, name) in layers.iter().enumerate() {
        out.extend(
            ["0", "LAYER", "2", name, "70", "0", "62", if i == 1 { "2" } else { "7" }, "6", "CONTINUOUS"]
                .iter()
                .map(|s| s.to_string()),
        );
    }
    out.extend(["0", "ENDTAB", "0", "ENDSEC"].iter().map(|s| s.to_string()));

    out.extend(["0", "SECTION", "2", "ENTITIES"].iter().map(|s| s.to_string()));
    for p in prims {
        if let Some(note) = p.note() {
            out.push("999".into());
            out.push(note.replace('\n', " "));
        }
        match p {
            Prim::Circle { layer, center, r, .. } => {
                out.extend(["0", "CIRCLE", "8", layer, "10"].iter().map(|s| s.to_string()));
                out.push(n(center.0));
                out.push("20".into());
                out.push(n(center.1));
                out.push("40".into());
                out.push(n(*r));
            }
            Prim::Line { layer, a, b, .. } => {
                out.extend(["0", "LINE", "8", layer, "10"].iter().map(|s| s.to_string()));
                out.push(n(a.0));
                out.push("20".into());
                out.push(n(a.1));
                out.push("30".into());
                out.push("0".into());
                out.push("11".into());
                out.push(n(b.0));
                out.push("21".into());
                out.push(n(b.1));
                out.push("31".into());
                out.push("0".into());
            }
            Prim::Poly { layer, pts, closed, .. } => {
                out.extend(["0", "LWPOLYLINE", "8", layer, "90"].iter().map(|s| s.to_string()));
                out.push(pts.len().to_string());
                out.push("70".into());
                out.push(if *closed { "1" } else { "0" }.into());
                for &(x, y) in pts {
                    out.push("10".into());
                    out.push(n(x));
                    out.push("20".into());
                    out.push(n(y));
                }
            }
        }
    }
    out.extend(["0", "ENDSEC", "0", "EOF"].iter().map(|s| s.to_string()));

    let mut text = out.join("\n");
    text.push('\n');
    text
}

/// SVG sized in millimetres so `canvas.insert` and `sketch.insert_svg` both land 1:1.
pub fn to_svg(prims: &[Prim], b: BoundsMm, photo_base64: Option<&str>, photo_mime: &str) -> String {
    let pad = 2.0;
    let vb_x = b.min_x - pad;
    let vb_y = -(b.max_y + pad);
    let w = b.width() + pad * 2.0;
    let h = b.height() + pad * 2.0;
    let fy = |y: f64| -y;
    let sw = (w.min(h) * 0.002).max(0.05);

    let mut parts = vec![format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{}mm" height="{}mm" viewBox="{} {} {} {}">"#,
        n(w), n(h), n(vb_x), n(vb_y), n(w), n(h)
    )];

    if let Some(b64) = photo_base64 {
        parts.push(format!(
            r#"<image x="{}" y="{}" width="{}" height="{}" preserveAspectRatio="none" xlink:href="data:{};base64,{}"/>"#,
            n(vb_x), n(vb_y), n(w), n(h), photo_mime, b64
        ));
    }

    for p in prims {
        let stroke = if p.layer() == LAYER_CALIBRATION { "#f5b800" } else { "#00d47e" };
        match p {
            Prim::Circle { center, r, .. } => parts.push(format!(
                r#"<circle cx="{}" cy="{}" r="{}" fill="none" stroke="{}" stroke-width="{}"/>"#,
                n(center.0), n(fy(center.1)), n(*r), stroke, n(sw)
            )),
            Prim::Line { a, b: b2, .. } => parts.push(format!(
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="{}"/>"#,
                n(a.0), n(fy(a.1)), n(b2.0), n(fy(b2.1)), stroke, n(sw)
            )),
            Prim::Poly { pts, closed, .. } => {
                let mut d = String::new();
                for (i, &(x, y)) in pts.iter().enumerate() {
                    d.push_str(if i == 0 { "M" } else { "L" });
                    d.push_str(&format!("{} {}", n(x), n(fy(y))));
                    if i + 1 < pts.len() {
                        d.push(' ');
                    }
                }
                if *closed {
                    d.push_str(" Z");
                }
                parts.push(format!(
                    r#"<path d="{}" fill="none" stroke="{}" stroke-width="{}"/>"#,
                    d, stroke, n(sw)
                ));
            }
        }
    }

    parts.push("</svg>".into());
    parts.join("\n")
}

/// The `solidcraft-cli run` script.
///
/// `coin_d` is a user parameter; `solid.scale` multiplies X and Y by `coin_d / traced` and
/// leaves Z alone, so changing the coin type rescales the part about the traced coin centre
/// and the thickness never changes.
pub fn to_script(
    dxf_name: &str,
    coin_name: Option<&str>,
    coin_diameter_mm: f64,
    traced_diameter_mm: f64,
    coin_center_mm: Option<(f64, f64)>,
    thickness_mm: f64,
) -> String {
    let mut commands = vec![
        json!({ "command": "sketch.create", "params": { "plane": "XY", "name": "PanHandler" } }),
        json!({ "command": "sketch.insert_dxf", "params": { "path": dxf_name } }),
    ];

    let parametric = coin_diameter_mm > 0.0 && traced_diameter_mm > 0.0;
    if parametric {
        // The coin circle is a reference, not a part: construction keeps it out of the solid.
        commands.push(json!({ "command": "sketch.construction", "params": { "curves": ["c1"], "value": true } }));
        commands.push(json!({
            "command": "sketch.dimension",
            "params": {
                "entities": ["c1"],
                "type": "diameter",
                "value": format!("coin_d = {coin_diameter_mm:.2} mm"),
            }
        }));
    }

    commands.push(json!({
        "command": "parameters.change",
        "params": { "name": "thickness", "expression": format!("{thickness_mm} mm") }
    }));
    commands.push(json!({ "command": "sketch.finish", "params": {} }));
    commands.push(json!({ "command": "solid.extrude", "params": { "distance": "thickness" } }));

    if parametric {
        let factor = format!("coin_d / {traced_diameter_mm:.4} mm");
        let (cx, cy) = coin_center_mm.unwrap_or((0.0, 0.0));
        commands.push(json!({
            "command": "solid.scale",
            "params": {
                "bodies": ["Body1"],
                "factors": [factor, factor, 1],
                "origin": [round4(cx), round4(cy), 0],
                "name": "CoinScale",
            }
        }));
    }

    let doc = json!({
        "commands": commands,
        "panhandler": {
            "coin": coin_name,
            "coin_diameter_mm": coin_diameter_mm,
            "traced_coin_diameter_mm": round4(traced_diameter_mm),
            "thickness_mm": thickness_mm,
            "params": {
                "coin_d": format!("{coin_diameter_mm} mm"),
                "thickness": format!("{thickness_mm} mm"),
            },
            "note": "Set coin_d to the real coin diameter to rescale the whole part; thickness is unaffected.",
        }
    });
    serde_json::to_string_pretty(&doc).expect("script serialises")
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

/// Builds every file from one session. `photo` is the base64 image for the trace sheet.
pub fn build_bundle(session: &Session, thickness_mm: f64, photo: Option<(&str, &str)>) -> Bundle {
    let mm_per_pixel = session.calibration.mm_per_pixel();
    let prims = primitives(session, mm_per_pixel);
    let bounds_mm = bounds_of(&prims);
    let name = safe_name(session.label.as_deref());

    let coin_diameter_mm = session.coin_circle.as_ref().map_or(0.0, |c| c.coin_diameter_mm);
    let traced_diameter_mm = session.coin_circle.as_ref().map_or(0.0, |c| c.radius * 2.0 * mm_per_pixel);
    let coin_center_mm = session
        .coin_circle
        .as_ref()
        .map(|c| project(mm_per_pixel, session.image_height)(c.center_x, c.center_y));

    let header = vec![
        format!("PANHANDLER name={name}"),
        format!(
            "coin={} dia_mm={coin_diameter_mm}",
            session.coin_circle.as_ref().map_or("none", |c| c.coin_name.as_str())
        ),
        format!("mm_per_pixel={mm_per_pixel:.6}"),
        format!("image_px={}x{}", session.image_width, session.image_height),
    ];

    let (photo_b64, photo_mime) = match photo {
        Some((b64, mime)) => (Some(b64), mime),
        None => (None, "image/jpeg"),
    };

    Bundle {
        dxf: to_dxf(&prims, &header),
        svg: to_svg(&prims, bounds_mm, photo_b64, photo_mime),
        script: to_script(
            &format!("{name}.dxf"),
            session.coin_circle.as_ref().map(|c| c.coin_name.as_str()),
            coin_diameter_mm,
            traced_diameter_mm,
            coin_center_mm,
            thickness_mm,
        ),
        coin_mm: session.coin_circle.as_ref().and_then(|c| {
            coin_center_mm.map(|center_mm| CoinMm {
                name: c.coin_name.clone(),
                diameter_mm: coin_diameter_mm,
                traced_diameter_mm,
                center_mm,
            })
        }),
        mm_per_pixel,
        bounds_mm,
        curves: prims.len(),
        name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Calibration, CoinCircle, Measurement, PixelPoint, Unit};

    /// The fixture the TypeScript implementation was verified with: a 60 x 40 mm plate,
    /// 8 mm hole, US quarter traced at exactly 24.26 mm.
    fn plate_session() -> Session {
        let mm_per_px = 24.26 / 190.0;
        // The coin sits at image (600, 450); work in mm about that point so the plate is
        // centred on the coin, exactly as a hand-measured part would be.
        let coin_px = (600.0, 450.0);
        let coin_mm = (coin_px.0 * mm_per_px, (900.0 - coin_px.1) * mm_per_px);
        let to_px = |x_mm: f64, y_mm: f64| PixelPoint {
            x: (coin_mm.0 + x_mm) / mm_per_px,
            y: 900.0 - (coin_mm.1 + y_mm) / mm_per_px,
        };
        Session {
            image_width: 1200,
            image_height: 900,
            calibration: Calibration { pixels_per_unit: 1.0 / mm_per_px, unit: Unit::Mm, calibration_type: Some("coin".into()) },
            coin_circle: Some(CoinCircle {
                center_x: 600.0,
                center_y: 450.0,
                radius: 95.0,
                coin_name: "Quarter".into(),
                coin_diameter_mm: 24.26,
            }),
            measurements: vec![Measurement {
                id: "1".into(),
                points: vec![to_px(-30.0, -20.0), to_px(30.0, -20.0), to_px(30.0, 20.0), to_px(-30.0, 20.0)],
                mode: MeasurementMode::Polygon,
                label: Some("Plate".into()),
                is_closed: Some(true),
                calibration_mode: None,
            }],
            label: Some("Coin Plate".into()),
        }
    }

    #[test]
    fn scale_is_exact_for_the_fixture() {
        let b = build_bundle(&plate_session(), 3.0, None);
        assert!((b.mm_per_pixel - 24.26 / 190.0).abs() < 1e-12);
        let coin = b.coin_mm.expect("coin");
        assert!((coin.diameter_mm - 24.26).abs() < 1e-12);
        assert!((coin.traced_diameter_mm - 24.26).abs() < 1e-9, "{}", coin.traced_diameter_mm);
    }

    #[test]
    fn plate_measures_60_by_40_mm() {
        let b = build_bundle(&plate_session(), 3.0, None);
        // The plate is centred on the coin, so the bounds are the plate's 60 x 40 mm.
        assert!((b.bounds_mm.width() - 60.0).abs() < 1e-6, "{:?}", b.bounds_mm);
        assert!((b.bounds_mm.height() - 40.0).abs() < 1e-6, "{:?}", b.bounds_mm);
        // And the coin really is at the plate's centre.
        let coin = b.coin_mm.expect("coin");
        assert!(((coin.center_mm.0 - b.bounds_mm.min_x) - 30.0).abs() < 1e-6);
        assert!(((coin.center_mm.1 - b.bounds_mm.min_y) - 20.0).abs() < 1e-6);
    }

    #[test]
    fn dxf_declares_millimetres_and_keeps_labels_out_of_geometry() {
        let b = build_bundle(&plate_session(), 3.0, None);
        assert!(b.dxf.contains("$INSUNITS\n70\n4\n"), "mm units");
        assert!(b.dxf.contains("LWPOLYLINE"));
        // No TEXT entities: SolidCraft would turn them into curves.
        assert!(!b.dxf.contains("\nTEXT\n"), "no TEXT entities");
        assert!(b.dxf.contains("999\nPlate"));
        assert!(b.dxf.ends_with("0\nEOF\n"));
    }

    #[test]
    fn script_makes_the_coin_circle_construction_before_dimensioning() {
        let script: serde_json::Value = serde_json::from_str(&build_bundle(&plate_session(), 3.0, None).script).unwrap();
        let names: Vec<&str> = script["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["command"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec![
                "sketch.create",
                "sketch.insert_dxf",
                "sketch.construction",
                "sketch.dimension",
                "parameters.change",
                "sketch.finish",
                "solid.extrude",
                "solid.scale"
            ]
        );
        // The coin parameter carries the real diameter; the scale is unit-less.
        let dim = &script["commands"][3]["params"];
        assert_eq!(dim["value"], "coin_d = 24.26 mm");
        let scale = &script["commands"][7]["params"];
        assert_eq!(scale["factors"][2], 1);
        assert!(scale["factors"][0].as_str().unwrap().contains("coin_d / 24.2600 mm"));
    }

    #[test]
    fn no_coin_means_no_parametric_steps() {
        let mut s = plate_session();
        s.coin_circle = None;
        let script: serde_json::Value = serde_json::from_str(&build_bundle(&s, 2.0, None).script).unwrap();
        let names: Vec<&str> = script["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["command"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec!["sketch.create", "sketch.insert_dxf", "parameters.change", "sketch.finish", "solid.extrude"]
        );
        assert!(build_bundle(&s, 2.0, None).coin_mm.is_none());
    }

    #[test]
    fn svg_is_sized_in_millimetres() {
        let b = build_bundle(&plate_session(), 3.0, None);
        let expected_w = format!("width=\"{}mm\" height=\"{}mm\"", n(b.bounds_mm.width() + 4.0), n(b.bounds_mm.height() + 4.0));
        assert!(b.svg.contains(&expected_w), "want {expected_w}, got {}", &b.svg[..150.min(b.svg.len())]);
    }

    #[test]
    fn map_measurements_are_skipped() {
        let mut s = plate_session();
        s.measurements.push(Measurement {
            id: "map".into(),
            points: vec![PixelPoint { x: 0.0, y: 0.0 }, PixelPoint { x: 100.0, y: 0.0 }],
            mode: MeasurementMode::Distance,
            label: None,
            is_closed: None,
            calibration_mode: Some("map".into()),
        });
        let before = build_bundle(&s, 3.0, None).curves;
        s.measurements.pop();
        assert_eq!(before, build_bundle(&s, 3.0, None).curves);
    }

    #[test]
    fn names_are_filesystem_safe() {
        assert_eq!(safe_name(Some("Coin Plate")), "Coin_Plate");
        assert_eq!(safe_name(Some("../../etc/passwd")), "....etcpasswd");
        assert_eq!(safe_name(Some("   ")), "PanHandler");
        assert_eq!(safe_name(None), "PanHandler");
    }
}

//! `panhandler` — turn a PanHandler session JSON into SolidCraft files.
//!
//! ```text
//! panhandler build session.json -o out/ [--thickness 3] [--photo shot.jpg]
//! panhandler coins [query]
//! panhandler fit shot.png --at 620,430 [--coin Quarter]
//! ```
//!
//! `build` writes `<name>.dxf`, `<name>-trace.svg` and `<name>.solidcraft.json`; the last one
//! is what SolidCraft runs: `solidcraft-cli run <name>.solidcraft.json --save <name>.sc`.

use panhandler_core::coins;
use panhandler_core::fit::{calibration_from_fit, fit_coin, FitOptions, GrayImage};
use panhandler_core::geometry::Session;
use panhandler_core::solidcraft::build_bundle;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn usage() -> ExitCode {
    eprintln!(
        "\
panhandler {version}

  panhandler build <session.json> -o <dir> [--thickness MM] [--photo IMAGE]
  panhandler coins [query]
  panhandler fit <image.png> --at X,Y [--coin NAME]

`build` writes <name>.dxf, <name>-trace.svg and <name>.solidcraft.json.
The script is run by SolidCraft: solidcraft-cli run <name>.solidcraft.json --save <name>.sc

session.json is a PanHandler session:
  {{ \"image_width\": 1200, \"image_height\": 900,
     \"calibration\": {{ \"pixels_per_unit\": 7.83, \"unit\": \"mm\" }},
     \"coin_circle\": {{ \"center_x\": 600, \"center_y\": 450, \"radius\": 95,
                       \"coin_name\": \"Quarter\", \"coin_diameter_mm\": 24.26 }},
     \"measurements\": [ {{ \"id\": \"1\", \"mode\": \"polygon\", \"is_closed\": true,
                          \"points\": [{{ \"x\": 0, \"y\": 0 }}, ...] }} ],
     \"label\": \"Coin Plate\" }}
",
        version = env!("CARGO_PKG_VERSION")
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("build") => build(&args[1..]),
        Some("coins") => list_coins(args.get(1).map(String::as_str)),
        Some("fit") => fit(&args[1..]),
        Some("-h" | "--help" | "help") | None => usage(),
        Some(other) => {
            eprintln!("unknown command `{other}`");
            usage()
        }
    }
}

fn build(args: &[String]) -> ExitCode {
    let Some(session_path) = args.first() else { return usage() };
    let mut out_dir = PathBuf::from(".");
    let mut thickness = 3.0;
    let mut photo: Option<PathBuf> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => {
                let Some(v) = args.get(i + 1) else { return usage() };
                out_dir = PathBuf::from(v);
                i += 2;
            }
            "--thickness" => {
                let Some(v) = args.get(i + 1).and_then(|v| v.parse::<f64>().ok()) else {
                    eprintln!("--thickness needs a number of millimetres");
                    return ExitCode::from(2);
                };
                thickness = v;
                i += 2;
            }
            "--photo" => {
                let Some(v) = args.get(i + 1) else { return usage() };
                photo = Some(PathBuf::from(v));
                i += 2;
            }
            other => {
                eprintln!("unknown flag `{other}`");
                return usage();
            }
        }
    }

    let text = match std::fs::read_to_string(session_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{session_path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let session: Session = match serde_json::from_str(&text) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{session_path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    // Base64 the photo so the trace sheet is self-contained.
    let photo_data: Option<(String, String)> = photo.as_ref().and_then(|p| {
        let bytes = std::fs::read(p).ok()?;
        let mime = match p.extension().and_then(|e| e.to_str()) {
            Some("png") => "image/png",
            _ => "image/jpeg",
        };
        Some((base64(&bytes), mime.to_string()))
    });

    let bundle = build_bundle(
        &session,
        thickness,
        photo_data.as_ref().map(|(b, m)| (b.as_str(), m.as_str())),
    );

    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("{}: {e}", out_dir.display());
        return ExitCode::FAILURE;
    }
    let write = |name: &str, body: &str| -> std::io::Result<PathBuf> {
        let path = out_dir.join(name);
        std::fs::write(&path, body)?;
        Ok(path)
    };

    let dxf = match write(&format!("{}.dxf", bundle.name), &bundle.dxf) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let svg = match write(&format!("{}-trace.svg", bundle.name), &bundle.svg) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let script = match write(&format!("{}.solidcraft.json", bundle.name), &bundle.script) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    println!("{}", describe(&bundle, &session, &dxf, &svg, &script));
    ExitCode::SUCCESS
}

fn describe(
    bundle: &panhandler_core::solidcraft::Bundle,
    session: &Session,
    dxf: &Path,
    svg: &Path,
    script: &Path,
) -> String {
    let b = &bundle.bounds_mm;
    let mut out = String::new();
    out.push_str(&format!("{}\n", bundle.name));
    out.push_str(&format!("  scale      {:.6} mm/px\n", bundle.mm_per_pixel));
    out.push_str(&format!("  size       {:.2} x {:.2} mm\n", b.width(), b.height()));
    out.push_str(&format!("  curves     {}\n", bundle.curves));
    if let Some(coin) = &bundle.coin_mm {
        out.push_str(&format!(
            "  coin       {} ({:.2} mm, traced {:.2} mm)\n",
            coin.name, coin.diameter_mm, coin.traced_diameter_mm
        ));
    }
    if session.measurements.len() != bundle.curves {
        out.push_str(&format!(
            "  note       {} measurements -> {} curves\n",
            session.measurements.len(),
            bundle.curves
        ));
    }
    out.push_str(&format!("  dxf        {}\n", dxf.display()));
    out.push_str(&format!("  trace      {}\n", svg.display()));
    out.push_str(&format!("  script     {}\n", script.display()));
    out.push_str("\nSolidCraft:\n");
    out.push_str(&format!(
        "  solidcraft-cli run {} --save {}.sc\n",
        script.display(),
        bundle.name
    ));
    out
}

fn list_coins(query: Option<&str>) -> ExitCode {
    let found: Vec<&coins::Coin> = match query {
        Some(q) => coins::search_coins(q),
        None => coins::all_coins().collect(),
    };
    for c in &found {
        println!("{:<22} {:>6.2} mm  {:<4} {}", c.name, c.diameter_mm, c.currency, c.country);
    }
    println!("\n{} coin(s)", found.len());
    ExitCode::SUCCESS
}

fn fit(args: &[String]) -> ExitCode {
    let Some(image_path) = args.first() else { return usage() };
    let mut at: Option<(f64, f64)> = None;
    let mut coin_name: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--at" => {
                let Some(v) = args.get(i + 1) else { return usage() };
                let parts: Vec<&str> = v.split(',').collect();
                let (Some(x), Some(y)) = (
                    parts.first().and_then(|s| s.trim().parse::<f64>().ok()),
                    parts.get(1).and_then(|s| s.trim().parse::<f64>().ok()),
                ) else {
                    eprintln!("--at wants X,Y in pixels");
                    return ExitCode::from(2);
                };
                at = Some((x, y));
                i += 2;
            }
            "--coin" => {
                let Some(v) = args.get(i + 1) else { return usage() };
                coin_name = Some(v.clone());
                i += 2;
            }
            other => {
                eprintln!("unknown flag `{other}`");
                return usage();
            }
        }
    }

    let Some((seed_x, seed_y)) = at else {
        eprintln!("fit needs --at X,Y (the coin centre, in pixels)");
        return ExitCode::from(2);
    };
    let img = match load_gray(Path::new(image_path)) {
        Ok(img) => img,
        Err(e) => {
            eprintln!("{image_path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let Some(f) = fit_coin(&img, seed_x, seed_y, FitOptions::default()) else {
        eprintln!("no coin edge found near ({seed_x}, {seed_y})");
        return ExitCode::FAILURE;
    };

    println!("centre   ({:.1}, {:.1}) px", f.cx, f.cy);
    println!("radius   {:.2} px  (diameter {:.2} px)", f.r, f.r * 2.0);
    println!("edge     {} rays, confidence {:.2}", f.hits, f.confidence);

    if let Some(name) = coin_name {
        match coins::coin_by_name(&name) {
            Some(coin) => {
                let px_per_mm = calibration_from_fit(&f, coin.diameter_mm);
                println!(
                    "\n{} is {:.2} mm -> {:.4} px/mm, {:.4} mm/px",
                    coin.name,
                    coin.diameter_mm,
                    px_per_mm,
                    1.0 / px_per_mm
                );
            }
            None => {
                eprintln!("\nunknown coin `{name}`; try `panhandler coins {name}`");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

/// Decodes any PNG the `png` crate understands into 8-bit luminance.
fn load_gray(path: &Path) -> Result<GrayImage, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (w, h) = (info.width as usize, info.height as usize);
    let channels = info.color_type.samples();
    if !(channels == 3 || channels == 4) {
        return Err(format!("need RGB or RGBA, got {:?}", info.color_type));
    }
    let mut data = Vec::with_capacity(w * h);
    for px in buf[..info.buffer_size()].chunks_exact(channels) {
        let l = 0.299 * px[0] as f64 + 0.587 * px[1] as f64 + 0.114 * px[2] as f64;
        data.push(l.round().clamp(0.0, 255.0) as u8);
    }
    Ok(GrayImage::new(w, h, data))
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}


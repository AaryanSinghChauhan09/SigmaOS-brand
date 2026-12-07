//! SigmaOS-brand — brand asset CLI.
//!
//! Commands:
//!   palettes | palette <name>          list / show palettes
//!   personas | persona <name>          list / show personas
//!   badge <persona>                    emit SVG badge to stdout
//!   colors <palette>                   palette swatches

use brand::BrandManager;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: brand palettes|palette|personas|persona|badge|colors ...");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let mgr = BrandManager::new();
    match args[0].as_str() {
        "palettes" => {
            for p in mgr.list_palettes() {
                println!("{p}");
            }
            ExitCode::SUCCESS
        }
        "palette" => {
            let Some(name) = args.get(1) else {
                return ExitCode::from(2);
            };
            match mgr.get_palette(name) {
                Ok(p) => {
                    println!("{}", p.name);
                    println!(
                        "  bg={} fg={} accent={} secondary={}",
                        p.background.to_hex(),
                        p.foreground.to_hex(),
                        p.accent.to_hex(),
                        p.secondary.to_hex()
                    );
                    println!(
                        "  border={} error={} success={}",
                        p.border.to_hex(),
                        p.error.to_hex(),
                        p.success.to_hex()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        "personas" => {
            for p in mgr.list_personas() {
                println!("{p}");
            }
            ExitCode::SUCCESS
        }
        "persona" => {
            let Some(name) = args.get(1) else {
                return ExitCode::from(2);
            };
            match mgr.get_persona(name) {
                Ok(p) => {
                    println!("name={} display=\"{}\"", p.name, p.display_name);
                    println!("  tagline=\"{}\"", p.tagline);
                    println!(
                        "  palette={} icon={} wallpaper={}",
                        p.default_palette, p.icon_name, p.wallpaper_default
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        "badge" => {
            let Some(name) = args.get(1) else {
                return ExitCode::from(2);
            };
            match mgr.generate_svg_badge(name) {
                Ok(svg) => {
                    println!("{svg}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        "colors" => {
            let Some(name) = args.get(1) else {
                return ExitCode::from(2);
            };
            match mgr.get_palette(name) {
                Ok(p) => {
                    for (k, c) in [
                        ("background", &p.background),
                        ("foreground", &p.foreground),
                        ("accent", &p.accent),
                        ("secondary", &p.secondary),
                        ("border", &p.border),
                        ("error", &p.error),
                        ("success", &p.success),
                    ] {
                        println!("{k:<12} {}", c.to_hex());
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}

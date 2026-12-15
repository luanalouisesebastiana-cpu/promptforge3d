//! PromptForge3D commands the upstream Sculta does not have.
//!
//! - `promptforge3d doctor`: real self-test (EN + PT-BR eval, booleans,
//!   watertight check, export formats) with no files written.
//! - `promptforge3d preset <name>`: print a ready-to-pipe script:
//!   `promptforge3d preset flange | promptforge3d eval --out flange.stl -`
//!   Portuguese preset names (caixa-tampa, suporte-l, engrenagem) remain
//!   as aliases, and the PT-BR language aliases keep working everywhere.

use sculta_core::Scene;
use sculta_lang::{eval_script_typed, Dialect};
use std::process;

pub const PRESETS: &[(&str, &str, &str)] = &[
    (
        "flange",
        "Rectangular flange, center bore + 4 bolt holes (80x50x8 mm)",
        "units(\"mm\")\nflange = box(80, 50, 8) | bevel(vertical, 3) | cut(cyl(10, 20)) | cut(cyl(3, 20), at=[(-32,-17,0), (-32,17,0), (32,-17,0), (32,17,0)])\n",
    ),
    (
        "box-lid",
        "Open-top hollow box with a separate lid beside it (60x40x30 mm)",
        "units(\"mm\")\nbox_part = box(60, 40, 30) | bevel(vertical, 2) | shell(2.5, open_top=true)\nlid = box(60, 40, 4) | bevel(vertical, 2) | move(75, 0, 0)\n",
    ),
    (
        "l-bracket",
        "L bracket with holes in both legs (50 mm wide)",
        "units(\"mm\")\nbase = box(50, 40, 5) | cut(cyl(3, 12), at=[(-18,0,0), (18,0,0)])\nwall = box(50, 5, 45) | move(0, -17.5, 22.5) | cut(cyl(3, 12, axis=y), at=[(-18,-17.5,32), (18,-17.5,32)])\nbracket = base | add(wall)\ndel(\"base\")\ndel(\"wall\")\n",
    ),
    (
        "gear",
        "Spur gear with center bore (18 teeth, module 3)",
        "units(\"mm\")\ngear_part = gear(18, 3, 10, bore=5)\n",
    ),
];

/// Portuguese names from the Forja3D days keep working.
fn preset_alias(name: &str) -> &str {
    match name {
        "caixa-tampa" => "box-lid",
        "suporte-l" => "l-bracket",
        "engrenagem" => "gear",
        "lista" => "list",
        other => other,
    }
}

pub fn preset(name: Option<&str>) -> ! {
    match name.map(preset_alias) {
        None | Some("list") | Some("--list") => {
            println!("PromptForge3D presets (usage: promptforge3d preset <name> | promptforge3d eval --out part.stl -):");
            for (name, desc, _) in PRESETS {
                println!("  {name:<14} {desc}");
            }
            println!("  PT-BR aliases: caixa-tampa, suporte-l, engrenagem");
            process::exit(0);
        }
        Some(n) => match PRESETS.iter().find(|(name, _, _)| *name == n) {
            Some((_, _, script)) => {
                print!("{script}");
                process::exit(0);
            }
            None => {
                eprintln!(
                    "ERR: unknown preset '{n}'. Available: {} (PT-BR: caixa-tampa, suporte-l, engrenagem). Example: promptforge3d preset flange",
                    PRESETS.iter().map(|(name, _, _)| *name).collect::<Vec<_>>().join(", ")
                );
                process::exit(2);
            }
        },
    }
}

pub fn doctor() -> ! {
    let mut failures = 0;
    let mut ok = |label: &str, passed: bool, detail: String| {
        println!("[{}] {label}: {detail}", if passed { "OK" } else { "FAIL" });
        if !passed {
            failures += 1;
        }
    };

    println!("PromptForge3D doctor — AI-first fork of Sculta (GPL-3.0-or-later)");
    ok("version", true, env!("CARGO_PKG_VERSION").to_string());

    // 1) English eval with booleans (flange preset).
    let mut scene = Scene::new();
    match eval_script_typed(&mut scene, Dialect::Pipe, PRESETS[0].2) {
        Ok(obs) => match obs.parts.values().next() {
            Some(inv) => {
                ok("eval EN (box/bevel/cut/cyl)", obs.ok, format!("{:.1} ms", obs.elapsed_ms));
                ok(
                    "watertight/manifold",
                    inv.watertight && inv.non_manifold_edges == 0 && inv.boundary_edges == 0,
                    format!(
                        "faces={} tris={} volume={:.1} genus={} non_manifold={} boundary={}",
                        inv.faces, inv.tris, inv.volume, inv.genus,
                        inv.non_manifold_edges, inv.boundary_edges
                    ),
                );
            }
            None => ok("eval EN", false, "no part generated".into()),
        },
        Err(e) => ok("eval EN", false, e.to_string()),
    }

    // 2) PT-BR aliases still work (caixa/furo/cilindro/chanfro).
    let mut scene_pt = Scene::new();
    let pt = "unidades(\"mm\")\npeca = caixa(80, 50, 8) | chanfro(verticais, 3) | furo(cilindro(10, 20))";
    match eval_script_typed(&mut scene_pt, Dialect::Pipe, pt) {
        Ok(obs) => ok("eval PT-BR aliases", obs.ok, format!("{:.1} ms", obs.elapsed_ms)),
        Err(e) => ok("eval PT-BR aliases", false, e.to_string()),
    }

    // 3) Upstream Sculta scripts stay valid.
    let mut scene2 = Scene::new();
    let orig = "a = box(4, 2, 0.4) | cut(cyl(0.5, 1))";
    match eval_script_typed(&mut scene2, Dialect::Pipe, orig) {
        Ok(obs) => ok("upstream Sculta script compat", obs.ok, format!("{:.1} ms", obs.elapsed_ms)),
        Err(e) => ok("upstream Sculta script compat", false, e.to_string()),
    }

    // 4) Export formats (extension validation, nothing written).
    for (ext, scene_fmt) in [("stl", false), ("glb", false), ("step", false), ("3mf", false), ("obj", false), ("svg", true), ("png", true)] {
        let path = std::path::PathBuf::from(format!("part.{ext}"));
        let valid = sculta_core::export::validate_export_path(&path, scene_fmt).is_ok();
        ok(&format!("export .{ext}"), valid, if valid { "supported".into() } else { "rejected".into() });
    }

    if failures == 0 {
        println!("doctor: all OK");
        process::exit(0);
    }
    println!("doctor: {failures} failure(s)");
    process::exit(1);
}

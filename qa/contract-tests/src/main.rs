//! CLI for runtime contract checks (Charter B.6).
//!
//! Runs every invariant against the live bridge strings, prints a summary,
//! optionally emits the raw engine JSON files for external schema validation
//! (`scripts/validate_engine_outputs.py`), and exits non-zero on any
//! violation. No check is simulated; checks that need `run_method` are
//! documented as pending in `docs/progress/platform-traceability.md`.

use std::path::PathBuf;
use std::process::ExitCode;

use contract_tests::*;
use serde_json::to_string_pretty;

fn print_usage() {
    eprintln!(
        "usage: contract-tests [--emit-dir PATH]\n\n\
         Validates live stat-ffi output against Charter v1 invariants.\n\
         With --emit-dir, raw engine JSON is written for schema validation\n\
         by scripts/validate_engine_outputs.py."
    );
}

fn main() -> ExitCode {
    let mut emit_dir: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--emit-dir" => {
                let Some(value) = args.next() else {
                    eprintln!("error: --emit-dir requires a value");
                    print_usage();
                    return ExitCode::from(2);
                };
                emit_dir = Some(PathBuf::from(value));
            }
            "--help" | "-h" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("error: unknown argument `{other}`");
                print_usage();
                return ExitCode::from(2);
            }
        }
    }

    let info = engine_info();
    let cat = catalog();
    let mut violations: Vec<String> = Vec::new();
    violations.extend(catalog_violations(&cat));
    violations.extend(registry_violations(&cat));
    violations.extend(engine_info_violations(&info, &cat));
    violations.extend(panic_leak_violations("engine_info", &engine_info_raw()));
    violations.extend(panic_leak_violations("list_methods", &catalog_raw()));

    let probe = session_probe();
    if probe["distinct"] != true || probe["non_empty"] != true {
        violations.push("session probe: session ids must be distinct and non-empty".to_string());
    }

    let methods = cat["methods"].as_array().map(Vec::len).unwrap_or(0);
    let implemented = info["methods_implemented"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let planned = info["methods_planned"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    println!(
        "contract-tests: catalog {methods} method(s) ({implemented} implemented, {planned} planned)"
    );
    println!(
        "note: run_method/Job/validate_request invariants activate after CORE C1 runtime merges into main"
    );

    if let Some(dir) = emit_dir {
        if let Err(err) = std::fs::create_dir_all(&dir) {
            eprintln!("error: cannot create emit dir {}: {err}", dir.display());
            return ExitCode::FAILURE;
        }
        let files = [
            ("engine_info.json", &info),
            ("catalog.json", &cat),
            ("session_probe.json", &probe),
        ];
        for (name, value) in files {
            let path = dir.join(name);
            let payload = to_string_pretty(value).expect("JSON serializes");
            if let Err(err) = std::fs::write(&path, payload) {
                eprintln!("error: cannot write {}: {err}", path.display());
                return ExitCode::FAILURE;
            }
            println!("emitted {}", path.display());
        }
    }

    if violations.is_empty() {
        println!("RESULT: PASS — all active Charter invariants hold on live engine output");
        ExitCode::SUCCESS
    } else {
        println!("RESULT: FAIL — {} violation(s):", violations.len());
        for violation in &violations {
            println!("  - {violation}");
        }
        ExitCode::FAILURE
    }
}

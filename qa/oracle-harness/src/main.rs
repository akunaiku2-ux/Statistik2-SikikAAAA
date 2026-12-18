//! CLI entry point for the independent oracle harness (Charter B.5).

use std::path::PathBuf;
use std::process::ExitCode;

use oracle_harness::*;

fn print_usage() {
    eprintln!(
        "usage: oracle-harness [--fixtures-dir PATH] [--report PATH]\n\n\
         Loads R-generated oracle fixtures, cross-checks them against the live\n\
         engine catalog, and prints an honest per-case report. Exits non-zero\n\
         only for malformed fixtures or a malformed catalog."
    );
}

fn main() -> ExitCode {
    let mut fixtures_dir = PathBuf::from("tools/oracle_r/fixtures");
    let mut report_path: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fixtures-dir" => {
                let Some(value) = args.next() else {
                    eprintln!("error: --fixtures-dir requires a value");
                    print_usage();
                    return ExitCode::from(2);
                };
                fixtures_dir = PathBuf::from(value);
            }
            "--report" => {
                let Some(value) = args.next() else {
                    eprintln!("error: --report requires a value");
                    print_usage();
                    return ExitCode::from(2);
                };
                report_path = Some(PathBuf::from(value));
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

    let report = run(&RunOptions { fixtures_dir });
    let value = report.to_value();

    println!(
        "oracle-harness {} — {} fixture case(s) from {}",
        oracle_harness::HARNESS_VERSION,
        report.cases.len(),
        report.fixtures_dir
    );
    if let Some(err) = &report.run_error {
        println!("RUN ERROR: {err}");
    }
    for case in &report.cases {
        let method_id = &case.method_id;
        let suffix = if method_id.is_empty() {
            String::new()
        } else {
            format!(" (method {method_id})")
        };
        println!(
            "  [{}] {} — {}{suffix}",
            case.status.as_str(),
            case.fixture,
            case.detail
        );
    }
    for note in &report.notes {
        println!("note: {note}");
    }
    println!(
        "totals: {} case(s), {} failure(s), {} not_implemented, {} missing_from_catalog, {} pending_engine_interface",
        report.cases.len(),
        report.failure_count(),
        report.count(oracle_harness::CaseStatus::NotImplemented),
        report.count(oracle_harness::CaseStatus::MissingFromCatalog),
        report.count(oracle_harness::CaseStatus::PendingEngineInterface),
    );

    if let Some(path) = report_path {
        let payload = serde_json::to_string_pretty(&value).expect("report serializes");
        if let Err(err) = std::fs::write(&path, payload) {
            eprintln!("error: cannot write report to {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
        println!("report written to {}", path.display());
    }

    if report.exit_code() != 0 {
        println!("RESULT: FAIL");
        ExitCode::FAILURE
    } else if report.count(oracle_harness::CaseStatus::PendingEngineInterface) > 0
        || report.count(oracle_harness::CaseStatus::NotImplemented) > 0
    {
        println!(
            "RESULT: INCOMPLETE — fixture/catalog readiness only; no numeric Rust-vs-R comparison was executed"
        );
        ExitCode::SUCCESS
    } else {
        println!("RESULT: PASS — all available numeric comparisons completed within tolerance");
        ExitCode::SUCCESS
    }
}

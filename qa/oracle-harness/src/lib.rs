//! Independent R-vs-Rust oracle harness (Charter B.5).
//!
//! The harness loads fixture JSON files produced by `tools/oracle_r/`,
//! cross-checks them against the live engine method catalog exposed by
//! `stat-ffi`, and writes a machine-readable report with honest per-case
//! statuses. Differential numeric comparison activates in a follow-up once
//! the CORE C1 runtime exposes `run_method`/`Job` on `main`; this build
//! reports that fact instead of claiming comparisons it cannot perform.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub const HARNESS_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Per-fixture outcome. Nothing here is a fake pass: every state maps to a
/// concrete, documented condition of the engine or of the fixture set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseStatus {
    /// Catalog marks the method `planned`; running it would honestly return
    /// `E_METHOD_NOT_IMPLEMENTED`. Not a failure (Charter A.7.4).
    NotImplemented,
    /// Fixture references a method id that is absent from the catalog.
    /// Reported for the CORE full-catalog C1 Definition of Done; not a
    /// harness failure.
    MissingFromCatalog,
    /// Catalog marks the method `implemented`, but this engine build does
    /// not yet expose the `run_method` entry point the harness needs for a
    /// differential comparison (CORE C1 runtime pending on `main`).
    PendingEngineInterface,
    /// The fixture itself is malformed. This is a failure.
    InvalidFixture,
    /// The engine catalog is malformed (unknown status value). Failure.
    InvalidCatalog,
}

impl CaseStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotImplemented => "not_implemented",
            Self::MissingFromCatalog => "missing_from_catalog",
            Self::PendingEngineInterface => "pending_engine_interface",
            Self::InvalidFixture => "invalid_fixture",
            Self::InvalidCatalog => "invalid_catalog",
        }
    }

    /// Planned methods and an unavailable runtime entry point are honest
    /// capability states. A fixture whose method is absent from the frozen
    /// catalog is a contract failure, as are malformed fixtures/catalogs.
    pub fn is_failure(self) -> bool {
        matches!(
            self,
            Self::MissingFromCatalog | Self::InvalidFixture | Self::InvalidCatalog
        )
    }
}

/// The subset of a fixture the harness needs. Full envelope validation
/// against `contracts/v1/oracle-fixture.schema.json` is performed separately
/// by `scripts/check_contract_schema.py`; this parser fails fast on the
/// fields the harness itself depends on.
#[derive(Debug, Clone, PartialEq)]
pub struct FixtureCase {
    pub relative_path: String,
    pub method_id: String,
    pub profile: Option<String>,
    pub seed: Option<u64>,
    pub has_expected: bool,
}

#[derive(Debug)]
pub struct ParsedFixture {
    pub case: FixtureCase,
    pub expected: Value,
}

#[derive(Debug)]
pub struct RunOptions {
    pub fixtures_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseOutcome {
    pub fixture: String,
    pub method_id: String,
    pub status: CaseStatus,
    pub detail: String,
}

#[derive(Debug)]
pub struct Report {
    pub fixtures_dir: String,
    pub engine: Value,
    pub catalog_size: usize,
    pub cases: Vec<CaseOutcome>,
    pub notes: Vec<String>,
    pub run_error: Option<String>,
}

impl Report {
    pub fn failure_count(&self) -> usize {
        self.cases
            .iter()
            .filter(|c| c.status.is_failure())
            .count()
    }

    pub fn count(&self, status: CaseStatus) -> usize {
        self.cases.iter().filter(|c| c.status == status).count()
    }

    pub fn exit_code(&self) -> i32 {
        if self.run_error.is_some() || self.failure_count() > 0 {
            1
        } else {
            0
        }
    }

    pub fn to_value(&self) -> Value {
        let mut totals = serde_json::json!({
            "cases": self.cases.len(),
            "not_implemented": self.count(CaseStatus::NotImplemented),
            "missing_from_catalog": self.count(CaseStatus::MissingFromCatalog),
            "pending_engine_interface": self.count(CaseStatus::PendingEngineInterface),
            "invalid_fixture": self.count(CaseStatus::InvalidFixture),
            "invalid_catalog": self.count(CaseStatus::InvalidCatalog),
            "failures": self.failure_count(),
        });
        if self.run_error.is_some() {
            totals["failures"] = serde_json::json!(self.failure_count().max(1));
        }
        serde_json::json!({
            "harness_version": HARNESS_VERSION,
            "contract": "1.0",
            "fixtures_dir": self.fixtures_dir,
            "engine": self.engine,
            "catalog_size": self.catalog_size,
            "differential_comparison": {
                "available": false,
                "reason": DIFFERENTIAL_UNAVAILABLE_REASON,
            },
            "totals": totals,
            "run_error": self.run_error,
            "cases": self.cases.iter().map(|c| serde_json::json!({
                "fixture": c.fixture,
                "method_id": c.method_id,
                "status": c.status.as_str(),
                "detail": c.detail,
            })).collect::<Vec<_>>(),
            "notes": self.notes,
        })
    }
}

pub const DIFFERENTIAL_UNAVAILABLE_REASON: &str = "\
engine build on main exposes engine_info/list_methods/new_session only; \
the differential run_method/Job path activates after the CORE C1 runtime \
merges (tracked in docs/progress/platform.md)";

/// Parse one fixture file's contents.
pub fn parse_fixture(relative_path: &str, contents: &str) -> Result<ParsedFixture, String> {
    let value: Value = serde_json::from_str(contents).map_err(|e| format!("invalid JSON: {e}"))?;
    let method_id = value
        .get("method_id")
        .and_then(Value::as_str)
        .ok_or("missing or non-string `method_id`")?
        .to_string();
    if !looks_like_method_id(&method_id) {
        return Err(format!("`method_id` is not a dotted lowercase id: {method_id}"));
    }
    let expected = value.get("expected").cloned().ok_or("missing `expected` object")?;
    if !expected.is_object() {
        return Err("`expected` must be a JSON object".to_string());
    }
    let profile = match value.get("profile") {
        None => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err("`profile` must be a string when present".to_string()),
    };
    let seed = match value.get("seed") {
        None => None,
        Some(v) => {
            let seed = v.as_u64().ok_or("`seed` must be a non-negative integer when present")?;
            Some(seed)
        }
    };
    Ok(ParsedFixture {
        case: FixtureCase {
            relative_path: relative_path.to_string(),
            method_id,
            profile,
            seed,
            has_expected: true,
        },
        expected,
    })
}

/// `<tier>.<family>.<method>` with lowercase snake_case segments.
pub fn looks_like_method_id(id: &str) -> bool {
    let segments: Vec<&str> = id.split('.').collect();
    segments.len() >= 3
        && segments.iter().all(|s| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                && s.starts_with(|c: char| c.is_ascii_lowercase())
        })
}

/// Recursively collect `*.json` fixtures under `dir`, sorted for determinism.
pub fn collect_fixture_paths(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in fs::read_dir(&current)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "json") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Build the catalog map `method_id -> status` from live `stat-ffi` output.
pub fn load_catalog() -> Result<(BTreeMap<String, String>, Value), String> {
    let raw = stat_ffi::list_methods();
    let value: Value =
        serde_json::from_str(&raw).map_err(|e| format!("catalog is not valid JSON: {e}"))?;
    let methods = value
        .get("methods")
        .and_then(Value::as_array)
        .ok_or("catalog `methods` array missing")?;
    let mut map = BTreeMap::new();
    for (index, method) in methods.iter().enumerate() {
        let id = method
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("catalog method #{index} missing string `id`"))?
            .to_string();
        let status = method
            .get("status")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("catalog method `{id}` missing string `status`"))?
            .to_string();
        if status != "implemented" && status != "planned" {
            return Err(format!(
                "catalog method `{id}` has unknown status `{status}` (expected implemented|planned)"
            ));
        }
        if map.insert(id.clone(), status).is_some() {
            return Err(format!("duplicate catalog method id `{id}`"));
        }
    }
    Ok((map, value))
}

pub fn classify(case: &FixtureCase, catalog: &BTreeMap<String, String>) -> CaseOutcome {
    let outcome = |status: CaseStatus, detail: String| CaseOutcome {
        fixture: case.relative_path.clone(),
        method_id: case.method_id.clone(),
        status,
        detail,
    };
    match catalog.get(&case.method_id) {
        None => outcome(
            CaseStatus::MissingFromCatalog,
            "method id required by the fixture is absent from the frozen engine catalog"
                .to_string(),
        ),
        Some(status) if status == "planned" => outcome(
            CaseStatus::NotImplemented,
            "catalog status `planned`; engine would honestly return E_METHOD_NOT_IMPLEMENTED"
                .to_string(),
        ),
        Some(status) if status == "implemented" => outcome(
            CaseStatus::PendingEngineInterface,
            "catalog status `implemented`; differential run awaits run_method entry point"
                .to_string(),
        ),
        Some(status) => outcome(
            CaseStatus::InvalidCatalog,
            format!("catalog status `{status}` is not implemented|planned"),
        ),
    }
}

/// Full run: load engine catalog, discover fixtures, classify every case.
pub fn run(options: &RunOptions) -> Report {
    let fixtures_dir = options.fixtures_dir.clone();
    let display_dir = fixtures_dir.display().to_string();

    let engine_info = stat_ffi::engine_info();
    let engine_value: Value = serde_json::from_str(&engine_info).unwrap_or(Value::Null);

    let mut notes = Vec::new();
    notes.push(format!("differential comparison unavailable: {DIFFERENTIAL_UNAVAILABLE_REASON}"));

    let (catalog, catalog_value) = match load_catalog() {
        Ok(pair) => pair,
        Err(err) => {
            return Report {
                fixtures_dir: display_dir,
                engine: engine_value,
                catalog_size: 0,
                cases: Vec::new(),
                notes,
                run_error: Some(err),
            };
        }
    };
    let catalog_size = catalog.len();

    let paths = match collect_fixture_paths(&fixtures_dir) {
        Ok(paths) => paths,
        Err(err) => {
            let run_error = Some(format!(
                "cannot read fixtures dir `{display_dir}` ({err}); generate fixtures first with tools/oracle_r/generate_fixtures.R"
            ));
            return Report {
                fixtures_dir: display_dir,
                engine: engine_value,
                catalog_size,
                cases: Vec::new(),
                notes,
                run_error,
            };
        }
    };

    if paths.is_empty() {
        return Report {
            fixtures_dir: display_dir,
            engine: engine_value,
            catalog_size,
            cases: Vec::new(),
            notes,
            run_error: Some("fixture directory contains no JSON cases; zero-case runs are not valid oracle evidence".to_string()),
        };
    }

    let mut cases = Vec::new();
    for path in &paths {
        let relative = path
            .strip_prefix(&fixtures_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let outcome = match fs::read_to_string(path) {
            Err(err) => CaseOutcome {
                fixture: relative,
                method_id: String::new(),
                status: CaseStatus::InvalidFixture,
                detail: format!("unreadable fixture: {err}"),
            },
            Ok(contents) => match parse_fixture(&relative, &contents) {
                Err(err) => CaseOutcome {
                    fixture: relative,
                    method_id: String::new(),
                    status: CaseStatus::InvalidFixture,
                    detail: err,
                },
                Ok(parsed) => classify(&parsed.case, &catalog),
            },
        };
        cases.push(outcome);
    }

    if cases.is_empty() {
        notes.push(
            "no fixture JSON files found; honest zero-case run (not a comparison claim)"
                .to_string(),
        );
    }
    let planned: Vec<&str> = catalog
        .iter()
        .filter(|(_, status)| status == "planned")
        .map(|(id, _)| id.as_str())
        .collect();
    let method_count = catalog_value
        .get("methods")
        .and_then(Value::as_array)
        .map(|m| m.len())
        .unwrap_or(0);
    notes.push(format!(
        "engine catalog: {catalog_size} method(s); {method_count} implemented, {} planned ({})",
        planned.len(),
        planned.join(", ")
    ));

    Report {
        fixtures_dir: display_dir,
        engine: engine_value,
        catalog_size,
        cases,
        notes,
        run_error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before unix epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "oracle-harness-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    const VALID_FIXTURE: &str = r#"{
        "method_id": "general.reg.ols",
        "profile": "neutral",
        "request": {"contract": "1.0", "seed": 0},
        "expected": {"coefficients": [1.0, 2.0]},
        "seed": 0
    }"#;

    #[test]
    fn parses_valid_fixture() {
        let parsed = parse_fixture("general.reg.ols/case.json", VALID_FIXTURE).expect("valid");
        assert_eq!(parsed.case.method_id, "general.reg.ols");
        assert_eq!(parsed.case.profile.as_deref(), Some("neutral"));
        assert_eq!(parsed.case.seed, Some(0));
        assert!(parsed.case.has_expected);
        assert!(parsed.expected.is_object());
    }

    #[test]
    fn rejects_malformed_fixtures() {
        assert!(parse_fixture("x.json", "not json").is_err());
        assert!(parse_fixture("x.json", r#"{"expected": {}}"#).is_err());
        assert!(parse_fixture("x.json", r#"{"method_id": "a"}"#).is_err());
        assert!(
            parse_fixture("x.json", r#"{"method_id": "general.reg.ols"}"#).is_err(),
            "missing expected must fail"
        );
        assert!(
            parse_fixture("x.json", r#"{"method_id": "Bad Id", "expected": {}}"#).is_err(),
            "non-conforming method id must fail"
        );
        assert!(
            parse_fixture(
                "x.json",
                r#"{"method_id": "general.reg.ols", "expected": {}, "seed": -3}"#
            )
            .is_err(),
            "negative seed must fail"
        );
    }

    #[test]
    fn method_id_format_check() {
        assert!(looks_like_method_id("general.ttest.independent"));
        assert!(looks_like_method_id("sem.cb.cbsem_ml"));
        assert!(!looks_like_method_id("general.ttest"));
        assert!(!looks_like_method_id("general..ttest"));
        assert!(!looks_like_method_id("General.ttest.one_sample"));
        assert!(!looks_like_method_id("general.ttest.one-sample"));
    }

    #[test]
    fn classification_covers_all_states() {
        let mut catalog = BTreeMap::new();
        catalog.insert("general.reg.ols".to_string(), "implemented".to_string());
        catalog.insert("general.ttest.one_sample".to_string(), "planned".to_string());
        catalog.insert("weird.status".to_string(), "banana".to_string());

        let case = |id: &str| FixtureCase {
            relative_path: format!("{id}.json"),
            method_id: id.to_string(),
            profile: None,
            seed: None,
            has_expected: true,
        };

        let pending = classify(&case("general.reg.ols"), &catalog);
        assert_eq!(pending.status, CaseStatus::PendingEngineInterface);
        assert!(!pending.status.is_failure());

        let planned = classify(&case("general.ttest.one_sample"), &catalog);
        assert_eq!(planned.status, CaseStatus::NotImplemented);
        assert!(!planned.status.is_failure());

        let missing = classify(&case("causal.did.event_study"), &catalog);
        assert_eq!(missing.status, CaseStatus::MissingFromCatalog);
        assert!(!missing.status.is_failure());

        let invalid = classify(&case("weird.status"), &catalog);
        assert_eq!(invalid.status, CaseStatus::InvalidCatalog);
        assert!(invalid.status.is_failure());
    }

    #[test]
    fn engine_catalog_loads_and_is_consistent() {
        let (catalog, value) = load_catalog().expect("live catalog must parse");
        assert!(!catalog.is_empty());
        assert_eq!(value["contract"], "1.0");
        let info: Value = serde_json::from_str(&stat_ffi::engine_info()).expect("engine_info JSON");
        assert_eq!(info["contract_version"], "1.0");
        for id in info["methods_implemented"].as_array().expect("array") {
            let id = id.as_str().expect("string id");
            assert_eq!(catalog.get(id).map(String::as_str), Some("implemented"));
        }
        for id in info["methods_planned"].as_array().expect("array") {
            let id = id.as_str().expect("string id");
            assert_eq!(catalog.get(id).map(String::as_str), Some("planned"));
        }
    }

    #[test]
    fn run_over_fixture_tree_is_deterministic_and_honest() {
        let dir = temp_dir("tree");
        let nested = dir.join("general.reg.ols");
        fs::create_dir_all(&nested).expect("nested dir");
        fs::write(nested.join("nist_longley.json"), VALID_FIXTURE).expect("write fixture");
        fs::write(dir.join("bad.json"), "{ not json").expect("write bad fixture");

        let options = RunOptions {
            fixtures_dir: dir.clone(),
        };
        let report = run(&options);
        assert_eq!(report.cases.len(), 2);
        assert_eq!(report.failure_count(), 1, "malformed fixture must fail");
        let statuses: Vec<CaseStatus> = report.cases.iter().map(|c| c.status).collect();
        assert!(statuses.contains(&CaseStatus::InvalidFixture));
        assert!(report.exit_code() == 1);

        // Deterministic ordering: sorted paths, stable report.
        let again = run(&options);
        assert_eq!(report.cases, again.cases);

        let value = report.to_value();
        assert_eq!(value["totals"]["cases"], 2);
        assert_eq!(value["totals"]["failures"], 1);
        assert_eq!(value["differential_comparison"]["available"], false);

        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn missing_fixtures_dir_is_an_explicit_run_error() {
        let options = RunOptions {
            fixtures_dir: std::env::temp_dir().join("oracle-harness-definitely-missing-dir"),
        };
        let report = run(&options);
        assert!(report.run_error.is_some());
        assert_eq!(report.exit_code(), 1);
    }

    #[test]
    fn missing_catalog_method_is_a_contract_failure() {
        let case = FixtureCase {
            relative_path: "general/unknown.json".to_string(),
            method_id: "general.unknown.method".to_string(),
            profile: Some("neutral".to_string()),
            seed: Some(0),
            has_expected: true,
        };
        let outcome = classify(&case, &BTreeMap::new());
        assert_eq!(outcome.status, CaseStatus::MissingFromCatalog);
        assert!(outcome.status.is_failure());
    }

    #[test]
    fn empty_fixtures_dir_is_a_run_failure() {
        let dir = temp_dir("empty");
        let report = run(&RunOptions {
            fixtures_dir: dir.clone(),
        });
        assert!(report.run_error.is_some());
        assert_eq!(report.cases.len(), 0);
        assert_eq!(report.exit_code(), 1);
        fs::remove_dir_all(&dir).expect("cleanup");
    }
}

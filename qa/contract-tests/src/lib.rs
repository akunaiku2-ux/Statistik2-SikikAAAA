//! Runtime contract checks against the live `stat-ffi` JSON surface
//! (Charter B.6). These tests exercise *real* engine output — the same
//! strings Android receives through the bridge — and enforce Charter
//! invariants that hold today:
//!
//! * JSON shapes required by `contracts/v1/statforge.schema.json`
//!   (schema documents themselves are validated in Python by
//!   `scripts/validate_engine_outputs.py` against the emitted files);
//! * catalog/engine_info cross-consistency;
//! * unique, well-formed method ids with allowed tiers/statuses/profiles;
//! * no `"panicked at"` leakage in any bridge string;
//! * distinct session identifiers.
//!
//! Checks that require `run_method`/`Job`/`validate_request` (planned-method
//! error codes, seed determinism, <=1 s cancellation, error envelope codes)
//! activate in a follow-up once the CORE C1 runtime merges into `main`;
//! they are tracked in `docs/progress/platform-traceability.md` and are NOT
//! simulated here.

use std::collections::{BTreeMap, BTreeSet};

use oracle_harness::looks_like_method_id;
use serde_json::Value;

pub const ALLOWED_TIERS: [&str; 5] = ["general", "econ", "causal", "sem", "script"];
pub const ALLOWED_STATUSES: [&str; 2] = ["implemented", "planned"];
pub const ALLOWED_PROFILES: [&str; 5] = ["neutral", "spss", "stata", "eviews", "smartpls"];
pub const PANIC_MARKER: &str = "panicked at";

/// Raw `engine_info()` string exactly as the bridge would ship it.
pub fn engine_info_raw() -> String {
    statforge::engine_info()
}

/// Raw `list_methods()` string exactly as the bridge would ship it.
pub fn catalog_raw() -> String {
    statforge::list_methods()
}

pub fn engine_info() -> Value {
    serde_json::from_str(&engine_info_raw()).expect("engine_info must be valid JSON")
}

pub fn catalog() -> Value {
    serde_json::from_str(&catalog_raw()).expect("list_methods must be valid JSON")
}

pub fn session_probe() -> Value {
    let first = statforge::new_session();
    let second = statforge::new_session();
    let id_a = first.session_id();
    let id_b = second.session_id();
    let distinct = id_a != id_b;
    let non_empty = !id_a.is_empty() && !id_b.is_empty();
    serde_json::json!({
        "session_ids": [id_a, id_b],
        "distinct": distinct,
        "non_empty": non_empty,
    })
}

fn as_str_list<'a>(value: &'a Value, field: &str, violations: &mut Vec<String>) -> Vec<&'a str> {
    match value.get(field).and_then(Value::as_array) {
        Some(items) => {
            let mut out = Vec::new();
            for (index, item) in items.iter().enumerate() {
                match item.as_str() {
                    Some(text) => out.push(text),
                    None => violations.push(format!(
                        "`{field}`[{index}] is not a string in engine output"
                    )),
                }
            }
            out
        }
        None => {
            violations.push(format!("`{field}` missing or not an array"));
            Vec::new()
        }
    }
}

/// Invariants over the method catalog alone. Returns human-readable
/// violations; an empty vector means the catalog conforms.
pub fn catalog_violations(catalog: &Value) -> Vec<String> {
    let mut violations = Vec::new();
    if catalog.get("contract").and_then(Value::as_str) != Some("1.0") {
        violations.push("catalog `contract` must be the string \"1.0\"".to_string());
    }
    let Some(methods) = catalog.get("methods").and_then(Value::as_array) else {
        violations.push("catalog `methods` missing or not an array".to_string());
        return violations;
    };
    if methods.is_empty() {
        violations.push("catalog `methods` must not be empty".to_string());
    }

    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (index, method) in methods.iter().enumerate() {
        let where_ = format!("methods[{index}]");
        let Some(id) = method.get("id").and_then(Value::as_str) else {
            violations.push(format!("{where_}: missing string `id`"));
            continue;
        };
        if !looks_like_method_id(id) {
            violations.push(format!(
                "{where_}: id `{id}` is not <tier>.<family>.<method> lowercase snake_case"
            ));
        }
        if !seen.insert(id) {
            violations.push(format!("duplicate method id `{id}`"));
        }
        let tier = method.get("tier").and_then(Value::as_str);
        if !tier.is_some_and(|t| ALLOWED_TIERS.contains(&t)) {
            violations.push(format!(
                "{where_} (`{id}`): tier {tier:?} not in {ALLOWED_TIERS:?}"
            ));
        }
        let status = method.get("status").and_then(Value::as_str);
        if !status.is_some_and(|s| ALLOWED_STATUSES.contains(&s)) {
            violations.push(format!(
                "{where_} (`{id}`): status {status:?} not in {ALLOWED_STATUSES:?}"
            ));
        }
        for field in [
            "title_id",
            "title_en",
            "description_id",
            "description_en",
            "family",
        ] {
            match method.get(field).and_then(Value::as_str) {
                Some(text) if !text.is_empty() => {}
                _ => violations.push(format!(
                    "{where_} (`{id}`): `{field}` must be a non-empty string"
                )),
            }
        }
        if let Some(profiles) = method.get("profiles_supported").and_then(Value::as_array) {
            for profile in profiles {
                let profile = profile.as_str();
                if !profile.is_some_and(|p| ALLOWED_PROFILES.contains(&p)) {
                    violations.push(format!(
                        "{where_} (`{id}`): unsupported profile {profile:?}"
                    ));
                }
            }
        } else {
            violations.push(format!(
                "{where_} (`{id}`): `profiles_supported` must be an array"
            ));
        }
        for field in ["slots", "options", "references"] {
            if !method.get(field).is_some_and(Value::is_array) {
                violations.push(format!("{where_} (`{id}`): `{field}` must be an array"));
            }
        }
        if !method.get("supports_canvas").is_some_and(Value::is_boolean) {
            violations.push(format!(
                "{where_} (`{id}`): `supports_canvas` must be a boolean"
            ));
        }
    }
    violations
}

/// Exact frozen method IDs derived from Charter A.8. CORE may add IDs,
/// but the existing registry entries must remain present in the live catalog.
pub fn method_registry_ids() -> BTreeSet<String> {
    let value: Value =
        serde_json::from_str(include_str!("../../../contracts/v1/method-registry.json"))
            .expect("Charter A.8 method registry must be valid JSON");
    value["methods"]
        .as_array()
        .expect("method registry must contain a methods array")
        .iter()
        .map(|item| {
            item.as_str()
                .expect("registry IDs must be strings")
                .to_string()
        })
        .collect()
}

/// Every frozen A.8 ID must be represented in the live engine catalog.
pub fn registry_violations(catalog: &Value) -> Vec<String> {
    let required = method_registry_ids();
    let actual: BTreeSet<String> = catalog
        .get("methods")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|method| method.get("id").and_then(Value::as_str).map(str::to_string))
        .collect();
    required
        .difference(&actual)
        .map(|id| format!("Charter A.8 method {id} is missing from the live catalog"))
        .collect()
}
/// Invariants tying `engine_info()` to the catalog.
pub fn engine_info_violations(info: &Value, catalog: &Value) -> Vec<String> {
    let mut violations = Vec::new();
    if info.get("contract_version").and_then(Value::as_str) != Some("1.0") {
        violations.push("engine_info `contract_version` must be \"1.0\"".to_string());
    }
    match info.get("engine_version").and_then(Value::as_str) {
        Some(v) if !v.is_empty() => {}
        _ => violations.push("engine_info `engine_version` must be a non-empty string".to_string()),
    }
    if info.get("git_sha").is_none() {
        violations.push("engine_info `git_sha` missing".to_string());
    }

    let implemented = as_str_list(info, "methods_implemented", &mut violations);
    let planned = as_str_list(info, "methods_planned", &mut violations);

    let catalog_statuses: BTreeMap<String, String> = catalog
        .get("methods")
        .and_then(Value::as_array)
        .map(|methods| {
            methods
                .iter()
                .filter_map(|m| {
                    Some((
                        m.get("id")?.as_str()?.to_string(),
                        m.get("status")?.as_str()?.to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();

    let mut claimed: BTreeSet<&str> = BTreeSet::new();
    for id in implemented {
        if !claimed.insert(id) {
            violations.push(format!("`methods_implemented` lists `{id}` twice"));
        }
        match catalog_statuses.get(&id.to_string()) {
            Some(status) if status == "implemented" => {}
            Some(status) => violations.push(format!(
                "engine_info lists `{id}` as implemented but catalog status is `{status}`"
            )),
            None => violations.push(format!(
                "engine_info lists `{id}` as implemented but it is absent from the catalog"
            )),
        }
    }
    for id in planned {
        if !claimed.insert(id) {
            violations.push(format!(
                "`methods_implemented`/`methods_planned` both list `{id}`"
            ));
        }
        match catalog_statuses.get(&id.to_string()) {
            Some(status) if status == "planned" => {}
            Some(status) => violations.push(format!(
                "engine_info lists `{id}` as planned but catalog status is `{status}`"
            )),
            None => violations.push(format!(
                "engine_info lists `{id}` as planned but it is absent from the catalog"
            )),
        }
    }

    // Every catalog entry must be claimed by exactly one engine_info list.
    for (id, status) in &catalog_statuses {
        if !claimed.contains(id.as_str()) {
            violations.push(format!(
                "catalog entry `{id}` (status `{status}`) is not listed in engine_info"
            ));
        }
    }
    violations
}

/// No bridge string may leak a Rust panic message (Charter A.7.1/A.7.6).
pub fn panic_leak_violations(label: &str, raw: &str) -> Vec<String> {
    if raw.contains(PANIC_MARKER) {
        vec![format!(
            "{label} output contains a panic leak (`panicked at`)"
        )]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_satisfies_charter_invariants() {
        let violations = catalog_violations(&catalog());
        assert!(
            violations.is_empty(),
            "catalog violations:\n{}",
            violations.join("\n")
        );
    }

    #[test]
    fn catalog_contains_every_frozen_charter_method_id() {
        let violations = registry_violations(&catalog());
        assert!(
            violations.is_empty(),
            "Charter A.8 registry violations:\n{}",
            violations.join("\n")
        );
    }

    #[test]
    fn registry_checker_detects_a_missing_catalog_id() {
        let id = method_registry_ids()
            .into_iter()
            .next()
            .expect("non-empty registry");
        let broken = serde_json::json!({"contract": "1.0", "methods": []});
        let violations = registry_violations(&broken);
        assert!(violations.iter().any(|v| v.contains(&id)), "{violations:?}");
    }
    #[test]
    fn engine_info_matches_catalog_bidirectionally() {
        let info = engine_info();
        let cat = catalog();
        let violations = engine_info_violations(&info, &cat);
        assert!(
            violations.is_empty(),
            "engine_info violations:\n{}",
            violations.join("\n")
        );
    }

    #[test]
    fn bridge_strings_never_leak_panics() {
        for (label, raw) in [
            ("engine_info", engine_info_raw()),
            ("list_methods", catalog_raw()),
        ] {
            let violations = panic_leak_violations(label, &raw);
            assert!(violations.is_empty(), "{violations:?}");
        }
    }

    #[test]
    fn sessions_are_distinct_and_named() {
        let probe = session_probe();
        assert_eq!(probe["distinct"], true, "session ids must differ");
        assert_eq!(probe["non_empty"], true, "session ids must be non-empty");
    }

    #[test]
    fn catalog_violation_detector_actually_detects() {
        // Self-check of the checker itself (test double, source set only).
        let broken = serde_json::json!({
            "contract": "2.0",
            "methods": [
                {"id": "Bad.Id", "tier": "nope", "status": "maybe"},
                {"id": "Bad.Id", "tier": "general", "status": "implemented"}
            ]
        });
        let violations = catalog_violations(&broken);
        assert!(violations.iter().any(|v| v.contains("contract")));
        assert!(violations.iter().any(|v| v.contains("not <tier>")));
        assert!(violations.iter().any(|v| v.contains("duplicate")));
        assert!(violations.iter().any(|v| v.contains("status")));
        assert!(violations.iter().any(|v| v.contains("title_id")));
    }

    #[test]
    fn engine_info_checker_detects_mismatches() {
        let info = serde_json::json!({
            "contract_version": "1.0",
            "engine_version": "0.1.0",
            "git_sha": "abc",
            "methods_implemented": ["general.reg.ols"],
            "methods_planned": []
        });
        let cat = serde_json::json!({
            "contract": "1.0",
            "methods": [{
                "id": "general.reg.ols", "tier": "general", "family": "reg",
                "title_id": "t", "title_en": "t", "description_id": "d", "description_en": "d",
                "status": "planned", "profiles_supported": [], "slots": [], "options": [],
                "references": [], "supports_canvas": false
            }]
        });
        let violations = engine_info_violations(&info, &cat);
        assert!(
            violations
                .iter()
                .any(|v| v.contains("as implemented but catalog status is `planned`")),
            "{violations:?}"
        );
    }
}

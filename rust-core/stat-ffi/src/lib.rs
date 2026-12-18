//! UniFFI boundary for StatForge. All bridge values are UTF-8 JSON strings.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

uniffi::setup_scaffolding!();

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

#[derive(uniffi::Object)]
pub struct Session {
    id: String,
}

#[uniffi::export]
impl Session {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        let sequence = NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed);
        Arc::new(Self { id: format!("session-{sequence}") })
    }

    pub fn session_id(&self) -> String {
        self.id.clone()
    }
}

#[uniffi::export]
pub fn engine_info() -> String {
    serde_json::json!({
        "engine_version": env!("CARGO_PKG_VERSION"),
        "contract_version": "1.0",
        "git_sha": option_env!("GITHUB_SHA").unwrap_or("unknown"),
        "methods_implemented": ["general.descriptives.summary"],
        "methods_planned": ["general.reg.ols"]
    }).to_string()
}

#[uniffi::export]
pub fn list_methods() -> String {
    serde_json::json!({
        "contract": "1.0",
        "methods": [{
            "id": "general.descriptives.summary",
            "tier": "general",
            "family": "descriptives",
            "title_id": "Statistik deskriptif",
            "title_en": "Descriptive statistics",
            "description_id": "Ringkasan statistik untuk observasi numerik yang valid.",
            "description_en": "Summary statistics for valid numeric observations.",
            "status": "implemented",
            "profiles_supported": ["neutral", "spss", "stata", "eviews", "smartpls"],
            "slots": [],
            "options": [],
            "references": [],
            "supports_canvas": false
        }, {
            "id": "general.reg.ols",
            "tier": "general",
            "family": "regression",
            "title_id": "Regresi linear OLS",
            "title_en": "Ordinary least squares regression",
            "description_id": "Estimasi regresi linear dengan dekomposisi SVD dan pemeriksaan rank.",
            "description_en": "Linear regression estimated with SVD and rank checks.",
            "status": "planned",
            "profiles_supported": ["neutral", "spss", "stata", "eviews"],
            "slots": [],
            "options": [],
            "references": [],
            "supports_canvas": false
        }]
    }).to_string()
}

#[uniffi::export]
pub fn new_session() -> Arc<Session> {
    Session::new()
}

#[cfg(test)]
mod tests {
    use super::{engine_info, list_methods, new_session};
    use serde_json::Value;

    #[test]
    fn engine_info_obeys_json_string_contract() {
        let value: Value = serde_json::from_str(&engine_info()).expect("valid JSON");
        assert_eq!(value["contract_version"], "1.0");
        assert_eq!(value["methods_implemented"][0], "general.descriptives.summary");
    }

    #[test]
    fn method_catalog_is_valid_json_and_marks_planned_methods() {
        let value: Value = serde_json::from_str(&list_methods()).expect("valid JSON");
        assert_eq!(value["contract"], "1.0");
        assert_eq!(value["methods"][0]["status"], "implemented");
        assert_eq!(value["methods"][1]["status"], "planned");
    }

    #[test]
    fn session_ids_are_distinct() {
        assert_ne!(new_session().session_id(), new_session().session_id());
    }
}

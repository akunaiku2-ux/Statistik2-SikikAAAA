//! UniFFI JSON-string bridge for the StatForge Rust engine.
//!
//! All public bridge operations return UTF-8 JSON strings except object
//! handles and the cancellation command. Panics are contained at the bridge.

use serde_json::{Value, json};
use stat_data::{Dataset, NumericColumn};
use stat_engine::{EngineError, descriptive_summary, ordinary_least_squares};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

uniffi::setup_scaffolding!();

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

const METHOD_IDS: &[&str] = &[
    "general.descriptives.summary",
    "general.descriptives.explore",
    "general.crosstabs.association",
    "general.assumptions.shapiro_wilk",
    "general.assumptions.ks_lilliefors",
    "general.assumptions.levene",
    "general.assumptions.bartlett",
    "general.ttest.one_sample",
    "general.ttest.independent",
    "general.ttest.paired",
    "general.anova.oneway",
    "general.anova.twoway",
    "general.anova.ancova",
    "general.anova.manova",
    "general.posthoc.tukey",
    "general.posthoc.bonferroni",
    "general.posthoc.games_howell",
    "general.nonpar.mann_whitney",
    "general.nonpar.wilcoxon",
    "general.nonpar.kruskal_wallis",
    "general.nonpar.friedman",
    "general.corr.pearson",
    "general.corr.spearman",
    "general.corr.kendall_tau_b",
    "general.corr.partial",
    "general.reliability.cronbach_alpha",
    "general.reliability.mcdonald_omega",
    "general.dimred.efa",
    "general.dimred.pca",
    "general.cluster.kmeans",
    "general.cluster.hierarchical",
    "general.discriminant.lda",
    "general.reg.ols",
    "general.reg.logit_binary",
    "general.reg.logit_multinomial",
    "general.reg.ordinal",
    "general.glm.poisson",
    "general.glm.negbin",
    "general.mixed.lmm",
    "general.survival.kaplan_meier",
    "general.survival.cox",
    "general.diag.roc_auc",
    "econ.ts.unitroot_adf",
    "econ.ts.unitroot_pp",
    "econ.ts.unitroot_kpss",
    "econ.ts.unitroot_zivot_andrews",
    "econ.ts.filter_hp",
    "econ.ts.stl",
    "econ.ts.lag_selection",
    "econ.ts.arima",
    "econ.ts.sarimax",
    "econ.ts.ardl_bounds",
    "econ.ts.coint_engle_granger",
    "econ.ts.coint_johansen",
    "econ.ts.var",
    "econ.ts.svar",
    "econ.ts.vecm",
    "econ.ts.granger",
    "econ.ts.garch",
    "econ.ts.egarch",
    "econ.ts.gjr_garch",
    "econ.ts.forecast_eval",
    "econ.diag.breusch_godfrey",
    "econ.diag.arch_lm",
    "econ.diag.jarque_bera",
    "econ.diag.chow",
    "econ.diag.quandt_andrews",
    "econ.diag.bai_perron",
    "econ.diag.cusum",
    "econ.diag.cusumsq",
    "econ.panel.pooled_ols",
    "econ.panel.fixed_effects",
    "econ.panel.random_effects",
    "econ.panel.first_difference",
    "econ.panel.specification_tests",
    "econ.panel.hdfe",
    "econ.panel.iv_2sls",
    "econ.panel.gmm_ab_diff",
    "econ.panel.gmm_ab_sys",
    "econ.micro.margins",
    "econ.micro.tobit",
    "econ.micro.heckman_two_step",
    "econ.micro.quantile_regression",
    "econ.post.wald_test",
    "econ.post.lincom",
    "econ.post.nlcom",
    "causal.did.callaway_santanna",
    "causal.did.sun_abraham",
    "causal.did.imputation_borusyak",
    "causal.did.lp_did",
    "causal.did.honest_did",
    "causal.did.event_study",
    "causal.sdid.synthetic_did",
    "causal.matching.psm",
    "causal.matching.aipw",
    "causal.rdd.sharp",
    "causal.rdd.fuzzy",
    "causal.dml.dml",
    "sem.pls.pls_sem",
    "sem.pls.plsc",
    "sem.pls.bootstrap",
    "sem.pls.mediation",
    "sem.pls.moderation",
    "sem.pls.quadratic",
    "sem.pls.higher_order",
    "sem.pls.mga",
    "sem.pls.micom",
    "sem.pls.fimix",
    "sem.pls.copula_endogeneity",
    "sem.pls.plspredict",
    "sem.pls.cvpat",
    "sem.pls.ipma",
    "sem.pls.nca",
    "sem.eval.htmt",
    "sem.eval.fornell_larcker",
    "sem.eval.blindfolding_q2",
    "sem.cb.cbsem_ml",
    "sem.cb.cbsem_mlm",
    "script.run.stata",
    "script.run.spss",
    "script.run.eviews",
];

fn error_value(code: &str, message_id: &str, message_en: &str, details: Value) -> Value {
    json!({
        "code": code,
        "message_id": message_id,
        "message_en": message_en,
        "suggested_actions": [],
        "details": details,
        "technical": message_en
    })
}

fn internal_error() -> Value {
    error_value(
        "E_INTERNAL",
        "Terjadi kesalahan internal pada mesin statistik.",
        "An internal statistical engine error occurred.",
        json!({}),
    )
}

#[derive(Debug, uniffi::Error)]
pub enum BridgeError {
    Failure { error_json: String },
}

impl std::fmt::Display for BridgeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failure { error_json } => formatter.write_str(error_json),
        }
    }
}

impl std::error::Error for BridgeError {}

fn bridge_json<F>(operation: F) -> Result<String, BridgeError>
where
    F: FnOnce() -> Value,
{
    let payload = safe_json(operation);
    let parsed: Value = serde_json::from_str(&payload).unwrap_or_else(|_| internal_error());
    if parsed.get("code").is_some() {
        Err(BridgeError::Failure {
            error_json: payload,
        })
    } else {
        Ok(payload)
    }
}

fn safe_json<F>(operation: F) -> String
where
    F: FnOnce() -> Value,
{
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(value) => value.to_string(),
        Err(_) => internal_error().to_string(),
    }
}

fn dataset_info(dataset: &Dataset) -> Value {
    json!({
        "dataset_id": dataset.id,
        "name": dataset.name,
        "n_rows": dataset.row_count(),
        "n_cols": dataset.columns.len(),
        "revision": dataset.revision,
        "can_undo": dataset.can_undo(),
        "can_redo": dataset.can_redo(),
        "filter_active": false,
        "weight_col": null,
        "split_cols": [],
        "columns": dataset.columns.iter().enumerate().map(|(index, column)| json!({
            "index": index,
            "name": column.name,
            "label": column.name,
            "dtype": "f64",
            "measure": "scale",
            "value_labels": {},
            "user_missing": [],
            "n_missing": column.values.iter().filter(|value| match **value { None => true, Some(number) => !number.is_finite() }).count()
        })).collect::<Vec<_>>()
    })
}

fn sample_dataset(sample_id: &str) -> Option<Dataset> {
    let bytes: &[u8] = match sample_id {
        "sample.survey_likert_pls" => include_bytes!("../samples/survey_likert_pls.json"),
        "sample.panel_econ_did" => include_bytes!("../samples/panel_econ_did.json"),
        "sample.timeseries_finance" => include_bytes!("../samples/timeseries_finance.json"),
        "sample.clinical_experiment" => include_bytes!("../samples/clinical_experiment.json"),
        _ => return None,
    };
    let payload: Value = serde_json::from_slice(bytes).ok()?;
    let id = payload.get("id")?.as_str()?.to_string();
    let name = payload.get("name")?.as_str()?.to_string();
    let columns: Vec<NumericColumn> =
        serde_json::from_value(payload.get("columns")?.clone()).ok()?;
    Dataset::new(id, name, columns).ok()
}

fn sample_catalog() -> Value {
    json!([
        {"id":"sample.survey_likert_pls","title_id":"Survei Likert untuk PLS-SEM","title_en":"Likert survey for PLS-SEM","description_id":"Data sintetis indikator konstruk trust dan loyalty.","description_en":"Synthetic indicators for trust and loyalty constructs.","suitable_for":["sem.pls.pls_sem","sem.eval.htmt","general.reliability.cronbach_alpha"]},
        {"id":"sample.panel_econ_did","title_id":"Panel ekonomi untuk DiD","title_en":"Economic panel for DiD","description_id":"Panel kecil deterministik dengan kelompok perlakuan dan periode.","description_en":"A deterministic small panel with treatment and period indicators.","suitable_for":["causal.did.event_study","causal.did.callaway_santanna","econ.panel.fixed_effects"]},
        {"id":"sample.timeseries_finance","title_id":"Deret waktu finansial","title_en":"Financial time series","description_id":"Deret waktu return dan proksi volatilitas sintetis.","description_en":"Synthetic return series and volatility proxy.","suitable_for":["econ.ts.garch","econ.ts.forecast_eval","econ.ts.unitroot_adf"]},
        {"id":"sample.clinical_experiment","title_id":"Eksperimen klinis","title_en":"Clinical experiment","description_id":"Data skor pre-post dengan kelompok kontrol dan perlakuan.","description_en":"Pre-post score data with control and treatment groups.","suitable_for":["general.ttest.paired","general.anova.oneway","general.reg.ols"]}
    ])
}

fn method_catalog() -> Value {
    let methods: Vec<Value> = METHOD_IDS.iter().map(|id| {
        let tier = id.split('.').next().unwrap_or("general");
        let family = id.split('.').nth(1).unwrap_or("other");
        let implemented = *id == "general.descriptives.summary" || *id == "general.reg.ols";
        let slots = match *id {
            "general.descriptives.summary" => json!([{
                "key":"variables","label_id":"Variabel","label_en":"Variable",
                "accepts":{"measures":["nominal","ordinal","scale"],"dtypes":["f64"]},
                "min":1,"max":1,"required":true
            }]),
            "general.reg.ols" => json!([
                {"key":"dependent","label_id":"Variabel dependen","label_en":"Dependent variable","accepts":{"measures":["scale"],"dtypes":["f64"]},"min":1,"max":1,"required":true},
                {"key":"independent","label_id":"Variabel independen","label_en":"Independent variables","accepts":{"measures":["scale"],"dtypes":["f64"]},"min":1,"max":null,"required":true}
            ]),
            _ => json!([])
        };
        let profiles = if implemented { json!(["neutral"]) } else { json!([]) };
        let title = id.replace(['.', '_'], " ");
        let (title_id,title_en,description_id,description_en) = match *id {
            "general.descriptives.summary" => (
                "Statistik deskriptif".to_string(),
                "Descriptive statistics".to_string(),
                "Ringkasan statistik untuk observasi numerik yang valid.".to_string(),
                "Summary statistics for valid numeric observations.".to_string()
            ),
            "general.reg.ols" => (
                "Regresi linear OLS".to_string(),
                "Ordinary least squares regression".to_string(),
                "Estimasi regresi linear dengan dekomposisi SVD dan pemeriksaan rank.".to_string(),
                "Linear regression estimated with SVD and rank checks.".to_string()
            ),
            _ => (
                format!("Metode {title}"),
                format!("{title} method"),
                "Metode terdaftar; spesifikasi slot, opsi, dan referensi belum difinalisasi.".to_string(),
                "Registered method; slot, option, and reference metadata are not finalized.".to_string()
            )
        };
        json!({
            "id":id,
            "tier":tier,
            "family":family,
            "title_id":title_id,
            "title_en":title_en,
            "description_id":description_id,
            "description_en":description_en,
            "status":if implemented {"implemented"} else {"planned"},
            "profiles_supported":profiles,
            "slots":slots,
            "options":[],
            "references":[],
            "supports_canvas":false
        })
    }).collect();
    json!({"contract":"1.0","methods":methods})
}

#[derive(Debug, Clone, serde::Serialize)]
struct JobSnapshot {
    state: String,
    progress: u8,
    stage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

#[derive(uniffi::Object)]
pub struct Job {
    state: Mutex<JobSnapshot>,
    cancelled: AtomicBool,
}

impl Job {
    fn queued(stage: &str) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(JobSnapshot {
                state: "queued".into(),
                progress: 0,
                stage: stage.into(),
                result: None,
                error: None,
            }),
            cancelled: AtomicBool::new(false),
        })
    }

    fn failed(error: Value) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(JobSnapshot {
                state: "failed".into(),
                progress: 100,
                stage: "failed".into(),
                result: None,
                error: Some(error),
            }),
            cancelled: AtomicBool::new(false),
        })
    }

    fn spawn<F>(stage: &str, operation: F) -> Arc<Self>
    where
        F: FnOnce(&AtomicBool) -> Result<Value, Value> + Send + 'static,
    {
        let job = Self::queued(stage);
        let worker_job = Arc::clone(&job);
        let spawned = thread::Builder::new()
            .name("statforge-job".into())
            .spawn(move || {
                {
                    let mut state = worker_job
                        .state
                        .lock()
                        .unwrap_or_else(|poison| poison.into_inner());
                    if worker_job.cancelled.load(Ordering::Acquire) {
                        state.state = "cancelled".into();
                        state.progress = 100;
                        state.stage = "cancelled".into();
                        state.result = None;
                        state.error = Some(error_value(
                            "E_CANCELLED",
                            "Pekerjaan dibatalkan.",
                            "The job was cancelled.",
                            json!({}),
                        ));
                        return;
                    }
                    state.state = "running".into();
                    state.progress = 10;
                    state.stage = "computing".into();
                }
                let outcome = catch_unwind(AssertUnwindSafe(|| operation(&worker_job.cancelled)))
                    .unwrap_or_else(|_| Err(internal_error()));
                let mut state = worker_job
                    .state
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner());
                if worker_job.cancelled.load(Ordering::Acquire) {
                    state.state = "cancelled".into();
                    state.progress = 100;
                    state.stage = "cancelled".into();
                    state.result = None;
                    state.error = Some(error_value(
                        "E_CANCELLED",
                        "Pekerjaan dibatalkan.",
                        "The job was cancelled.",
                        json!({}),
                    ));
                } else {
                    match outcome {
                        Ok(result) => {
                            state.state = "succeeded".into();
                            state.progress = 100;
                            state.stage = "completed".into();
                            state.result = Some(result);
                            state.error = None;
                        }
                        Err(error) => {
                            state.state = "failed".into();
                            state.progress = 100;
                            state.stage = "failed".into();
                            state.result = None;
                            state.error = Some(error);
                        }
                    }
                }
            });
        if let Err(error) = spawned {
            let mut state = job
                .state
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            state.state = "failed".into();
            state.progress = 100;
            state.stage = "failed".into();
            state.error = Some(error_value(
                "E_INTERNAL",
                "Pekerjaan tidak dapat dimulai.",
                "The job could not be started.",
                json!({"technical":error.to_string()}),
            ));
        }
        job
    }
}

#[uniffi::export]
impl Job {
    pub fn poll(&self) -> String {
        safe_json(|| {
            let state = self
                .state
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            serde_json::to_value(&*state).unwrap_or_else(|_| internal_error())
        })
    }

    pub fn cancel(&self) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let state = self
                .state
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            if state.state == "queued" || state.state == "running" {
                self.cancelled.store(true, Ordering::Release);
            }
        }));
    }
}

fn parse_column_list(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(values)) => values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

fn is_string_array(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::Array(values)) if values.iter().all(Value::is_string))
}

fn execute_request(
    request: Value,
    dataset: Dataset,
    cancelled: &AtomicBool,
) -> Result<Value, Value> {
    if cancelled.load(Ordering::Acquire) {
        return Err(error_value(
            "E_CANCELLED",
            "Pekerjaan dibatalkan.",
            "The job was cancelled.",
            json!({}),
        ));
    }
    let method_id = request
        .get("method_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let profile_value = request.get("profile").and_then(Value::as_str);
    let profile = profile_value.unwrap_or("neutral");
    let seed = request.get("seed").and_then(Value::as_u64).unwrap_or(0);
    if request.get("contract").and_then(Value::as_str) != Some("1.0") {
        return Err(error_value(
            "E_INVALID_REQUEST",
            "Versi kontrak request harus 1.0.",
            "The request contract version must be 1.0.",
            json!({"contract":request.get("contract")}),
        ));
    }
    let roles = request.get("roles");
    match method_id {
        "general.descriptives.summary" => {
            let variables = roles
                .and_then(|value| value.get("variables"))
                .or_else(|| roles.and_then(|value| value.get("variable")));
            let names = parse_column_list(variables);
            if names.len() != 1 {
                return Err(error_value(
                    "E_INVALID_REQUEST",
                    "Pilih tepat satu variabel untuk statistik deskriptif.",
                    "Select exactly one variable for descriptive statistics.",
                    json!({"slot":"variables"}),
                ));
            }
            let index = dataset.column_index(&names[0]).ok_or_else(|| {
                error_value(
                    "E_INVALID_REQUEST",
                    "Variabel tidak ditemukan pada dataset.",
                    "The selected variable was not found in the dataset.",
                    json!({"column":names[0]}),
                )
            })?;
            if cancelled.load(Ordering::Acquire) {
                return Err(error_value(
                    "E_CANCELLED",
                    "Pekerjaan dibatalkan.",
                    "The job was cancelled.",
                    json!({}),
                ));
            }
            let summary = descriptive_summary(&dataset.columns[index]).map_err(|error| {
                let (code, message_id, message_en) = match &error {
                    EngineError::NoValidObservations => (
                        "E_NOT_ENOUGH_OBS",
                        "Tidak ada observasi numerik yang valid.",
                        "No valid numeric observations are available.",
                    ),
                    EngineError::NumericOverflow => (
                        "E_INTERNAL",
                        "Hasil statistik melampaui rentang numerik yang dapat direpresentasikan.",
                        "The descriptive statistics exceed the representable numeric range.",
                    ),
                    EngineError::LinearAlgebra(_) => (
                        "E_INTERNAL",
                        "Perhitungan statistik gagal secara numerik.",
                        "The descriptive calculation failed numerically.",
                    ),
                };
                error_value(
                    code,
                    message_id,
                    message_en,
                    json!({"technical":error.to_string()}),
                )
            })?;
            let rows = vec![
                json!(["N", summary.n]),
                json!(["Missing", summary.missing]),
                json!(["Mean", summary.mean]),
                json!(["Std. deviation", summary.standard_deviation]),
                json!(["Std. error", summary.standard_error]),
                json!(["Median", summary.median]),
                json!(["Q1", summary.q1]),
                json!(["Q3", summary.q3]),
                json!(["IQR", summary.iqr]),
                json!(["Skewness", summary.skewness]),
                json!(["Excess kurtosis", summary.excess_kurtosis]),
            ];
            Ok(json!({
                "contract":"1.0","method_id":method_id,"profile":profile,"seed":seed,
                "engine_version":env!("CARGO_PKG_VERSION"),"options_effective":{},
                "warnings":[],"references":[],
                "blocks":[{
                    "type":"table","id":"descriptives_summary","title":format!("Statistik deskriptif — {}",names[0]),
                    "columns":[{"key":"statistic","label":"Statistic","align":"left","format":"text"},{"key":"value","label":"Value","align":"right","format":"num","decimals":6}],
                    "rows":rows,"notes":["Kuantil menggunakan interpolasi linear type 7; simpangan baku menggunakan penyebut n−1."]
                }]
            }))
        }
        "general.reg.ols" => {
            let dependent_names = parse_column_list(roles.and_then(|value| value.get("dependent")));
            let dependent = dependent_names
                .first()
                .map(String::as_str)
                .unwrap_or_default();
            let independent = parse_column_list(
                roles
                    .and_then(|value| value.get("independent"))
                    .or_else(|| roles.and_then(|value| value.get("predictors"))),
            );
            if dependent.is_empty() || independent.is_empty() {
                return Err(error_value(
                    "E_INVALID_REQUEST",
                    "Tentukan satu variabel dependen dan minimal satu variabel independen.",
                    "Provide one dependent variable and at least one independent variable.",
                    json!({"required_slots":["dependent","independent"]}),
                ));
            }
            let dependent_index = dataset.column_index(dependent).ok_or_else(|| {
                error_value(
                    "E_INVALID_REQUEST",
                    "Variabel dependen tidak ditemukan.",
                    "The dependent variable was not found.",
                    json!({"column":dependent}),
                )
            })?;
            let independent_indices: Vec<usize> = independent
                .iter()
                .map(|name| {
                    dataset.column_index(name).ok_or_else(|| {
                        error_value(
                            "E_INVALID_REQUEST",
                            "Variabel independen tidak ditemukan.",
                            "An independent variable was not found.",
                            json!({"column":name}),
                        )
                    })
                })
                .collect::<Result<_, _>>()?;
            let mut design = Vec::new();
            let mut response = Vec::new();
            for row in 0..dataset.row_count() {
                if cancelled.load(Ordering::Acquire) {
                    return Err(error_value(
                        "E_CANCELLED",
                        "Pekerjaan dibatalkan.",
                        "The job was cancelled.",
                        json!({"row":row}),
                    ));
                }
                let Some(y) =
                    dataset.columns[dependent_index].values[row].filter(|value| value.is_finite())
                else {
                    continue;
                };
                let predictors: Option<Vec<f64>> = independent_indices
                    .iter()
                    .map(|index| {
                        dataset.columns[*index].values[row].filter(|value| value.is_finite())
                    })
                    .collect();
                if let Some(predictors) = predictors {
                    let mut values = Vec::with_capacity(predictors.len() + 1);
                    values.push(1.0);
                    values.extend(predictors);
                    design.push(values);
                    response.push(y);
                }
            }
            if design.len() <= independent_indices.len() {
                return Err(error_value(
                    "E_NOT_ENOUGH_OBS",
                    "Observasi lengkap tidak cukup untuk mengestimasi model.",
                    "There are not enough complete observations to estimate the model.",
                    json!({"n":design.len(),"predictors":independent_indices.len()}),
                ));
            }
            let fit = ordinary_least_squares(&design, &response).map_err(|error| {
                error_value(
                    "E_SINGULAR_MATRIX",
                    "Matriks desain singular atau tidak dapat diestimasi.",
                    "The design matrix is singular or could not be estimated.",
                    json!({"technical":error.to_string()}),
                )
            })?;
            let mut coefficient_rows = vec![json!(["(Intercept)", fit.coefficients[0]])];
            for (name, coefficient) in independent.iter().zip(fit.coefficients.iter().skip(1)) {
                coefficient_rows.push(json!([name, coefficient]));
            }
            Ok(json!({
                "contract":"1.0","method_id":method_id,"profile":profile,"seed":seed,
                "engine_version":env!("CARGO_PKG_VERSION"),"options_effective":{"intercept":true,"missing":"listwise"},
                "warnings":[],"references":[],
                "blocks":[{
                    "type":"table","id":"ols_coefficients","title":"Koefisien regresi OLS",
                    "columns":[{"key":"term","label":"Term","align":"left","format":"text"},{"key":"coefficient","label":"Coefficient","align":"right","format":"num","decimals":8}],
                    "rows":coefficient_rows,"notes":[format!("N = {}; R-squared = {}",response.len(),fit.r_squared.map(|value|value.to_string()).unwrap_or_else(||"null".into()))]
                }]
            }))
        }
        _ => Err(error_value(
            "E_METHOD_NOT_IMPLEMENTED",
            "Metode ini belum tersedia pada mesin statistik.",
            "This method is not yet implemented in the statistical engine.",
            json!({"method_id":method_id}),
        )),
    }
}

#[derive(uniffi::Object)]
pub struct Session {
    id: String,
    datasets: Mutex<HashMap<String, Dataset>>,
}

impl Session {
    fn create() -> Arc<Self> {
        let sequence = NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed);
        Arc::new(Self {
            id: format!("session-{sequence}"),
            datasets: Mutex::new(HashMap::new()),
        })
    }

    fn dataset_error(error: impl std::fmt::Display) -> Value {
        error_value(
            "E_INVALID_REQUEST",
            "Operasi dataset tidak dapat dilakukan.",
            "The dataset operation could not be completed.",
            json!({"technical":error.to_string()}),
        )
    }

    fn register_dataset(&self, dataset: Dataset) -> Value {
        let info = dataset_info(&dataset);
        let mut datasets = self
            .datasets
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if datasets.contains_key(&dataset.id) {
            return error_value(
                "E_INVALID_REQUEST",
                "ID dataset sudah digunakan dalam sesi ini.",
                "The dataset ID is already used in this session.",
                json!({"dataset_id":dataset.id}),
            );
        }
        datasets.insert(dataset.id.clone(), dataset);
        info
    }
}

#[uniffi::export]
impl Session {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        catch_unwind(AssertUnwindSafe(Self::create)).unwrap_or_else(|_| Self::create())
    }

    pub fn session_id(&self) -> String {
        catch_unwind(AssertUnwindSafe(|| self.id.clone()))
            .unwrap_or_else(|_| "session-error".into())
    }

    /// Additive C1 in-memory fixture ingress; file adapters remain in C2.
    pub fn dataset_create_json(&self, dataset_json: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            let payload: Value = match serde_json::from_str(&dataset_json) {
                Ok(value) => value,
                Err(error) => {
                    return error_value(
                        "E_INVALID_REQUEST",
                        "JSON dataset tidak valid.",
                        "Dataset JSON is invalid.",
                        json!({"technical":error.to_string()}),
                    );
                }
            };
            let id = payload
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let name = payload
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let columns: Vec<NumericColumn> = match serde_json::from_value(
                payload.get("columns").cloned().unwrap_or(Value::Null),
            ) {
                Ok(value) => value,
                Err(error) => {
                    return error_value(
                        "E_INVALID_REQUEST",
                        "Format kolom dataset tidak valid.",
                        "Dataset column format is invalid.",
                        json!({"technical":error.to_string()}),
                    );
                }
            };
            match Dataset::new(id, name, columns) {
                Ok(dataset) => self.register_dataset(dataset),
                Err(error) => Self::dataset_error(error),
            }
        })
    }

    pub fn dataset_open(
        &self,
        path: String,
        format: String,
        _options_json: String,
    ) -> Result<String, BridgeError> {
        bridge_json(|| {
            let supported = ["csv", "tsv", "parquet", "sav", "zsav", "dta", "sforge"];
            if !supported.contains(&format.as_str()) {
                return error_value(
                    "E_FILE_FORMAT_UNSUPPORTED",
                    "Format berkas tidak didukung.",
                    "The requested file format is not supported.",
                    json!({"format":format}),
                );
            }
            error_value(
                "E_METHOD_NOT_IMPLEMENTED",
                "Adapter impor berkas dijadwalkan pada fase C2.",
                "File import adapters are scheduled for phase C2.",
                json!({"path":path,"format":format}),
            )
        })
    }

    pub fn load_sample_dataset(&self, sample_id: String) -> Result<String, BridgeError> {
        bridge_json(|| match sample_dataset(&sample_id) {
            Some(dataset) => self.register_dataset(dataset),
            None => error_value(
                "E_DATASET_NOT_FOUND",
                "Dataset contoh tidak ditemukan.",
                "The requested sample dataset was not found.",
                json!({"sample_id":sample_id}),
            ),
        })
    }

    pub fn dataset_rows(
        &self,
        dataset_id: String,
        offset: u64,
        limit: u32,
        cols: Vec<u32>,
    ) -> Result<String, BridgeError> {
        bridge_json(|| {
            if limit == 0 || limit > 10_000 {
                return error_value(
                    "E_INVALID_REQUEST",
                    "Batas baris harus antara 1 dan 10.000.",
                    "Row limit must be between 1 and 10,000.",
                    json!({"limit":limit}),
                );
            }
            let datasets = self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let Some(dataset) = datasets.get(&dataset_id) else {
                return error_value(
                    "E_DATASET_NOT_FOUND",
                    "Dataset tidak ditemukan pada sesi ini.",
                    "The dataset was not found in this session.",
                    json!({"dataset_id":dataset_id}),
                );
            };
            let selected: Vec<usize> = if cols.is_empty() {
                (0..dataset.columns.len()).collect()
            } else {
                cols.iter().map(|index| *index as usize).collect()
            };
            if selected.iter().any(|index| *index >= dataset.columns.len()) {
                return error_value(
                    "E_INVALID_REQUEST",
                    "Indeks kolom berada di luar rentang dataset.",
                    "A requested column index is outside the dataset range.",
                    json!({"columns":cols}),
                );
            }
            let start = usize::try_from(offset)
                .unwrap_or(usize::MAX)
                .min(dataset.row_count());
            let end = start
                .saturating_add(limit as usize)
                .min(dataset.row_count());
            let columns: Vec<Value> = selected
                .iter()
                .map(|index| {
                    let column = &dataset.columns[*index];
                    json!({
                        "index":index,"name":column.name,
                        "values":column.values[start..end],
                        "user_missing_flags":vec![false;end-start]
                    })
                })
                .collect();
            json!({"dataset_id":dataset.id,"revision":dataset.revision,"offset":offset,"row_count":end-start,"columns":columns})
        })
    }

    pub fn dataset_column_profile(
        &self,
        dataset_id: String,
        col: u32,
    ) -> Result<String, BridgeError> {
        bridge_json(|| {
            let datasets = self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let Some(dataset) = datasets.get(&dataset_id) else {
                return error_value(
                    "E_DATASET_NOT_FOUND",
                    "Dataset tidak ditemukan.",
                    "The dataset was not found.",
                    json!({"dataset_id":dataset_id}),
                );
            };
            let Some(column) = dataset.columns.get(col as usize) else {
                return error_value(
                    "E_INVALID_REQUEST",
                    "Indeks kolom tidak valid.",
                    "The column index is invalid.",
                    json!({"column":col}),
                );
            };
            let values: Vec<f64> = column
                .values
                .iter()
                .flatten()
                .copied()
                .filter(|value| value.is_finite())
                .collect();
            let missing = column.values.len() - values.len();
            let mut unique = values.clone();
            unique.sort_by(f64::total_cmp);
            unique.dedup_by(|left, right| *left == *right);
            let stats = descriptive_summary(column).ok();
            let mut bins = vec![0_u64; 16];
            if let (Some(min), Some(max)) = (
                values.iter().copied().reduce(f64::min),
                values.iter().copied().reduce(f64::max),
            ) {
                if max > min {
                    let span = max - min;
                    let scale = max.abs().max(min.abs());
                    for value in &values {
                        let ratio = if span.is_finite() {
                            (*value - min) / span
                        } else {
                            (*value / scale - min / scale) / (max / scale - min / scale)
                        };
                        let bin = ((ratio.clamp(0.0, 1.0) * 16.0).floor() as usize).min(15);
                        bins[bin] += 1;
                    }
                } else if !values.is_empty() {
                    bins[0] = values.len() as u64;
                }
            }
            json!({"dataset_id":dataset_id,"column":col,"missing_count":missing,"n_unique":unique.len(),"stats":stats,"sparkline_bins":bins})
        })
    }

    pub fn dataset_apply(
        &self,
        dataset_id: String,
        op_json: String,
    ) -> Result<String, BridgeError> {
        bridge_json(|| {
            let operation: Value = match serde_json::from_str(&op_json) {
                Ok(value) => value,
                Err(error) => {
                    return error_value(
                        "E_INVALID_REQUEST",
                        "Operasi dataset bukan JSON valid.",
                        "Dataset operation is not valid JSON.",
                        json!({"technical":error.to_string()}),
                    );
                }
            };
            let action = operation
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mut datasets = self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let Some(dataset) = datasets.get_mut(&dataset_id) else {
                return error_value(
                    "E_DATASET_NOT_FOUND",
                    "Dataset tidak ditemukan.",
                    "The dataset was not found.",
                    json!({"dataset_id":dataset_id}),
                );
            };
            let result = match action {
                "rename_column" => {
                    let index = operation
                        .get("column")
                        .and_then(Value::as_u64)
                        .unwrap_or(u64::MAX) as usize;
                    let name = operation
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    dataset.rename_column(index, name)
                }
                "drop_column" => {
                    let index = operation
                        .get("column")
                        .and_then(Value::as_u64)
                        .unwrap_or(u64::MAX) as usize;
                    dataset.drop_column(index)
                }
                "edit_cell" => {
                    let column = operation
                        .get("column")
                        .and_then(Value::as_u64)
                        .unwrap_or(u64::MAX) as usize;
                    let row = operation
                        .get("row")
                        .and_then(Value::as_u64)
                        .unwrap_or(u64::MAX) as usize;
                    let value = match operation.get("value") {
                        Some(Value::Null) | None => None,
                        Some(number) => match number.as_f64() {
                            Some(value) => Some(value),
                            None => {
                                return error_value(
                                    "E_INVALID_REQUEST",
                                    "Nilai sel harus berupa angka atau null.",
                                    "Cell value must be numeric or null.",
                                    json!({}),
                                );
                            }
                        },
                    };
                    dataset.edit_cell(column, row, value)
                }
                _ => {
                    return error_value(
                        "E_METHOD_NOT_IMPLEMENTED",
                        "Operasi ini dijadwalkan untuk fase C2.",
                        "This dataset operation is scheduled for phase C2.",
                        json!({"action":action}),
                    );
                }
            };
            match result {
                Ok(()) => dataset_info(dataset),
                Err(error) => Self::dataset_error(error),
            }
        })
    }

    pub fn dataset_undo(&self, dataset_id: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            let mut datasets = self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let Some(dataset) = datasets.get_mut(&dataset_id) else {
                return error_value(
                    "E_DATASET_NOT_FOUND",
                    "Dataset tidak ditemukan.",
                    "The dataset was not found.",
                    json!({"dataset_id":dataset_id}),
                );
            };
            match dataset.undo() {
                Ok(()) => dataset_info(dataset),
                Err(error) => Self::dataset_error(error),
            }
        })
    }

    pub fn dataset_redo(&self, dataset_id: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            let mut datasets = self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let Some(dataset) = datasets.get_mut(&dataset_id) else {
                return error_value(
                    "E_DATASET_NOT_FOUND",
                    "Dataset tidak ditemukan.",
                    "The dataset was not found.",
                    json!({"dataset_id":dataset_id}),
                );
            };
            match dataset.redo() {
                Ok(()) => dataset_info(dataset),
                Err(error) => Self::dataset_error(error),
            }
        })
    }

    pub fn dataset_save(
        &self,
        dataset_id: String,
        path: String,
        format: String,
    ) -> Result<String, BridgeError> {
        bridge_json(|| {
            let supported = ["csv", "tsv", "parquet", "sav", "zsav", "dta"];
            if !supported.contains(&format.as_str()) {
                return error_value(
                    "E_FILE_FORMAT_UNSUPPORTED",
                    "Format ekspor tidak didukung.",
                    "The requested export format is not supported.",
                    json!({"format":format}),
                );
            }
            if !self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .contains_key(&dataset_id)
            {
                return error_value(
                    "E_DATASET_NOT_FOUND",
                    "Dataset tidak ditemukan.",
                    "The dataset was not found.",
                    json!({"dataset_id":dataset_id}),
                );
            }
            error_value(
                "E_METHOD_NOT_IMPLEMENTED",
                "Adapter ekspor berkas dijadwalkan pada fase C2.",
                "File export adapters are scheduled for phase C2.",
                json!({"path":path,"format":format}),
            )
        })
    }

    pub fn validate_request(&self, request_json: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            let request: Value = match serde_json::from_str(&request_json) {
                Ok(value) => value,
                Err(error) => {
                    return json!({"ok":false,"issues":[{
                        "severity":"error","slot":null,"column":null,"code":"E_INVALID_REQUEST",
                        "message_id":"JSON permintaan tidak valid.","message_en":"Request JSON is invalid.",
                        "fix":null,"technical":error.to_string()
                    }]});
                }
            };
            let mut issues = Vec::new();
            let method = request
                .get("method_id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if request.get("contract").and_then(Value::as_str) != Some("1.0") {
                issues.push(json!({"severity":"error","slot":null,"column":null,"code":"E_INVALID_REQUEST","message_id":"Versi kontrak harus 1.0.","message_en":"Contract version must be 1.0.","fix":null}));
            }
            let profile_value = request.get("profile").and_then(Value::as_str);
            let profile = profile_value.unwrap_or("neutral");
            let method_implemented =
                method == "general.descriptives.summary" || method == "general.reg.ols";
            let profile_known =
                ["neutral", "spss", "stata", "eviews", "smartpls"].contains(&profile);
            let profile_allowed = profile_value.is_some()
                && profile_known
                && (!method_implemented || profile == "neutral");
            if !profile_allowed {
                issues.push(json!({"severity":"error","slot":null,"column":null,"code":"E_INVALID_REQUEST","message_id":"Profil kompatibilitas belum didukung metode ini.","message_en":"This method does not implement the requested compatibility profile.","fix":null}));
            }
            if request.get("seed").and_then(Value::as_u64).is_none() {
                issues.push(json!({"severity":"error","slot":null,"column":null,"code":"E_INVALID_REQUEST","message_id":"Seed deterministik bertipe u64 wajib diisi.","message_en":"A deterministic u64 seed is required.","fix":null}));
            }
            if !request.get("options").is_some_and(Value::is_object) {
                issues.push(json!({"severity":"error","slot":null,"column":null,"code":"E_INVALID_REQUEST","message_id":"Options harus berupa objek JSON.","message_en":"Options must be a JSON object.","fix":null}));
            }
            if !METHOD_IDS.contains(&method) {
                issues.push(json!({"severity":"error","slot":null,"column":null,"code":"E_UNKNOWN_METHOD","message_id":"ID metode tidak dikenal.","message_en":"Unknown method identifier.","fix":null}));
            } else if method != "general.descriptives.summary" && method != "general.reg.ols" {
                issues.push(json!({"severity":"warning","slot":null,"column":null,"code":"E_METHOD_NOT_IMPLEMENTED","message_id":"Metode tercatat tetapi belum diimplementasikan.","message_en":"The method is registered but not implemented yet.","fix":null}));
            }
            let dataset_id = request
                .get("dataset_id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let datasets = self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let dataset = datasets.get(dataset_id);
            if dataset.is_none() {
                issues.push(json!({"severity":"error","slot":null,"column":null,"code":"E_DATASET_NOT_FOUND","message_id":"Dataset tidak ditemukan pada sesi ini.","message_en":"Dataset was not found in this session.","fix":null}));
            }
            if let Some(dataset) = dataset {
                let roles = request.get("roles");
                let mut selected = Vec::new();
                if method == "general.descriptives.summary" {
                    let variables_value = roles
                        .and_then(|value| value.get("variables"))
                        .or_else(|| roles.and_then(|value| value.get("variable")));
                    selected = parse_column_list(variables_value);
                    if !is_string_array(variables_value) || selected.len() != 1 {
                        issues.push(json!({"severity":"error","slot":"variables","column":null,"code":"E_INVALID_REQUEST","message_id":"Pilih tepat satu variabel.","message_en":"Select exactly one variable.","fix":null}));
                    }
                } else if method == "general.reg.ols" {
                    let dependent_value = roles.and_then(|value| value.get("dependent"));
                    let independent_value = roles
                        .and_then(|value| value.get("independent"))
                        .or_else(|| roles.and_then(|value| value.get("predictors")));
                    let dependent = parse_column_list(dependent_value);
                    let independent = parse_column_list(independent_value);
                    if !is_string_array(dependent_value)
                        || !is_string_array(independent_value)
                        || dependent.len() != 1
                        || independent.is_empty()
                    {
                        issues.push(json!({"severity":"error","slot":"dependent/independent","column":null,"code":"E_INVALID_REQUEST","message_id":"OLS memerlukan satu variabel dependen dan minimal satu variabel independen dalam bentuk daftar kolom.","message_en":"OLS requires one dependent and at least one independent variable, each supplied as a column-name list.","fix":null}));
                    }
                    let duplicate_predictor = independent
                        .iter()
                        .enumerate()
                        .any(|(index, name)| independent[..index].contains(name));
                    let overlaps_dependent = dependent
                        .first()
                        .is_some_and(|name| independent.contains(name));
                    if duplicate_predictor || overlaps_dependent {
                        issues.push(json!({"severity":"error","slot":"independent","column":null,"code":"E_INVALID_REQUEST","message_id":"Prediktor OLS tidak boleh duplikat atau sama dengan variabel dependen.","message_en":"OLS predictors must be unique and must not duplicate the dependent variable.","fix":null}));
                    }
                    selected.extend(dependent);
                    selected.extend(independent.iter().cloned());
                }
                for name in &selected {
                    if let Some(index) = dataset.column_index(name) {
                        let column = &dataset.columns[index];
                        if method == "general.reg.ols"
                            && name
                                != &parse_column_list(
                                    roles.and_then(|value| value.get("dependent")),
                                )
                                .first()
                                .cloned()
                                .unwrap_or_default()
                        {
                            let finite: Vec<f64> = column
                                .values
                                .iter()
                                .flatten()
                                .copied()
                                .filter(|value| value.is_finite())
                                .collect();
                            if finite.len() > 1 && finite.iter().all(|value| *value == finite[0]) {
                                issues.push(json!({
                                    "severity":"error","slot":"independent","column":name,"code":"E_ZERO_VARIANCE",
                                    "message_id":"Prediktor memiliki varians nol.","message_en":"The predictor has zero variance.",
                                    "fix":{"action_id":"drop_zero_variance_column","label_id":"Hapus prediktor konstan","label_en":"Drop constant predictor","payload":{"column":name}}
                                }));
                            }
                        }
                    } else {
                        issues.push(json!({"severity":"error","slot":null,"column":name,"code":"E_TYPE_MISMATCH","message_id":"Kolom tidak ditemukan.","message_en":"Column does not exist.","fix":null}));
                    }
                }
            }
            let ok = !issues
                .iter()
                .any(|issue| issue.get("severity").and_then(Value::as_str) == Some("error"));
            json!({"ok":ok,"issues":issues})
        })
    }

    pub fn run_method(&self, request_json: String) -> Arc<Job> {
        match catch_unwind(AssertUnwindSafe(|| {
            let request: Value = match serde_json::from_str(&request_json) {
                Ok(value) => value,
                Err(error) => {
                    return Job::failed(error_value(
                        "E_INVALID_REQUEST",
                        "JSON permintaan tidak valid.",
                        "Request JSON is invalid.",
                        json!({"technical":error.to_string()}),
                    ));
                }
            };
            let validation_json = match self.validate_request(request_json.clone()) {
                Ok(value) => value,
                Err(error) => {
                    return Job::failed(error_value(
                        "E_INVALID_REQUEST",
                        "Validasi request gagal.",
                        "Request validation failed.",
                        json!({"technical":error.to_string()}),
                    ));
                }
            };
            let validation: Value = serde_json::from_str(&validation_json)
                .unwrap_or_else(|_| json!({"ok":false,"issues":[]}));
            if validation.get("ok").and_then(Value::as_bool) != Some(true) {
                let first = validation
                    .get("issues")
                    .and_then(Value::as_array)
                    .and_then(|items| {
                        items.iter().find(|item| {
                            item.get("severity").and_then(Value::as_str) == Some("error")
                        })
                    })
                    .cloned()
                    .unwrap_or(json!({}));
                return Job::failed(error_value(
                    first
                        .get("code")
                        .and_then(Value::as_str)
                        .unwrap_or("E_INVALID_REQUEST"),
                    first
                        .get("message_id")
                        .and_then(Value::as_str)
                        .unwrap_or("Request tidak valid."),
                    first
                        .get("message_en")
                        .and_then(Value::as_str)
                        .unwrap_or("Request is invalid."),
                    json!({"issues":validation.get("issues")}),
                ));
            }
            let dataset_id = request
                .get("dataset_id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let dataset = self
                .datasets
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .get(dataset_id)
                .cloned();
            let Some(dataset) = dataset else {
                return Job::failed(error_value(
                    "E_DATASET_NOT_FOUND",
                    "Dataset tidak ditemukan pada sesi ini.",
                    "Dataset was not found in this session.",
                    json!({"dataset_id":dataset_id}),
                ));
            };
            Job::spawn("queued", move |cancelled| {
                execute_request(request, dataset, cancelled)
            })
        })) {
            Ok(job) => job,
            Err(_) => Job::failed(internal_error()),
        }
    }

    pub fn run_script(
        &self,
        language: String,
        source: String,
        dataset_id_or_empty: String,
    ) -> Arc<Job> {
        match catch_unwind(AssertUnwindSafe(|| {
            let _ = (language, source, dataset_id_or_empty);
            Job::failed(error_value(
                "E_METHOD_NOT_IMPLEMENTED",
                "Interpreter skrip dijadwalkan pada fase C6.",
                "The script interpreter is scheduled for phase C6.",
                json!({}),
            ))
        })) {
            Ok(job) => job,
            Err(_) => Job::failed(internal_error()),
        }
    }

    pub fn model_import(&self, path: String, format: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            if !["splsm", "wf1"].contains(&format.as_str()) {
                return error_value(
                    "E_FILE_FORMAT_UNSUPPORTED",
                    "Format model tidak didukung.",
                    "The model format is not supported.",
                    json!({"format":format}),
                );
            }
            error_value(
                "E_METHOD_NOT_IMPLEMENTED",
                "Impor model dijadwalkan pada fase C5.",
                "Model import is scheduled for phase C5.",
                json!({"path":path,"format":format}),
            )
        })
    }

    pub fn project_save(&self, path: String, project_json: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            error_value(
                "E_METHOD_NOT_IMPLEMENTED",
                "Penyimpanan proyek dijadwalkan pada fase C5.",
                "Project persistence is scheduled for phase C5.",
                json!({"path":path,"project_json_length":project_json.len()}),
            )
        })
    }

    pub fn project_open(&self, path: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            error_value(
                "E_METHOD_NOT_IMPLEMENTED",
                "Pembukaan proyek dijadwalkan pada fase C5.",
                "Project loading is scheduled for phase C5.",
                json!({"path":path}),
            )
        })
    }

    pub fn export_table(&self, table_json: String, format: String) -> Result<String, BridgeError> {
        bridge_json(|| {
            if !["latex_booktabs", "csv", "html"].contains(&format.as_str()) {
                return error_value(
                    "E_FILE_FORMAT_UNSUPPORTED",
                    "Format tabel tidak didukung.",
                    "The table export format is not supported.",
                    json!({"format":format}),
                );
            }
            error_value(
                "E_METHOD_NOT_IMPLEMENTED",
                "Ekspor tabel dijadwalkan pada fase C2/C6.",
                "Table export is scheduled for phase C2/C6.",
                json!({"format":format,"table_json_length":table_json.len()}),
            )
        })
    }
}

#[uniffi::export]
pub fn engine_info() -> String {
    safe_json(|| {
        json!({
            "engine_version":env!("CARGO_PKG_VERSION"),
            "contract_version":"1.0",
            "git_sha":option_env!("GITHUB_SHA").unwrap_or("unknown"),
            "methods_implemented":["general.descriptives.summary","general.reg.ols"],
            "methods_planned":METHOD_IDS.iter().filter(|id|**id!="general.descriptives.summary" && **id!="general.reg.ols").copied().collect::<Vec<_>>()
        })
    })
}

#[uniffi::export]
pub fn list_methods() -> String {
    safe_json(method_catalog)
}

#[uniffi::export]
pub fn list_sample_datasets() -> String {
    safe_json(sample_catalog)
}

#[uniffi::export]
pub fn new_session() -> Arc<Session> {
    Session::new()
}

#[cfg(test)]
mod tests {
    use super::{METHOD_IDS, engine_info, list_methods, list_sample_datasets, new_session};
    use serde_json::Value;

    #[test]
    fn engine_info_obeys_json_string_contract() {
        let value: Value = serde_json::from_str(&engine_info()).expect("valid JSON");
        assert_eq!(value["contract_version"], "1.0");
        assert_eq!(
            value["methods_implemented"].as_array().map(Vec::len),
            Some(2)
        );
    }

    #[test]
    fn method_catalog_contains_the_complete_registry() {
        let value: Value = serde_json::from_str(&list_methods()).expect("valid JSON");
        let methods = value["methods"].as_array().expect("methods array");
        assert_eq!(methods.len(), METHOD_IDS.len());
        assert_eq!(
            methods
                .iter()
                .filter(|method| method["status"] == "implemented")
                .count(),
            2
        );
        let descriptive = methods
            .iter()
            .find(|method| method["id"] == "general.descriptives.summary")
            .expect("descriptive method");
        assert_eq!(descriptive["title_id"], "Statistik deskriptif");
        let ols = methods
            .iter()
            .find(|method| method["id"] == "general.reg.ols")
            .expect("OLS method");
        assert_eq!(ols["title_en"], "Ordinary least squares regression");
        assert_eq!(ols["supports_canvas"], false);
        let planned = methods
            .iter()
            .find(|method| method["status"] == "planned")
            .expect("planned method");
        assert_eq!(
            planned["profiles_supported"].as_array().map(Vec::len),
            Some(0)
        );
    }

    #[test]
    fn sample_catalog_has_the_four_fixed_ids() {
        let value: Value = serde_json::from_str(&list_sample_datasets()).expect("valid JSON");
        assert_eq!(value.as_array().expect("array").len(), 4);
    }

    #[test]
    fn all_four_sample_datasets_are_embedded_and_loadable() {
        let session = new_session();
        for sample_id in [
            "sample.survey_likert_pls",
            "sample.panel_econ_did",
            "sample.timeseries_finance",
            "sample.clinical_experiment",
        ] {
            let info: Value = serde_json::from_str(
                &session
                    .load_sample_dataset(sample_id.into())
                    .expect("embedded sample"),
            )
            .expect("JSON");
            assert_eq!(info["dataset_id"], sample_id);
            assert!(info["n_rows"].as_u64().unwrap_or(0) > 0);
            assert!(info["n_cols"].as_u64().unwrap_or(0) > 0);
        }
    }

    #[test]
    fn column_profile_handles_signed_zero_and_extreme_finite_ranges() {
        let session = new_session();
        session
            .dataset_create_json(
                r#"{"id":"extreme","name":"extreme","columns":[{"name":"zero","values":[-0.0,0.0]},{"name":"wide","values":[-1e308,1e308]}]}"#.into(),
            )
            .expect("dataset create");
        let zero: Value = serde_json::from_str(
            &session
                .dataset_column_profile("extreme".into(), 0)
                .expect("zero profile"),
        )
        .expect("zero profile JSON");
        assert_eq!(zero["n_unique"], 1);
        let wide: Value = serde_json::from_str(
            &session
                .dataset_column_profile("extreme".into(), 1)
                .expect("wide profile"),
        )
        .expect("wide profile JSON");
        let bins = wide["sparkline_bins"].as_array().expect("sparkline bins");
        assert_eq!(
            bins.iter()
                .map(|value| value.as_u64().expect("bin count"))
                .sum::<u64>(),
            2
        );
        assert_eq!(bins.first().and_then(Value::as_u64), Some(1));
        assert_eq!(bins.last().and_then(Value::as_u64), Some(1));
    }

    #[test]
    fn session_can_create_and_page_an_in_memory_dataset() {
        let session = new_session();
        let created:Value=serde_json::from_str(&session.dataset_create_json(r#"{"id":"d1","name":"sample","columns":[{"name":"x","values":[1,2,null]},{"name":"y","values":[2,4,6]}]}"#.into()).expect("dataset create")).expect("JSON");
        assert_eq!(created["n_rows"], 3);
        let rows: Value = serde_json::from_str(
            &session
                .dataset_rows("d1".into(), 1, 1, vec![0])
                .expect("rows"),
        )
        .expect("JSON");
        assert_eq!(rows["row_count"], 1);
        assert_eq!(rows["columns"][0]["values"][0], 2.0);
    }

    #[test]
    fn session_undo_redo_preserves_monotone_revision() {
        let session = new_session();
        session
            .dataset_create_json(
                r#"{"id":"d1","name":"sample","columns":[{"name":"x","values":[1,2]}]}"#.into(),
            )
            .expect("dataset create");
        let renamed: Value = serde_json::from_str(
            &session
                .dataset_apply(
                    "d1".into(),
                    r#"{"action":"rename_column","column":0,"name":"z"}"#.into(),
                )
                .expect("rename"),
        )
        .expect("JSON");
        assert_eq!(renamed["revision"], 1);
        let undone: Value =
            serde_json::from_str(&session.dataset_undo("d1".into()).expect("undo")).expect("JSON");
        assert_eq!(undone["revision"], 2);
        assert_eq!(undone["columns"][0]["name"], "x");
        let redone: Value =
            serde_json::from_str(&session.dataset_redo("d1".into()).expect("redo")).expect("JSON");
        assert_eq!(redone["revision"], 3);
        assert_eq!(redone["columns"][0]["name"], "z");
    }

    #[test]
    fn descriptive_job_reports_unrepresentable_numeric_result() {
        let session = new_session();
        session
            .dataset_create_json(
                r#"{"id":"overflow","name":"overflow","columns":[{"name":"x","values":[-1.7e308,-1.7e308,1.7e308,1.7e308]}]}"#.into(),
            )
            .expect("dataset create");
        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"overflow","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":1}"#;
        let job = session.run_method(request.into());
        let mut state: Value = serde_json::from_str(&job.poll()).expect("JSON");
        for _ in 0..100 {
            if state["state"] == "failed" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            state = serde_json::from_str(&job.poll()).expect("JSON");
        }
        assert_eq!(state["state"], "failed");
        assert_eq!(state["error"]["code"], "E_INTERNAL");
    }

    #[test]
    fn descriptive_job_retains_its_result_after_completion() {
        let session = new_session();
        session
            .dataset_create_json(
                r#"{"id":"d1","name":"sample","columns":[{"name":"x","values":[1,2,3,4]}]}"#.into(),
            )
            .expect("dataset create");
        let job=session.run_method(r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"d1","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":7}"#.into());
        let mut value: Value = serde_json::from_str(&job.poll()).expect("JSON");
        for _ in 0..100 {
            if value["state"] == "succeeded" || value["state"] == "failed" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            value = serde_json::from_str(&job.poll()).expect("JSON");
        }
        assert_eq!(value["state"], "succeeded");
        assert_eq!(value["result"]["method_id"], "general.descriptives.summary");
        assert_eq!(value["result"]["blocks"][0]["rows"][2][1], 2.5);
        assert_eq!(job.poll(), job.poll());
    }

    #[test]
    fn request_guard_rejects_unsupported_ols_profile() {
        let session = new_session();
        session.dataset_create_json(r#"{"id":"d1","name":"line","columns":[{"name":"x","values":[1,2,3,4]},{"name":"y","values":[3,5,7,9]}]}"#.into()).expect("dataset create");
        let request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"d1","profile":"spss","roles":{"dependent":["y"],"independent":["x"]},"options":{},"seed":1}"#;
        let value: Value = serde_json::from_str(
            &session
                .validate_request(request.into())
                .expect("validation response"),
        )
        .expect("JSON");
        assert_eq!(value["ok"], false);
        assert!(
            value["issues"]
                .as_array()
                .expect("issues")
                .iter()
                .any(|issue| issue["message_en"]
                    == "This method does not implement the requested compatibility profile.")
        );
    }

    #[test]
    fn request_guard_rejects_dependent_variable_as_ols_predictor() {
        let session = new_session();
        session.dataset_create_json(r#"{"id":"d1","name":"line","columns":[{"name":"x","values":[1,2,3,4]},{"name":"y","values":[3,5,7,9]}]}"#.into()).expect("dataset create");
        let request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"d1","profile":"neutral","roles":{"dependent":["y"],"independent":["x","y"]},"options":{},"seed":1}"#;
        let value: Value = serde_json::from_str(
            &session
                .validate_request(request.into())
                .expect("validation response"),
        )
        .expect("JSON");
        assert_eq!(value["ok"], false);
        assert!(value["issues"].as_array().expect("issues").iter().any(
            |issue| issue["message_en"] == "OLS predictors must be unique and must not duplicate the dependent variable."
        ));
    }

    #[test]
    fn queued_job_omits_absent_optional_payloads() {
        let job = super::Job::queued("queued");
        let state: Value = serde_json::from_str(&job.poll()).expect("JSON");
        assert_eq!(state["state"], "queued");
        assert!(state.get("result").is_none());
        assert!(state.get("error").is_none());
    }

    #[test]
    fn request_guard_rejects_constant_ols_predictors() {
        let session = new_session();
        session.dataset_create_json(r#"{"id":"d1","name":"constant","columns":[{"name":"x","values":[1,1,1,1]},{"name":"y","values":[2,3,4,5]}]}"#.into()).expect("dataset create");
        let request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"d1","profile":"neutral","roles":{"dependent":["y"],"independent":["x"]},"options":{},"seed":1}"#;
        let value: Value = serde_json::from_str(
            &session
                .validate_request(request.into())
                .expect("validation response"),
        )
        .expect("JSON");
        assert_eq!(value["ok"], false);
        assert!(
            value["issues"]
                .as_array()
                .expect("issues")
                .iter()
                .any(|issue| issue["code"] == "E_ZERO_VARIANCE")
        );
    }

    #[test]
    fn ols_job_executes_through_the_ffi_contract() {
        let session = new_session();
        session.dataset_create_json(r#"{"id":"d1","name":"line","columns":[{"name":"x","values":[1,2,3,4]},{"name":"y","values":[3,5,7,9]}]}"#.into()).expect("dataset create");
        let job=session.run_method(r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"d1","profile":"neutral","roles":{"dependent":["y"],"independent":["x"]},"options":{},"seed":19}"#.into());
        let mut state: Value = serde_json::from_str(&job.poll()).expect("JSON");
        for _ in 0..100 {
            if state["state"] == "succeeded" || state["state"] == "failed" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            state = serde_json::from_str(&job.poll()).expect("JSON");
        }
        assert_eq!(state["state"], "succeeded");
        let intercept = state["result"]["blocks"][0]["rows"][0][1]
            .as_f64()
            .expect("numeric intercept");
        let slope = state["result"]["blocks"][0]["rows"][1][1]
            .as_f64()
            .expect("numeric slope");
        assert!((intercept - 1.0).abs() <= 1.0e-10);
        assert!((slope - 2.0).abs() <= 1.0e-10);
    }

    #[test]
    fn bridge_errors_preserve_machine_readable_error_json() {
        let session = new_session();
        let error = session
            .dataset_rows("missing".into(), 0, 10, vec![])
            .expect_err("missing dataset must fail");
        let json = match error {
            super::BridgeError::Failure { error_json } => error_json,
        };
        let value: Value = serde_json::from_str(&json).expect("error JSON");
        assert_eq!(value["code"], "E_DATASET_NOT_FOUND");
        assert!(value["message_id"].is_string());
        assert!(value["message_en"].is_string());
    }

    #[test]
    fn job_cancellation_is_cooperative_and_persistent() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        let started = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        let worker_started = Arc::clone(&started);
        let worker_release = Arc::clone(&release);
        let job = super::Job::spawn("test", move |cancelled| {
            worker_started.store(true, Ordering::Release);
            while !worker_release.load(Ordering::Acquire) {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            if cancelled.load(Ordering::Acquire) {
                Err(super::error_value(
                    "E_CANCELLED",
                    "Pekerjaan dibatalkan.",
                    "The job was cancelled.",
                    serde_json::json!({}),
                ))
            } else {
                Ok(serde_json::json!({"value":1}))
            }
        });
        for _ in 0..100 {
            if started.load(Ordering::Acquire) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(started.load(Ordering::Acquire));
        job.cancel();
        let pending: Value = serde_json::from_str(&job.poll()).expect("JSON");
        assert_eq!(
            pending["state"], "running",
            "cancel must request cancellation, not claim it completed"
        );
        release.store(true, Ordering::Release);
        let mut state: Value = serde_json::from_str(&job.poll()).expect("JSON");
        for _ in 0..100 {
            if state["state"] == "cancelled" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            state = serde_json::from_str(&job.poll()).expect("JSON");
        }
        assert_eq!(state["state"], "cancelled");
        assert_eq!(job.poll(), job.poll());
    }

    #[test]
    fn invalid_method_returns_a_human_readable_failed_job() {
        let session = new_session();
        session
            .dataset_create_json(
                r#"{"id":"d1","name":"sample","columns":[{"name":"x","values":[1,2]}]}"#.into(),
            )
            .expect("dataset create");
        let job = session.run_method(
            r#"{"contract":"1.0","method_id":"not.a.method","dataset_id":"d1"}"#.into(),
        );
        let mut value: Value = serde_json::from_str(&job.poll()).expect("JSON");
        for _ in 0..100 {
            if value["state"] == "failed" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            value = serde_json::from_str(&job.poll()).expect("JSON");
        }
        let result: Value = serde_json::from_str(&job.poll()).expect("JSON");
        assert_eq!(result["state"], "failed");
    }
}

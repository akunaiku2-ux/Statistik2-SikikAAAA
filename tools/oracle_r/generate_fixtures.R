#!/usr/bin/env Rscript
# Generate deterministic reference fixtures from base R and the official NIST StRD Longley data.
suppressPackageStartupMessages(library(jsonlite))

root <- normalizePath(file.path(dirname(sub("--file=", "", commandArgs(trailingOnly = FALSE)[grep("^--file=", commandArgs(trailingOnly = FALSE))][1])), "..", ".."), mustWork = TRUE)
out_root <- file.path(root, "tools", "oracle_r", "fixtures")
dir.create(out_root, recursive = TRUE, showWarnings = FALSE)

write_fixture <- function(method_id, case_name, request, dataset, expected, source, tolerance = list(abs = 1e-10, rel = 1e-10), extra = list()) {
  target <- file.path(out_root, method_id, paste0(case_name, ".json"))
  dir.create(dirname(target), recursive = TRUE, showWarnings = FALSE)
  fixture <- c(list(
    method_id = method_id,
    profile = request$profile,
    request = request,
    dataset = dataset,
    expected = expected,
    tolerance = tolerance,
    r_session_info = R.version.string,
    seed = request$seed,
    reference_source = source
  ), extra)
  jsonlite::write_json(fixture, target, auto_unbox = TRUE, pretty = TRUE, digits = 17, null = "null", na = "null")
  # jsonlite encodes an empty unnamed R list as [], but Charter A.7.3 requires
  # request.options to remain a JSON object. Preserve that wire-level contract.
  json_text <- paste(readLines(target, warn = FALSE), collapse = "\n")
  json_text <- gsub('"options": []', '"options": {}', json_text, fixed = TRUE)
  writeLines(json_text, target, useBytes = TRUE)
  cat(sprintf("WROTE %s\n", substring(target, nchar(root) + 2)))
}

# NIST Longley: download the primary ASCII dataset and parse its documented data block.
nist_url <- "https://itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat"
nist_file <- tempfile(fileext = ".dat")
download.file(nist_url, nist_file, mode = "wb", quiet = TRUE)
longley <- read.table(nist_file, skip = 60, nrows = 16, header = FALSE,
                      col.names = c("y", paste0("x", 1:6)))
stopifnot(nrow(longley) == 16L, ncol(longley) == 7L)
fit <- stats::lm(y ~ ., data = longley)
fit_summary <- summary(fit)
nist_certified <- list(
  coefficients = c(-3482258.63459582, 15.0618722713733, -0.0358191792925910,
                   -2.02022980381683, -1.03322686717359, -0.0511041056535807,
                   1829.15146461355),
  residual_sd = 304.854073561965,
  r_squared = 0.995479004577296,
  f_statistic = 330.285339234588
)
longley_expected <- list(
  coefficients = unname(stats::coef(fit)),
  standard_errors = unname(stats::coef(fit_summary)[, "Std. Error"]),
  residual_sd = unname(fit_summary$sigma),
  r_squared = unname(fit_summary$r.squared),
  adjusted_r_squared = unname(fit_summary$adj.r.squared),
  f_statistic = unname(fit_summary$fstatistic[["value"]]),
  residual_df = unname(stats::df.residual(fit))
)
longley_request <- list(contract = "1.0", method_id = "general.reg.ols",
  dataset_id = "fixture.nist.longley", profile = "neutral",
  roles = list(dependent = list("y"), predictors = as.list(paste0("x", 1:6))),
  options = list(intercept = TRUE), seed = 0)
write_fixture("general.reg.ols", "nist_longley", longley_request,
  as.list(longley), longley_expected,
  list(name = "NIST/ITL StRD Longley", url = nist_url, certified = nist_certified),
  tolerance = list(abs = 1e-10, rel = 1e-10),
  extra = list(nist_certified_tolerance = list(abs = 1e-5, rel = 1e-8)))

# Descriptive summary: exact implemented CORE method, including missing-value handling.
descriptive_values <- c(1, 2, 3, 4, NA_real_)
descriptive_valid <- descriptive_values[is.finite(descriptive_values)]
descriptive_mean <- mean(descriptive_valid)
descriptive_centered <- descriptive_valid - descriptive_mean
descriptive_m2 <- mean(descriptive_centered^2)
descriptive_m3 <- mean(descriptive_centered^3)
descriptive_m4 <- mean(descriptive_centered^4)
descriptive_quantiles <- stats::quantile(descriptive_valid, probs = c(0.25, 0.5, 0.75),
                                         type = 7, names = FALSE)
descriptive_sd <- stats::sd(descriptive_valid)
descriptive_expected <- list(
  n = length(descriptive_valid),
  missing = sum(!is.finite(descriptive_values)),
  mean = descriptive_mean,
  standard_deviation = descriptive_sd,
  standard_error = descriptive_sd / sqrt(length(descriptive_valid)),
  median = unname(descriptive_quantiles[[2]]),
  q1 = unname(descriptive_quantiles[[1]]),
  q3 = unname(descriptive_quantiles[[3]]),
  iqr = unname(descriptive_quantiles[[3]] - descriptive_quantiles[[1]]),
  skewness = descriptive_m3 / descriptive_m2^1.5,
  excess_kurtosis = descriptive_m4 / descriptive_m2^2 - 3
)
descriptive_request <- list(contract = "1.0", method_id = "general.descriptives.summary",
  dataset_id = "fixture.r.descriptives.missing", profile = "neutral",
  roles = list(variables = list("x")), options = list(), seed = 0)
write_fixture("general.descriptives.summary", "r_base_missing_type7", descriptive_request,
  list(x = as.list(descriptive_values)), descriptive_expected,
  list(name = "R base stats (mean, sd, quantile type 7)", package = "stats"),
  tolerance = list(abs = 1e-10, rel = 1e-10))

# One-sample t-test: base R datasets::sleep, group 1 extra sleep hours vs zero.
sleep_values <- datasets::sleep$extra[datasets::sleep$group == "1"]
tt <- stats::t.test(sleep_values, mu = 0)
tt_expected <- list(statistic = unname(tt$statistic), df = unname(tt$parameter),
  p_value = unname(tt$p.value), estimate = unname(tt$estimate),
  conf_int = unname(tt$conf.int), n = length(sleep_values))
tt_request <- list(contract = "1.0", method_id = "general.ttest.one_sample",
  dataset_id = "fixture.r.sleep.group1", profile = "neutral",
  roles = list(test = list("extra")), options = list(mu = 0, alternative = "two.sided"),
  seed = 0)
write_fixture("general.ttest.one_sample", "r_sleep_group1", tt_request,
  list(extra = as.list(sleep_values)), tt_expected,
  list(name = "R datasets::sleep (group 1)", package = "datasets"))

# One-way ANOVA: base R datasets::PlantGrowth.
pg <- datasets::PlantGrowth
anova_fit <- stats::aov(weight ~ group, data = pg)
anova_table <- summary(anova_fit)[[1]]
anova_expected <- list(
  df_between = unname(anova_table[1, "Df"]),
  df_within = unname(anova_table[2, "Df"]),
  sum_sq_between = unname(anova_table[1, "Sum Sq"]),
  sum_sq_within = unname(anova_table[2, "Sum Sq"]),
  f_statistic = unname(anova_table[1, "F value"]),
  p_value = unname(anova_table[1, "Pr(>F)"]),
  group_means = as.list(tapply(pg$weight, pg$group, mean))
)
anova_request <- list(contract = "1.0", method_id = "general.anova.oneway",
  dataset_id = "fixture.r.plantgrowth", profile = "neutral",
  roles = list(dependent = list("weight"), factor = list("group")),
  options = list(posthoc = "none"), seed = 0)
write_fixture("general.anova.oneway", "r_plantgrowth", anova_request,
  list(weight = as.list(pg$weight), group = as.list(as.character(pg$group))),
  anova_expected, list(name = "R datasets::PlantGrowth", package = "datasets"))

cat(sprintf("Oracle fixture generation complete: 4 cases; R=%s\n", R.version.string))

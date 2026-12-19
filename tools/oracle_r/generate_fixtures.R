#!/usr/bin/env Rscript
# Generate deterministic reference fixtures from base R and the official NIST StRD Longley data.
suppressPackageStartupMessages(library(jsonlite))

root <- normalizePath(file.path(dirname(sub("--file=", "", commandArgs(trailingOnly = FALSE)[grep("^--file=", commandArgs(trailingOnly = FALSE))][1])), "..", ".."), mustWork = TRUE)
out_root <- Sys.getenv("ORACLE_FIXTURE_OUT", unset = file.path(root, "tools", "oracle_r", "fixtures"))
dir.create(out_root, recursive = TRUE, showWarnings = FALSE)
generated_cases <- 0L
dev_method_id <- Sys.getenv("DEV_METHOD_ID", unset = "")
dev_family <- Sys.getenv("DEV_FAMILY", unset = "")
dev_profile <- Sys.getenv("DEV_PROFILE", unset = "")
matches_dev_filter <- function(method_id, profile) {
  (dev_method_id == "" || identical(method_id, dev_method_id)) &&
    (dev_family == "" || startsWith(method_id, paste0(dev_family, "."))) &&
    (dev_profile == "" || identical(profile, dev_profile))
}

write_fixture <- function(method_id, case_name, request, dataset, expected, source, tolerance = list(abs = 1e-10, rel = 1e-10), extra = list()) {
  if (!matches_dev_filter(method_id, request$profile)) {
    return(invisible(NULL))
  }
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
  generated_cases <<- generated_cases + 1L
  cat(sprintf("WROTE %s\n", substring(target, nchar(root) + 2)))
}

# NIST Longley: download the primary ASCII dataset only when this case is selected.
if (matches_dev_filter("general.reg.ols", "neutral")) {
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
}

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

# Additional deterministic base-R references. These expand fixture coverage;
# they do not imply that CORE has implemented the corresponding method IDs.

# Descriptive summary on a complete, built-in numeric vector.
iris_values <- datasets::iris$Sepal.Length
iris_valid <- iris_values[is.finite(iris_values)]
iris_centered <- iris_valid - mean(iris_valid)
iris_m2 <- mean(iris_centered^2)
iris_m3 <- mean(iris_centered^3)
iris_m4 <- mean(iris_centered^4)
iris_quantiles <- stats::quantile(iris_valid, probs = c(0.25, 0.5, 0.75), type = 7, names = FALSE)
iris_sd <- stats::sd(iris_valid)
iris_expected <- list(
  n = length(iris_valid), missing = sum(!is.finite(iris_values)), mean = mean(iris_valid),
  standard_deviation = iris_sd, standard_error = iris_sd / sqrt(length(iris_valid)),
  median = unname(iris_quantiles[[2]]), q1 = unname(iris_quantiles[[1]]),
  q3 = unname(iris_quantiles[[3]]), iqr = unname(iris_quantiles[[3]] - iris_quantiles[[1]]),
  skewness = iris_m3 / iris_m2^1.5, excess_kurtosis = iris_m4 / iris_m2^2 - 3
)
iris_request <- list(contract = "1.0", method_id = "general.descriptives.summary",
  dataset_id = "fixture.r.iris", profile = "neutral",
  roles = list(variables = list("Sepal.Length")), options = list(), seed = 11)
write_fixture("general.descriptives.summary", "r_iris_sepal_length", iris_request,
  list(`Sepal.Length` = as.list(iris_values)), iris_expected,
  list(name = "R datasets::iris", package = "datasets"))

# OLS on a second, non-NIST base-R dataset.
mtcars_ols <- stats::lm(mpg ~ wt + hp, data = datasets::mtcars)
mtcars_ols_summary <- summary(mtcars_ols)
mtcars_ols_expected <- list(
  coefficients = unname(stats::coef(mtcars_ols)),
  standard_errors = unname(stats::coef(mtcars_ols_summary)[, "Std. Error"]),
  residual_sd = unname(mtcars_ols_summary$sigma),
  r_squared = unname(mtcars_ols_summary$r.squared),
  adjusted_r_squared = unname(mtcars_ols_summary$adj.r.squared),
  f_statistic = unname(mtcars_ols_summary$fstatistic[["value"]]),
  residual_df = unname(stats::df.residual(mtcars_ols))
)
mtcars_ols_request <- list(contract = "1.0", method_id = "general.reg.ols",
  dataset_id = "fixture.r.mtcars_ols", profile = "neutral",
  roles = list(dependent = list("mpg"), predictors = list("wt", "hp")),
  options = list(intercept = TRUE), seed = 23)
write_fixture("general.reg.ols", "r_mtcars_ols", mtcars_ols_request,
  list(mpg = as.list(datasets::mtcars$mpg), wt = as.list(datasets::mtcars$wt),
       hp = as.list(datasets::mtcars$hp)), mtcars_ols_expected,
  list(name = "R stats::lm on datasets::mtcars", package = "stats"))

# Independent two-sample t-test with the equal-variance convention made explicit.
sleep_independent <- stats::t.test(extra ~ group, data = datasets::sleep, var.equal = TRUE)
sleep_independent_expected <- list(
  statistic = unname(sleep_independent$statistic), df = unname(sleep_independent$parameter),
  p_value = unname(sleep_independent$p.value), estimate = unname(sleep_independent$estimate),
  conf_int = unname(sleep_independent$conf.int), n = length(datasets::sleep$extra)
)
sleep_independent_request <- list(contract = "1.0", method_id = "general.ttest.independent",
  dataset_id = "fixture.r.sleep_independent", profile = "neutral",
  roles = list(test = list("extra"), factor = list("group")),
  options = list(var_equal = TRUE, alternative = "two.sided"), seed = 0)
write_fixture("general.ttest.independent", "r_sleep_independent", sleep_independent_request,
  list(extra = as.list(datasets::sleep$extra), group = as.list(as.character(datasets::sleep$group))),
  sleep_independent_expected, list(name = "R stats::t.test.formula on datasets::sleep", package = "stats"))

# Paired t-test using the ID-aligned sleep groups.
sleep_group1 <- datasets::sleep[datasets::sleep$group == "1", ]
sleep_group2 <- datasets::sleep[datasets::sleep$group == "2", ]
stopifnot(identical(sleep_group1$ID, sleep_group2$ID))
sleep_paired <- stats::t.test(sleep_group1$extra, sleep_group2$extra, paired = TRUE)
sleep_paired_expected <- list(
  statistic = unname(sleep_paired$statistic), df = unname(sleep_paired$parameter),
  p_value = unname(sleep_paired$p.value), estimate = unname(sleep_paired$estimate),
  conf_int = unname(sleep_paired$conf.int), n = length(sleep_group1$extra)
)
sleep_paired_request <- list(contract = "1.0", method_id = "general.ttest.paired",
  dataset_id = "fixture.r.sleep_paired", profile = "neutral",
  roles = list(test = list("group1", "group2")),
  options = list(paired = TRUE, alternative = "two.sided"), seed = 0)
write_fixture("general.ttest.paired", "r_sleep_paired", sleep_paired_request,
  list(group1 = as.list(sleep_group1$extra), group2 = as.list(sleep_group2$extra)),
  sleep_paired_expected, list(name = "R stats::t.test paired on datasets::sleep", package = "stats"))

# Mann-Whitney and paired Wilcoxon rank references.
sleep_mann <- stats::wilcox.test(extra ~ group, data = datasets::sleep, exact = FALSE, correct = FALSE)
sleep_mann_expected <- list(
  statistic = unname(sleep_mann$statistic), p_value = unname(sleep_mann$p.value),
  n_group1 = sum(datasets::sleep$group == "1"), n_group2 = sum(datasets::sleep$group == "2")
)
sleep_mann_request <- list(contract = "1.0", method_id = "general.nonpar.mann_whitney",
  dataset_id = "fixture.r.sleep_mann", profile = "neutral",
  roles = list(test = list("extra"), factor = list("group")),
  options = list(exact = FALSE, correct = FALSE), seed = 0)
write_fixture("general.nonpar.mann_whitney", "r_sleep_mann_whitney", sleep_mann_request,
  list(extra = as.list(datasets::sleep$extra), group = as.list(as.character(datasets::sleep$group))),
  sleep_mann_expected, list(name = "R stats::wilcox.test formula", package = "stats"))

sleep_wilcox <- stats::wilcox.test(sleep_group1$extra, sleep_group2$extra,
                                   paired = TRUE, exact = FALSE, correct = FALSE)
sleep_wilcox_expected <- list(
  statistic = unname(sleep_wilcox$statistic), p_value = unname(sleep_wilcox$p.value),
  n = length(sleep_group1$extra)
)
sleep_wilcox_request <- list(contract = "1.0", method_id = "general.nonpar.wilcoxon",
  dataset_id = "fixture.r.sleep_wilcox", profile = "neutral",
  roles = list(test = list("group1", "group2")),
  options = list(paired = TRUE, exact = FALSE, correct = FALSE), seed = 0)
write_fixture("general.nonpar.wilcoxon", "r_sleep_wilcoxon", sleep_wilcox_request,
  list(group1 = as.list(sleep_group1$extra), group2 = as.list(sleep_group2$extra)),
  sleep_wilcox_expected, list(name = "R stats::wilcox.test paired", package = "stats"))

# Kruskal-Wallis, Shapiro-Wilk, and Bartlett references on bundled data.
plant_kruskal <- stats::kruskal.test(weight ~ group, data = datasets::PlantGrowth)
plant_kruskal_expected <- list(
  statistic = unname(plant_kruskal$statistic), df = unname(plant_kruskal$parameter),
  p_value = unname(plant_kruskal$p.value)
)
plant_kruskal_request <- list(contract = "1.0", method_id = "general.nonpar.kruskal_wallis",
  dataset_id = "fixture.r.plantgrowth_kruskal", profile = "neutral",
  roles = list(test = list("weight"), factor = list("group")), options = list(), seed = 0)
write_fixture("general.nonpar.kruskal_wallis", "r_plantgrowth_kruskal", plant_kruskal_request,
  list(weight = as.list(datasets::PlantGrowth$weight), group = as.list(as.character(datasets::PlantGrowth$group))),
  plant_kruskal_expected, list(name = "R stats::kruskal.test on datasets::PlantGrowth", package = "stats"))

sleep_shapiro <- stats::shapiro.test(sleep_values)
sleep_shapiro_expected <- list(
  statistic = unname(sleep_shapiro$statistic), p_value = unname(sleep_shapiro$p.value),
  n = length(sleep_values)
)
sleep_shapiro_request <- list(contract = "1.0", method_id = "general.assumptions.shapiro_wilk",
  dataset_id = "fixture.r.sleep_group1", profile = "neutral",
  roles = list(test = list("extra")), options = list(), seed = 0)
write_fixture("general.assumptions.shapiro_wilk", "r_sleep_group1", sleep_shapiro_request,
  list(extra = as.list(sleep_values)), sleep_shapiro_expected,
  list(name = "R stats::shapiro.test on datasets::sleep group 1", package = "stats"))

plant_bartlett <- stats::bartlett.test(weight ~ group, data = datasets::PlantGrowth)
plant_bartlett_expected <- list(
  statistic = unname(plant_bartlett$statistic), df = unname(plant_bartlett$parameter),
  p_value = unname(plant_bartlett$p.value)
)
plant_bartlett_request <- list(contract = "1.0", method_id = "general.assumptions.bartlett",
  dataset_id = "fixture.r.plantgrowth", profile = "neutral",
  roles = list(test = list("weight"), factor = list("group")), options = list(), seed = 0)
write_fixture("general.assumptions.bartlett", "r_plantgrowth_bartlett", plant_bartlett_request,
  list(weight = as.list(datasets::PlantGrowth$weight), group = as.list(as.character(datasets::PlantGrowth$group))),
  plant_bartlett_expected, list(name = "R stats::bartlett.test on datasets::PlantGrowth", package = "stats"))

# Pearson, Spearman, and Kendall correlation references.
mtcars_pearson <- stats::cor.test(datasets::mtcars$mpg, datasets::mtcars$wt, method = "pearson")
mtcars_pearson_expected <- list(
  estimate = unname(mtcars_pearson$estimate), statistic = unname(mtcars_pearson$statistic),
  p_value = unname(mtcars_pearson$p.value), conf_int = unname(mtcars_pearson$conf.int),
  n = nrow(datasets::mtcars)
)
mtcars_pearson_request <- list(contract = "1.0", method_id = "general.corr.pearson",
  dataset_id = "fixture.r.mtcars_cor", profile = "neutral",
  roles = list(variables = list("mpg", "wt")), options = list(method = "pearson"), seed = 0)
write_fixture("general.corr.pearson", "r_mtcars_pearson", mtcars_pearson_request,
  list(mpg = as.list(datasets::mtcars$mpg), wt = as.list(datasets::mtcars$wt)),
  mtcars_pearson_expected, list(name = "R stats::cor.test Pearson", package = "stats"))

mtcars_spearman <- stats::cor.test(datasets::mtcars$mpg, datasets::mtcars$wt,
                                   method = "spearman", exact = FALSE)
mtcars_spearman_expected <- list(
  estimate = unname(mtcars_spearman$estimate), statistic = unname(mtcars_spearman$statistic),
  p_value = unname(mtcars_spearman$p.value), n = nrow(datasets::mtcars)
)
mtcars_spearman_request <- list(contract = "1.0", method_id = "general.corr.spearman",
  dataset_id = "fixture.r.mtcars_cor", profile = "neutral",
  roles = list(variables = list("mpg", "wt")), options = list(method = "spearman", exact = FALSE), seed = 0)
write_fixture("general.corr.spearman", "r_mtcars_spearman", mtcars_spearman_request,
  list(mpg = as.list(datasets::mtcars$mpg), wt = as.list(datasets::mtcars$wt)),
  mtcars_spearman_expected, list(name = "R stats::cor.test Spearman", package = "stats"))

mtcars_kendall <- stats::cor.test(datasets::mtcars$mpg, datasets::mtcars$wt, method = "kendall")
mtcars_kendall_expected <- list(
  estimate = unname(mtcars_kendall$estimate), p_value = unname(mtcars_kendall$p.value),
  n = nrow(datasets::mtcars)
)
mtcars_kendall_request <- list(contract = "1.0", method_id = "general.corr.kendall_tau_b",
  dataset_id = "fixture.r.mtcars_cor", profile = "neutral",
  roles = list(variables = list("mpg", "wt")), options = list(method = "kendall"), seed = 0)
write_fixture("general.corr.kendall_tau_b", "r_mtcars_kendall", mtcars_kendall_request,
  list(mpg = as.list(datasets::mtcars$mpg), wt = as.list(datasets::mtcars$wt)),
  mtcars_kendall_expected, list(name = "R stats::cor.test Kendall", package = "stats"))

# Chi-square association from a raw two-binary-column base-R dataset.
mtcars_chisq <- stats::chisq.test(table(datasets::mtcars$am, datasets::mtcars$vs), correct = FALSE)
mtcars_chisq_expected <- list(
  statistic = unname(mtcars_chisq$statistic), df = unname(mtcars_chisq$parameter),
  p_value = unname(mtcars_chisq$p.value)
)
mtcars_chisq_request <- list(contract = "1.0", method_id = "general.crosstabs.association",
  dataset_id = "fixture.r.mtcars_crosstab", profile = "neutral",
  roles = list(first = list("am"), second = list("vs")), options = list(correct = FALSE), seed = 0)
write_fixture("general.crosstabs.association", "r_mtcars_chisq", mtcars_chisq_request,
  list(am = as.list(datasets::mtcars$am), vs = as.list(datasets::mtcars$vs)),
  mtcars_chisq_expected, list(name = "R stats::chisq.test on datasets::mtcars", package = "stats"))

# Two-way ANOVA with an explicit interaction using ToothGrowth.
tooth <- datasets::ToothGrowth
tooth$dose <- factor(tooth$dose)
tooth_aov <- stats::aov(len ~ supp * dose, data = tooth)
tooth_table <- summary(tooth_aov)[[1]]
tooth_expected <- list(
  df_supp = unname(tooth_table["supp", "Df"]), df_dose = unname(tooth_table["dose", "Df"]),
  df_interaction = unname(tooth_table["supp:dose", "Df"]),
  df_within = unname(tooth_table["Residuals", "Df"]),
  f_supp = unname(tooth_table["supp", "F value"]), p_supp = unname(tooth_table["supp", "Pr(>F)"]),
  f_dose = unname(tooth_table["dose", "F value"]), p_dose = unname(tooth_table["dose", "Pr(>F)"]),
  f_interaction = unname(tooth_table["supp:dose", "F value"]),
  p_interaction = unname(tooth_table["supp:dose", "Pr(>F)"])
)
tooth_request <- list(contract = "1.0", method_id = "general.anova.twoway",
  dataset_id = "fixture.r.toothgrowth", profile = "neutral",
  roles = list(dependent = list("len"), factors = list("supp", "dose")),
  options = list(interaction = TRUE), seed = 0)
write_fixture("general.anova.twoway", "r_toothgrowth_twoway", tooth_request,
  list(len = as.list(tooth$len), supp = as.list(as.character(tooth$supp)),
       dose = as.list(as.character(tooth$dose))), tooth_expected,
  list(name = "R stats::aov with interaction on datasets::ToothGrowth", package = "stats"))

source(file.path(root, "tools", "oracle_r", "generate_additional_fixtures.R"))

if (generated_cases == 0L) {
  stop("No oracle fixtures matched the requested method_id/family/profile filter")
}
cat(sprintf("Oracle fixture generation complete: %d cases; R=%s; output=%s\n", generated_cases, R.version.string, out_root))

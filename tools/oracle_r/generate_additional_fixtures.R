# Additional deterministic base-R references, sourced by generate_fixtures.R.
# These fixtures expand independent reference coverage; they do not assert that
# the corresponding CORE method IDs are implemented or numerically conformant.

# Binary logistic regression on mtcars; nonlinear MLE uses the Charter's 1e-7 tolerance.
logit_data <- datasets::mtcars
logit_data$automatic <- factor(ifelse(logit_data$am == 1, "manual", "automatic"))
logit_fit <- stats::glm(automatic ~ wt + hp, data = logit_data, family = stats::binomial())
logit_summary <- summary(logit_fit)
logit_expected <- list(
  coefficients = unname(stats::coef(logit_fit)),
  standard_errors = unname(logit_summary$coefficients[, "Std. Error"]),
  residual_deviance = unname(logit_fit$deviance),
  null_deviance = unname(logit_fit$null.deviance),
  aic = unname(logit_fit$aic),
  residual_df = unname(logit_fit$df.residual),
  n = nrow(logit_data)
)
logit_request <- list(contract = "1.0", method_id = "general.reg.logit_binary",
  dataset_id = "fixture.r.mtcars_logit", profile = "neutral",
  roles = list(dependent = list("automatic"), predictors = list("wt", "hp")),
  options = list(family = "binomial", link = "logit"), seed = 41)
write_fixture("general.reg.logit_binary", "r_mtcars_logit", logit_request,
  list(automatic = as.list(as.character(logit_data$automatic)),
       wt = as.list(logit_data$wt), hp = as.list(logit_data$hp)),
  logit_expected, list(name = "R stats::glm binomial on datasets::mtcars", package = "stats"),
  tolerance = list(abs = 1e-7, rel = 1e-7))

# Poisson GLM on the built-in InsectSprays data; nonlinear MLE tolerance is explicit.
poisson_fit <- stats::glm(count ~ spray, data = datasets::InsectSprays,
                          family = stats::poisson())
poisson_summary <- summary(poisson_fit)
poisson_expected <- list(
  coefficients = unname(stats::coef(poisson_fit)),
  standard_errors = unname(poisson_summary$coefficients[, "Std. Error"]),
  residual_deviance = unname(poisson_fit$deviance),
  null_deviance = unname(poisson_fit$null.deviance),
  aic = unname(poisson_fit$aic),
  residual_df = unname(poisson_fit$df.residual),
  n = nrow(datasets::InsectSprays)
)
poisson_request <- list(contract = "1.0", method_id = "general.glm.poisson",
  dataset_id = "fixture.r.insectsprays_poisson", profile = "neutral",
  roles = list(dependent = list("count"), factor = list("spray")),
  options = list(family = "poisson", link = "log"), seed = 42)
write_fixture("general.glm.poisson", "r_insectsprays_poisson", poisson_request,
  list(count = as.list(datasets::InsectSprays$count),
       spray = as.list(as.character(datasets::InsectSprays$spray))),
  poisson_expected, list(name = "R stats::glm Poisson on datasets::InsectSprays", package = "stats"),
  tolerance = list(abs = 1e-7, rel = 1e-7))

# Friedman rank test: each of 30 iris rows is a block and four measurements are treatments.
friedman_data <- data.frame(
  block = seq_len(30),
  Sepal.Length = datasets::iris$Sepal.Length[1:30],
  Sepal.Width = datasets::iris$Sepal.Width[1:30],
  Petal.Length = datasets::iris$Petal.Length[1:30],
  Petal.Width = datasets::iris$Petal.Width[1:30]
)
friedman_fit <- stats::friedman.test(as.matrix(friedman_data[, 2:5]))
friedman_expected <- list(
  statistic = unname(friedman_fit$statistic), df = unname(friedman_fit$parameter),
  p_value = unname(friedman_fit$p.value), n_blocks = nrow(friedman_data),
  n_treatments = ncol(friedman_data) - 1L
)
friedman_request <- list(contract = "1.0", method_id = "general.nonpar.friedman",
  dataset_id = "fixture.r.iris_friedman", profile = "neutral",
  roles = list(blocks = list("block"),
               treatments = list("Sepal.Length", "Sepal.Width", "Petal.Length", "Petal.Width")),
  options = list(), seed = 0)
write_fixture("general.nonpar.friedman", "r_iris_friedman", friedman_request,
  lapply(friedman_data, as.list), friedman_expected,
  list(name = "R stats::friedman.test on the first 30 iris rows", package = "stats"))

# Unstandardized Cronbach alpha from the sample covariance matrix.
# alpha = k/(k-1) * (1 - sum(item variances)/total covariance-matrix variance).
reliability_data <- datasets::iris[1:30, 1:4]
reliability_cov <- stats::cov(as.matrix(reliability_data))
reliability_k <- ncol(reliability_data)
reliability_alpha <- reliability_k / (reliability_k - 1) *
  (1 - sum(diag(reliability_cov)) / sum(reliability_cov))
reliability_expected <- list(
  alpha = unname(reliability_alpha), n = nrow(reliability_data), n_items = reliability_k,
  sum_item_variances = unname(sum(diag(reliability_cov))),
  total_variance = unname(sum(reliability_cov))
)
reliability_request <- list(contract = "1.0", method_id = "general.reliability.cronbach_alpha",
  dataset_id = "fixture.r.iris_reliability", profile = "neutral",
  roles = list(items = list("Sepal.Length", "Sepal.Width", "Petal.Length", "Petal.Width")),
  options = list(standardized = FALSE), seed = 31)
write_fixture("general.reliability.cronbach_alpha", "r_iris_cronbach_alpha", reliability_request,
  lapply(reliability_data, as.list), reliability_expected,
  list(name = "R base cov; unstandardized Cronbach alpha formula", package = "stats"))

# Partial Pearson correlation of mpg and wt controlling for hp.
# Residualize both variables on hp, then use df=n-3 for the partial-correlation t test.
partial_data <- datasets::mtcars
partial_x <- stats::residuals(stats::lm(mpg ~ hp, data = partial_data))
partial_y <- stats::residuals(stats::lm(wt ~ hp, data = partial_data))
partial_r <- stats::cor(partial_x, partial_y)
partial_df <- nrow(partial_data) - 3L
partial_t <- partial_r * sqrt(partial_df / (1 - partial_r^2))
partial_p <- 2 * stats::pt(-abs(partial_t), df = partial_df)
partial_expected <- list(
  estimate = unname(partial_r), statistic = unname(partial_t), df = partial_df,
  p_value = unname(partial_p), n = nrow(partial_data)
)
partial_request <- list(contract = "1.0", method_id = "general.corr.partial",
  dataset_id = "fixture.r.mtcars_partial", profile = "neutral",
  roles = list(variables = list("mpg", "wt"), controls = list("hp")),
  options = list(method = "partial"), seed = 0)
write_fixture("general.corr.partial", "r_mtcars_partial", partial_request,
  lapply(partial_data[c("mpg", "wt", "hp")], as.list), partial_expected,
  list(name = "R base lm residuals and partial-correlation t formula", package = "stats"))

# Rank-based ROC AUC for manual versus automatic transmission, with mpg as score.
# AUC = P(score_positive > score_negative) + 0.5*P(tie), computed from ranks.
roc_data <- data.frame(
  outcome = factor(ifelse(datasets::mtcars$am == 1, "manual", "automatic")),
  score = datasets::mtcars$mpg
)
roc_ranks <- rank(roc_data$score)
roc_positive <- roc_data$outcome == "manual"
roc_n1 <- sum(roc_positive)
roc_n0 <- sum(!roc_positive)
roc_auc <- (sum(roc_ranks[roc_positive]) - roc_n1 * (roc_n1 + 1) / 2) / (roc_n1 * roc_n0)
roc_expected <- list(
  auc = unname(roc_auc), n_positive = roc_n1, n_negative = roc_n0, n = nrow(roc_data)
)
roc_request <- list(contract = "1.0", method_id = "general.diag.roc_auc",
  dataset_id = "fixture.r.mtcars_roc", profile = "neutral",
  roles = list(outcome = list("outcome"), score = list("score")),
  options = list(positive = "manual", direction = "greater"), seed = 0)
write_fixture("general.diag.roc_auc", "r_mtcars_roc_auc", roc_request,
  list(outcome = as.list(as.character(roc_data$outcome)), score = as.list(roc_data$score)),
  roc_expected, list(name = "R base rank; Mann-Whitney ROC AUC formula", package = "stats"))

# AR(1) reference on the built-in lh series; nonlinear/time-series tolerance is explicit.
arima_fit <- stats::arima(datasets::lh, order = c(1, 0, 0))
arima_expected <- list(
  coefficients = unname(stats::coef(arima_fit)), sigma2 = unname(arima_fit$sigma2),
  loglik = unname(arima_fit$loglik), aic = unname(arima_fit$aic),
  nobs = length(datasets::lh)
)
arima_request <- list(contract = "1.0", method_id = "econ.ts.arima",
  dataset_id = "fixture.r.lh_arima", profile = "neutral",
  roles = list(series = list("value")),
  options = list(order = list(1, 0, 0), include_mean = TRUE), seed = 0)
write_fixture("econ.ts.arima", "r_lh_arima", arima_request,
  list(value = as.list(datasets::lh)), arima_expected,
  list(name = "R stats::arima on datasets::lh", package = "stats"),
  tolerance = list(abs = 1e-7, rel = 1e-7))

# AR lag selection by AIC/BIC over explicitly fitted AR(1)..AR(4) models.
lag_fits <- lapply(1:4, function(p) stats::arima(datasets::lh, order = c(p, 0, 0)))
lag_aic <- vapply(lag_fits, stats::AIC, numeric(1))
lag_bic <- vapply(lag_fits, stats::BIC, numeric(1))
lag_best <- which.min(lag_aic)
lag_expected <- list(
  aic = as.list(lag_aic), bic = as.list(lag_bic), selected_lag = lag_best,
  selected_aic = unname(lag_aic[[lag_best]])
)
lag_request <- list(contract = "1.0", method_id = "econ.ts.lag_selection",
  dataset_id = "fixture.r.lh_lag_selection", profile = "neutral",
  roles = list(series = list("value")),
  options = list(max_lag = 4, criterion = "aic"), seed = 0)
write_fixture("econ.ts.lag_selection", "r_lh_lag_selection", lag_request,
  list(value = as.list(datasets::lh)), lag_expected,
  list(name = "R stats::arima with AIC/BIC over AR(1)..AR(4)", package = "stats"),
  tolerance = list(abs = 1e-7, rel = 1e-7))

# ANCOVA with a categorical factor and a numeric covariate (no interaction).
ancova_data <- datasets::ToothGrowth
ancova_fit <- stats::lm(len ~ supp + dose, data = ancova_data)
ancova_summary <- summary(ancova_fit)
ancova_expected <- list(
  coefficients = unname(stats::coef(ancova_fit)),
  standard_errors = unname(ancova_summary$coefficients[, "Std. Error"]),
  residual_df = unname(stats::df.residual(ancova_fit)),
  r_squared = unname(ancova_summary$r.squared),
  adjusted_r_squared = unname(ancova_summary$adj.r.squared)
)
ancova_request <- list(contract = "1.0", method_id = "general.anova.ancova",
  dataset_id = "fixture.r.toothgrowth_ancova", profile = "neutral",
  roles = list(dependent = list("len"), factor = list("supp"), covariate = list("dose")),
  options = list(interaction = FALSE), seed = 0)
write_fixture("general.anova.ancova", "r_toothgrowth_ancova", ancova_request,
  list(len = as.list(ancova_data$len), supp = as.list(as.character(ancova_data$supp)),
       dose = as.list(ancova_data$dose)), ancova_expected,
  list(name = "R stats::lm ANCOVA on datasets::ToothGrowth", package = "stats"))

# Fisher exact test is a variant of the frozen general.crosstabs.association ID.
fisher_fit <- stats::fisher.test(table(datasets::mtcars$am, datasets::mtcars$vs))
fisher_expected <- list(
  odds_ratio = unname(fisher_fit$estimate), p_value = unname(fisher_fit$p.value),
  conf_int = unname(fisher_fit$conf.int)
)
fisher_request <- list(contract = "1.0", method_id = "general.crosstabs.association",
  dataset_id = "fixture.r.mtcars_fisher", profile = "neutral",
  roles = list(first = list("am"), second = list("vs")),
  options = list(statistic = "fisher", alternative = "two.sided"), seed = 0)
write_fixture("general.crosstabs.association", "r_mtcars_fisher", fisher_request,
  list(am = as.list(datasets::mtcars$am), vs = as.list(datasets::mtcars$vs)),
  fisher_expected, list(name = "R stats::fisher.test on datasets::mtcars", package = "stats"))

# Cramér's V from the same 2x2 table; formula is explicit and uses no Yates correction.
cramers_table <- table(datasets::mtcars$am, datasets::mtcars$vs)
cramers_chisq <- stats::chisq.test(cramers_table, correct = FALSE)
cramers_n <- sum(cramers_table)
cramers_v <- sqrt(unname(cramers_chisq$statistic) /
                    (cramers_n * (min(dim(cramers_table)) - 1)))
cramers_expected <- list(
  cramers_v = unname(cramers_v), chi_square = unname(cramers_chisq$statistic),
  n = cramers_n, n_rows = dim(cramers_table)[1], n_cols = dim(cramers_table)[2]
)
cramers_request <- list(contract = "1.0", method_id = "general.crosstabs.association",
  dataset_id = "fixture.r.mtcars_cramers_v", profile = "neutral",
  roles = list(first = list("am"), second = list("vs")),
  options = list(statistic = "cramers_v", correct = FALSE), seed = 0)
write_fixture("general.crosstabs.association", "r_mtcars_cramers_v", cramers_request,
  list(am = as.list(datasets::mtcars$am), vs = as.list(datasets::mtcars$vs)),
  cramers_expected, list(name = "R base chi-square; Cramér's V formula", package = "stats"))

# Additional one-sample t-test with a finite two-sided interval.
mtcars_tt <- stats::t.test(datasets::mtcars$mpg, mu = 20, alternative = "two.sided")
mtcars_tt_expected <- list(
  statistic = unname(mtcars_tt$statistic), df = unname(mtcars_tt$parameter),
  p_value = unname(mtcars_tt$p.value), estimate = unname(mtcars_tt$estimate),
  conf_int = unname(mtcars_tt$conf.int), n = length(datasets::mtcars$mpg)
)
mtcars_tt_request <- list(contract = "1.0", method_id = "general.ttest.one_sample",
  dataset_id = "fixture.r.mtcars_ttest", profile = "neutral",
  roles = list(test = list("mpg")), options = list(mu = 20, alternative = "two.sided"), seed = 0)
write_fixture("general.ttest.one_sample", "r_mtcars_ttest", mtcars_tt_request,
  list(mpg = as.list(datasets::mtcars$mpg)), mtcars_tt_expected,
  list(name = "R stats::t.test on datasets::mtcars", package = "stats"))

# Additional one-way ANOVA on InsectSprays.
insect_aov <- stats::aov(count ~ spray, data = datasets::InsectSprays)
insect_table <- summary(insect_aov)[[1]]
insect_expected <- list(
  df_between = unname(insect_table[1, "Df"]), df_within = unname(insect_table[2, "Df"]),
  sum_sq_between = unname(insect_table[1, "Sum Sq"]),
  sum_sq_within = unname(insect_table[2, "Sum Sq"]),
  f_statistic = unname(insect_table[1, "F value"]),
  p_value = unname(insect_table[1, "Pr(>F)"]),
  group_means = as.list(tapply(datasets::InsectSprays$count,
                               datasets::InsectSprays$spray, mean))
)
insect_request <- list(contract = "1.0", method_id = "general.anova.oneway",
  dataset_id = "fixture.r.insectsprays_anova", profile = "neutral",
  roles = list(dependent = list("count"), factor = list("spray")),
  options = list(posthoc = "none"), seed = 0)
write_fixture("general.anova.oneway", "r_insectsprays_anova", insect_request,
  list(count = as.list(datasets::InsectSprays$count),
       spray = as.list(as.character(datasets::InsectSprays$spray))),
  insect_expected, list(name = "R stats::aov on datasets::InsectSprays", package = "stats"))

# Additional OLS reference on the built-in trees data.
trees_ols <- stats::lm(Volume ~ Girth + Height, data = datasets::trees)
trees_ols_summary <- summary(trees_ols)
trees_ols_expected <- list(
  coefficients = unname(stats::coef(trees_ols)),
  standard_errors = unname(trees_ols_summary$coefficients[, "Std. Error"]),
  residual_sd = unname(trees_ols_summary$sigma),
  r_squared = unname(trees_ols_summary$r.squared),
  adjusted_r_squared = unname(trees_ols_summary$adj.r.squared),
  f_statistic = unname(trees_ols_summary$fstatistic[["value"]]),
  residual_df = unname(stats::df.residual(trees_ols))
)
trees_ols_request <- list(contract = "1.0", method_id = "general.reg.ols",
  dataset_id = "fixture.r.trees_ols", profile = "neutral",
  roles = list(dependent = list("Volume"), predictors = list("Girth", "Height")),
  options = list(intercept = TRUE), seed = 0)
write_fixture("general.reg.ols", "r_trees_ols", trees_ols_request,
  list(Volume = as.list(datasets::trees$Volume), Girth = as.list(datasets::trees$Girth),
       Height = as.list(datasets::trees$Height)), trees_ols_expected,
  list(name = "R stats::lm on datasets::trees", package = "stats"))

# APP external blockers

## A-009 — hosted Android build gate (2026-12-18 onward)

**Status:** `BLOCKED_EXTERNAL` under the APP master prompt's A.3.2 escalation rule. Revisit at every serial-task boundary and before the final report. The task is not complete: no hosted `testDebugUnitTest`, `lintDebug`, or `assembleDebug` pass exists.

### Outstanding external dependencies

1. The standard PR Android workflow's license-report step has repeatedly failed; latest PR run #50448146067 (head `7d04880deac57a3037e085b19e0f9b24f5303c7e`) failed there before downstream tasks. The newer verify workflow run #50449471025 exposed exact diagnostics; its license step also failed because Gradle evaluates the PLATFORM bridge script. Diagnostic is published in Issue #77; no longer assume the failure text is unavailable.
2. Independent Android checks in verify run #50449471025 failed during configuration of PLATFORM-owned `android-app/engine-bridge/build.gradle.kts` at line 21: `You cannot add Provider instances to the Android SourceSet API.` Lines 21–22 pass `layout.buildDirectory.dir(...)` Providers directly to `jniLibs.srcDir` and `java.srcDir`. The error blocks all APP module compilation/tests/lint/assemble before APP sources are reached. PLATFORM issue #100 requests a compatible generated-source configuration. APP ownership prohibits fixing `engine-bridge/**`.
2. Compose UI 1.13.1 required Android API 37, minor level 1. This is now resolved externally: PLATFORM PR #86 merged as `497e7e07e912f03ba2ff7a3aaa34423337ae304c`, SDK-only run #50439534402 passed installing `platforms;android-37.1`, and Issue #82 is closed. This proves SDK provisioning only; post-merge Android job skipped APP Gradle checks because the APP wrapper/settings were then absent. APP has migrated its owned modules to minor-level SDK DSL in commit `198c539`.

### Escalation approaches attempted

1. **Inspect APP-owned Gradle configuration and failure capture code.** Reviewed `android-app/app/build.gradle.kts`, the license formatter, validator, Gradle properties and module configuration. Failure remains inside the composite license task; without its nested exception text, no safe root-cause change can be selected.
2. **Read the CI failure logs with `gh run view --log-failed`.** Repeated calls fail while downloading signed Actions result logs with EOF; no task stack trace is visible in the returned check annotation.
3. **Download the diagnostic artifact using `gh run download`.** GitHub API provides artifact metadata, but the archive request redirects to the signed Azure Blob host, which is outside the available outbound hosts and returns EOF. Artifact contents have not been inferred.
4. **Inspect GitHub check-run annotations and Actions step conclusions.** The only failure annotation is generic “Process completed with exit code 1”; setup and wrapper pass, license-report step fails, and downstream build tasks are skipped. This narrows location but not cause.
5. **Review upstream Gradle License Report compatibility documentation/issues.** The plugin documents Gradle 9 support and warns about parallel multi-project resolution. APP already sets `org.gradle.parallel=false`; the newer hosted invocation also uses `--no-parallel` and `--stacktrace`, yet run #50438744593 still fails. The upstream findings do not explain this failure.
6. **Request PLATFORM-owned diagnostics and SDK changes.** Issue #77 led to PLATFORM's new verifier; Issue #82 is closed after API 37.1 provisioning. APP has not edited `.github/**` or `android-app/engine-bridge/**`.
7. **Run independent hosted checks and trace the failure to its source owner.** PLATFORM verifier #50449471025 provided the exact AGP error on `engine-bridge/build.gradle.kts:21`; Issue #100 requests the owner fix. No APP source compiled because Gradle fails during bridge configuration.

The SDK provisioning dependency is resolved. The remaining A-009 build blocker is a reproducible PLATFORM-owned AGP 9 source-set configuration failure after more than five documented approaches. Keep A-009 `BLOCKED_EXTERNAL`, monitor Issue #100 and hosted CI at every task boundary, and resume when PLATFORM's bridge configuration is fixed. No Android build pass is claimed.

## A-010 — hosted verification failure details inaccessible

**Status:** `BLOCKED_EXTERNAL` pending hosted module verification. Typed contract source/tests are committed in `661add2`. Verify run #50449471025 exposes that all checks fail during configuration of PLATFORM-owned `engine-bridge/build.gradle.kts:21`, before any APP code compiles. The precise error and source lines are recorded above; PLATFORM issue #100 requests the compatible source-set API fix. Do not infer A-010 source/test correctness from the blocked run. No local Android SDK/build/test is permitted. Resume A-010 once Issue #100 is resolved and rerun GitHub verification.

## A-011 — hosted verification blocked by PLATFORM bridge

Theme source/tests are committed in `09c72af`. GitHub verifier #50449471025 failed before APP Kotlin compilation because `engine-bridge` passes Provider instances to Android SourceSet `srcDir`; exact AGP error and owner issue #100 are documented above. Thus A-011 remains incomplete, not `DONE`. Revisit after the PLATFORM fix and run hosted tests/lint/assemble. No local SDK/build/test fallback.

## A-012 — verification blocked by PLATFORM bridge

A-012 code and tests were pushed in `1abac82`. GitHub verify run #50450062452 ran against the open APP PR; the license diagnostic passed, but independent test/lint/assemble tasks all failed while configuring `engine-bridge/build.gradle.kts:21`, before compiling `core-common`. No pass is claimed. PLATFORM Issue #100 must be fixed before hosted verification can assess APP-owned code. Continue with the next serial task and revisit A-012 at every boundary.

## A-013 — app shell verification blocked externally

Adaptive bottom-bar/rail navigation, system Back behavior and edge-safe shell adjustments are in the current uncommitted worktree. This code has not been compiled; all Android hosted checks remain blocked by the PLATFORM bridge defect in Issue #100. Keep A-013 `IN_PROGRESS`; after the bridge is corrected, run GitHub Actions compilation and relevant UI checks. No local SDK/build/test.
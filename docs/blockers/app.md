# APP external blockers

## A-009 — hosted Android build gate (2026-12-18 onward)

**Status:** `BLOCKED_EXTERNAL` under the APP master prompt's A.3.2 escalation rule. Revisit at every serial-task boundary and before the final report. The task is not complete: no hosted `testDebugUnitTest`, `lintDebug`, or `assembleDebug` pass exists.

### Outstanding external dependencies

1. Android runtime license-report step fails before downstream Android verification. Latest PR CI run #50447793163 (head `6c142e66aeccf08c7d37f222c0e50a119e7aaf75`) failed at `Generate and audit Gradle runtime license report`; wrapper verification and API 37.1 SDK setup passed, and tests/lint/APK were skipped. `gh run view --log-failed` still fails with EOF from GitHub's signed Actions results receiver; the failure text cannot be inspected. PLATFORM Issue #77 requests the diagnostic in a GitHub summary/annotation or issue text; no maintainer response is recorded.
2. Compose UI 1.13.1 required Android API 37, minor level 1. This is now resolved externally: PLATFORM PR #86 merged as `497e7e07e912f03ba2ff7a3aaa34423337ae304c`, SDK-only run #50439534402 passed installing `platforms;android-37.1`, and Issue #82 is closed. This proves SDK provisioning only; post-merge Android job skipped APP Gradle checks because the APP wrapper/settings were then absent. APP has migrated its owned modules to minor-level SDK DSL in commit `198c539`.

### Escalation approaches attempted

1. **Inspect APP-owned Gradle configuration and failure capture code.** Reviewed `android-app/app/build.gradle.kts`, the license formatter, validator, Gradle properties and module configuration. Failure remains inside the composite license task; without its nested exception text, no safe root-cause change can be selected.
2. **Read the CI failure logs with `gh run view --log-failed`.** Repeated calls fail while downloading signed Actions result logs with EOF; no task stack trace is visible in the returned check annotation.
3. **Download the diagnostic artifact using `gh run download`.** GitHub API provides artifact metadata, but the archive request redirects to the signed Azure Blob host, which is outside the available outbound hosts and returns EOF. Artifact contents have not been inferred.
4. **Inspect GitHub check-run annotations and Actions step conclusions.** The only failure annotation is generic “Process completed with exit code 1”; setup and wrapper pass, license-report step fails, and downstream build tasks are skipped. This narrows location but not cause.
5. **Review upstream Gradle License Report compatibility documentation/issues.** The plugin documents Gradle 9 support and warns about parallel multi-project resolution. APP already sets `org.gradle.parallel=false`; the newer hosted invocation also uses `--no-parallel` and `--stacktrace`, yet run #50438744593 still fails. The upstream findings do not explain this failure.
6. **Request PLATFORM-owned diagnostics and SDK changes.** Issue #77 remains open without diagnostic text. Issue #82 is closed after PLATFORM PR #86 provisioned `platforms;android-37.1`; SDK-only verification passed. APP has not edited `.github/**` or `android-app/engine-bridge/**`.

The missing SDK platform has been resolved, but the license-report failure cause remains inaccessible through permitted network paths after more than five documented approaches. Keep A-009 `BLOCKED_EXTERNAL`, revisit Issue #77 and CI at each task boundary, and resume immediately when diagnostics or independent Android task execution become accessible. Do not claim an Android build pass meanwhile.

## A-010 — hosted verification unavailable

**Status:** `BLOCKED_EXTERNAL` for hosted Android test/build verification only; contract source and tests are committed in `661add2`, but A-010 is not complete until CI executes them successfully. PR Android run #50447262725 failed at the same license-report gate before Kotlin compilation/tests, lint or APK assembly. Android run #50439383202 was cancelled when superseded. Attempts to verify independently by CI, inspect logs and annotations, retrieve diagnostics, review the Gradle plugin/configuration, and request PLATFORM-owned independent CI/diagnostics have not made a test path available. Issue #77 remains open without a maintainer response. User requirement forbids local Android SDK/build/test, so no local fallback is permitted. Revisit at every task boundary; resume A-010 as soon as a GitHub-hosted verification path is available.

## A-011 — GitHub verifier dispatch scope

A-011 theme source/tests are authored, but CI validation is pending. The `dev-android` workflow on `main` runs tests/lint/assemble independently of the license gate, but `gh workflow run dev-android --ref arena/ab6c2730-statistik2-sikikaaaa` returned HTTP 422 because the workflow file is not present on the PR ref. APP cannot modify `.github/**`; Issue #77 comment `7861423816` asks PLATFORM for a branch-selectable verifier. The normal PR Android workflow for A-011 source commit `09c72af` was cancelled by concurrency (#50447741611); latest run #50447793163 on head `6c142e6` failed at license reporting before the test/lint/APK steps. No local SDK/build/test fallback was run; theme code remains unverified.
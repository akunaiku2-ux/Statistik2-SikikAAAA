# APP external blockers

## A-009 — hosted Android build gate (2026-12-18 onward)

**Status:** `BLOCKED_EXTERNAL` under the APP master prompt's A.3.2 escalation rule. Revisit at every serial-task boundary and before the final report. The task is not complete: no hosted `testDebugUnitTest`, `lintDebug`, or `assembleDebug` pass exists.

### Outstanding external dependencies

1. Android runtime license-report step fails before downstream Android verification. Current CI run #50438744593 (head `4a2bf5032fb8e34fdfd16027139f051568a316d8`) failed at `Generate and audit Gradle runtime license report`; wrapper verification passed, and tests/lint/APK were skipped. Diagnostic artifact #17289253377 uploaded successfully (3,313 bytes), but the download redirects to a signed `*.blob.core.windows.net` host outside the permitted outbound hosts. `gh run view --log-failed` similarly fails with EOF from GitHub's signed Actions results receiver. PLATFORM Issue #77 requests the diagnostic in a GitHub summary/annotation or issue text; no maintainer reply with the failure text is recorded yet.
2. Compose UI 1.13.1 requires Android API 37, minor level 1. APP-owned modules and the major-level property have been migrated in commit `198c539`, but the PLATFORM-owned workflow still installs `platforms;android-36` and `engine-bridge/build.gradle.kts` remains outside APP ownership. PLATFORM Issue #82 requests API 37.1 provisioning. No response is recorded as of this entry.

### Escalation approaches attempted

1. **Inspect APP-owned Gradle configuration and failure capture code.** Reviewed `android-app/app/build.gradle.kts`, the license formatter, validator, Gradle properties and module configuration. Failure remains inside the composite license task; without its nested exception text, no safe root-cause change can be selected.
2. **Read the CI failure logs with `gh run view --log-failed`.** Repeated calls fail while downloading signed Actions result logs with EOF; no task stack trace is visible in the returned check annotation.
3. **Download the diagnostic artifact using `gh run download`.** GitHub API provides artifact metadata, but the archive request redirects to the signed Azure Blob host, which is outside the available outbound hosts and returns EOF. Artifact contents have not been inferred.
4. **Inspect GitHub check-run annotations and Actions step conclusions.** The only failure annotation is generic “Process completed with exit code 1”; setup and wrapper pass, license-report step fails, and downstream build tasks are skipped. This narrows location but not cause.
5. **Review upstream Gradle License Report compatibility documentation/issues.** The plugin documents Gradle 9 support and warns about parallel multi-project resolution. APP already sets `org.gradle.parallel=false`; the newer hosted invocation also uses `--no-parallel` and `--stacktrace`, yet run #50438744593 still fails. The upstream findings do not explain this failure.
6. **Request PLATFORM-owned diagnostics and SDK changes.** Issues #77 and #82 are open; APP has not edited `.github/**` or `android-app/engine-bridge/**`.

Because the failure cause cannot currently be inspected through permitted network paths and the missing SDK platform is owned by PLATFORM, this is an external-only block after more than five documented approaches. Continue with subsequent APP work, check these issues at every task boundary, and resume A-009 immediately when logs/platform provisioning become accessible. Do not claim an Android build pass meanwhile.

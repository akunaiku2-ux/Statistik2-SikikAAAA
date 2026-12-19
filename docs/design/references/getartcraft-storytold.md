# Design reference study: ArtCraft / getartcraft.com

| Field | Finding | Evidence |
|---|---|---|
| Source | https://getartcraft.com/apps | Product catalog and principles section read 2026-12-18. The root page links to the catalog. |
| Site purpose | Public catalog for a family of 17 creative desktop applications | Catalog lists PhotoCraft, VectorCraft, FilmCraft, LightCraft, PdfCraft, EffectCraft, AniCraft, DesignCraft, FigCraft, TextureCraft, MaterialCraft, SoundCraft, WordCraft, DeckCraft, CADCraft, GridCraft and Craft Anything. |
| Website license | Not established by this review | The page's statements about permissive application licenses are claims about the apps; they do not establish a license for the website, its copy, screenshots, or graphics. No site assets or wording are reused. |

## Scope and evidence

This task reviews the **website** as an editorial/product-positioning reference, not a software repository or formal design system. The `apps` page presents a seventeen-product lineup, a short description and maturity/platform badges per product, then shared principles: open source, native applications, familiar workflows, local files, automation interfaces, and browser availability for many apps. The page advertises the products' properties; this study does not independently verify each app's license, implementation, local-only behavior, platform coverage, or readiness.

The site contains no exported token set or documented Android component system in the inspected material. The page is desktop-software focused; its layouts and imagery are not evidence of mobile or Material 3 patterns. No text, screenshot, image, logo, or source is copied into StatForge.

## Editorial lessons for StatForge

1. **Lead with the user's job and recognizable workflow.** Product cards identify each craft and its work domain before describing technology. **StatForge:** organize around researcher tasks and stable workspace names (Data, Analyze, Output, Canvas), and use familiar statistical conventions where they improve discoverability rather than novelty for novelty's sake.
2. **Make scope and maturity legible.** The listing names products and distinguishes early alpha/in-development states. **StatForge:** state honestly whether an engine, method, import format, or export is available, planned, or unsupported. Never let polished presentation imply functionality that is not implemented.
3. **Explain shared principles once, then connect them to features.** The page separates the product lineup from shared principles. **StatForge:** maintain a concise app-level promise and trace each promise (local execution, supported methods, privacy, accessibility) to actual implementation and tests; qualify claims that are not verified.
4. **Treat local control and automation as concrete product capabilities.** The site describes files remaining on the user's machine and CLI/JSON/MCP control. These are ArtCraft claims, not verified by this review. **StatForge:** communicate data locality and engine boundaries with exact, auditable wording; only advertise automation or offline guarantees when implementation evidence supports them.
5. **Use product-family coherence without flattening differences.** A repeated card structure helps users scan distinct products. **StatForge:** preserve common navigation, tokens and interaction conventions across four workspaces while allowing each statistical task to expose the controls and outputs it needs.

## Limits and reuse boundary

This is editorial inspiration only. The website makes broad claims (including “permissive licenses,” local processing and platform support) that were not validated against all application repositories. The site itself has no license identified in the inspected pages; therefore its copy and assets are not treated as reusable. The study adopts no specific color, typography, screenshot, or branding. It does not establish the visual details or behavior of any individual ArtCraft application.

## A-007 — storytold GitHub organization and GridCraft sample

| Field | Finding | Evidence |
|---|---|---|
| Organization | https://github.com/storytold | Public repository API queried 2026-12-18: 97 repositories on the returned page (the only page; page 2 empty). This is a point-in-time public listing, not a permanent count. |
| License | No single organization-wide license | Repository metadata varies: `gridcraft` Apache-2.0 (dual MIT/Apache terms in LICENSE files), `photocraft` Apache-2.0, `tokencraft` AGPL-3.0, `acadrust` MPL-2.0, `winprint.rs` BSD-3-Clause, and multiple repositories with no SPDX license metadata. Check each repository and all bundled dependencies/assets before any reuse. |
| Representative app | GridCraft, a Rust spreadsheet and data-analysis app; chosen for its dense tabular interface relevance | README, Apache/MIT license and NOTICE, grid UI source and tests inspected at upstream `main` commit `9bdd8e9f47f5de22da6d41a4e7849948c3914a68`. |

### Organization-level observations

The public organization spans unrelated generations and domains, including older voice-conversion/Unreal projects, ArtCraft creative apps, shared tooling/libraries, and repositories without a declared license. A repository name or organization membership is not evidence of a common product, architecture, license, or maintenance level. The website's “seventeen apps” lineup is a product catalog and must not be conflated with the total organization repository count.

### GridCraft source observations and StatForge applications

1. **Separate the UI from the domain engine.** GridCraft README describes a layered Cargo workspace with `ui-egui` separated from engine/model/calculation crates; its UI source is distinct from calculation and file-I/O layers. **StatForge:** preserve a strict UI-to-`EngineGateway` boundary so UI rendering and engine execution can evolve and be tested independently. This is a directional lesson, not an endorsement of Rust/egui for the native Compose app.
2. **Render only the visible grid region.** `crates/ui-egui/src/grid.rs` explicitly describes virtualized painting; `grid/show.rs` derives geometry from the viewport, adjusts scrolling, and paints the sheet panes. **StatForge:** Data Studio needs viewport/windowed rendering and bounded work per frame; use Android Compose lazy/paging techniques appropriate to the app rather than porting this implementation.
3. **Treat frozen panes and selection as first-class geometry/state.** The GridCraft grid code models pane row/column spans, frozen panes, selection ranges, active-cell visibility and keyboard navigation. **StatForge:** freeze headers/identifier columns, range selection, scrolling and keyboard focus should have explicit state and tests; avoid assuming a table is just a column of independently scrolling rows.
4. **Expose commands as an explicit interaction contract.** GridCraft README says its ribbon/menu/dialog/keyboard/mouse interactions map to commands reachable through JSON control, MCP or CLI. **StatForge:** centralize user intents into typed actions dispatched through the gateway boundary where appropriate, giving tests a stable seam; do not add an agent protocol unless required by the StatForge contract.
5. **Test interaction and geometry beyond screenshots.** The repository includes grid unit tests and integration tests for selection, fill, scrolling, worksheet density and sheet tabs. **StatForge:** cover selection movement, scroll/windowing, edits and focus behavior with deterministic tests, alongside Compose-visible assertions. This source inspection does not run or validate GridCraft's test suite.
6. **Keep file-format and engine claims distinct from UI.** GridCraft README describes file compatibility and calculation breadth, and explicitly identifies alpha maturity. These are product claims, not independently verified by this APP review. **StatForge:** state engine and format support precisely and report unsupported cases explicitly rather than inheriting another product's completeness language.

### Inspected GridCraft paths

- `README.md` — stated workflow, virtualization, agent command interface, architecture layers, alpha status and license links.
- `LICENSE-APACHE`, `LICENSE-MIT`, `NOTICE` — dual licensing and third-party attribution requirements; `ATTRIBUTION.md` is the detailed bundled asset/dependency attribution inventory.
- `crates/ui-egui/src/grid.rs` — grid features and explicit visible-cell painting description.
- `crates/ui-egui/src/grid/show.rs` — viewport geometry, scroll/zoom, active-cell visibility and pane painting.
- `crates/ui-egui/src/grid/selection.rs` and `crates/ui-egui/src/grid/tests.rs` — selection painting and focused grid tests.
- `crates/ui-egui/tests/it/selection_scroll.rs`, `worksheet_density.rs`, and `sheet_tabs.rs` — interaction test file inventory.

### Reuse boundary and limits

No GridCraft code, test, documentation wording, screenshots, icons, fonts or other assets are copied. Although GridCraft declares permissive MIT/Apache licensing, third-party materials have their own notices and the wordmark/logos are explicitly trademarked in its NOTICE. This study treats it as an architectural and interaction reference only. No claim is made that its implementation is free of defects, accessible, equivalent to a statistical data editor, or applicable to StatForge's Compose dependency/toolchain. All observations are limited to the listed README and source paths.

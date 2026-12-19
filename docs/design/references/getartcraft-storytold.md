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

## Separate pending research: storytold GitHub organization (A-007)

The APP task ledger contains a separate A-007 study of the `storytold` GitHub organization. This A-006 website review does not close that task. Repository-specific source and license review remains outstanding; do not infer one common license or architecture across the organization.

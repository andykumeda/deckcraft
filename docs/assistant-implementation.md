# AI1 — shared assistant host integration

Status: **Verified**, 2026-11-04. Source integration and isolated live-provider acceptance; installation and public releases are separate delivery steps.

| Work | State | Acceptance and evidence |
|---|---|---|
| Establish host contract | Verified | Existing bridge protocol 1 / Controller requests retained. Shared helper owns provider UI and approvals. Deck owns document tools. |
| Baseline | Verified | Required full CI ran before edits. Normal profile without craft-fonts passed fmt/pdf-deps/Clippy and reached 468 passing UI tests, with one missing Option-key glyph case. Supplied pinned fonts make that exact normal-profile UI case pass. A transient workspace opt0 retry overflowed a deep-group test; that exact case passes under the normal profile with pinned fonts. No speculative engine change. |
| Native panel and command wiring | Verified | Private Controller/Proxy lifecycle, existing Sparkle icon, keyboard ownership and headless command reachability. |
| Full MCP parity and document safety | Verified | All 25 descriptors/results, live create/open/edit/Undo/save/reopen/render; retain prior dirty graph and Undo; refuse unacknowledged dirty close/revert and stale turn context. |
| Preview controls | Verified | Absolute profile override, standard-updater opt-out and conditional source stamp. |
| Verification | Verified | Full normal-profile CI passed all eight gates before the final shared pin; all 23 WASM crates pass. Safety tests fail against the original dispatchers and pass with guards restored. Final pinned-source scoped tests, strict all-target Clippy, assets, layers, WASM and fmt are recorded below. |
| Model acceptance | Verified | Actual configured Codex account / gpt-6.1-terra edited visible title in 16.201s using signed helper0.1.6. Undo/Redo/save/reopen/render pass; original dirty graph and Undo unchanged. |
| Install / package | Not started | Owned by delivery coordination; no installed Deck preview is claimed by these source checks. |
| Public release | Not started | No upstream-main push or public release. |

## Architecture

The existing xtask table classifies both MCP and UI as L6; the AGENTS overview calls the UI L7.
This change retains xtask's classifications and adds only the explicit same-layer order
`mcp → ui-egui`, so the UI reuses the existing MCP catalog/server. No engine or lower layer gains
a UI dependency, and no CI workflow is changed.

The GUI dispatcher is shared by external control requests and the embedded panel, including
cancellation/deadlines and bounded asynchronous screenshot admission. The initial turn target is
an IPC correlation token; the host separately records its current presentation/revision/selection
after each admitted operation. This permits tool-owned new/open/Undo changes while refusing a
write into user-changed work.

## Remaining qualification

Native VoiceOver, native IME/clipboard and other-Mac acceptance remain unperformed unless separately recorded by delivery. The direct headless close/revert APIs retain upstream behavior;
this change does not close the entire underlying stability gap.

Shared host libraries are pinned to `1ebb61ac04923c0cd79e11514eddebd38a99793c` (helper 0.1.6, protocol 1), including the Deck-compatible font policy. The installed 0.1.4 helper was not rendered by this integration.

Normal-profile full `cargo xtask ci` passed all eight gates on the integration before the final shared-source/minimum-version pin. All 23 supported wasm crates passed. Final pinned-source acceptance uses an isolated AI config and Codex workspace, normal account HOME/profile, and a verified signed temporary helper installation; production connection settings are untouched. Deck requires helper 0.1.6+, rejecting the older font set and the failed strict-profile 0.1.5 candidate.

## Verification receipts

- Full gate log: `/tmp/deckcraft-assistant-full-ci.log` (fmt, PDF dependencies, strict Clippy, tests, doctests, assets, layers, 23-crate WASM).
- Final pin follow-up PASS: `/tmp/deckcraft-assistant-final-gates.log`; 9 UI assistant tests, 1 desktop preview test, 12 layer tests, strict UI/desktop/xtask all-target Clippy, assets/layers, all23 WASM crates and fmt. Only the UI package uses a transient opt0 build override for bounded code generation; engine stays on its normal profile.
- Safety red proof: `/tmp/deckcraft-assistant-safety-red.log`: original dispatchers fail dirty close/revert, dirty quit and implicit-file-picker regressions. Current dispatchers were restored before final checks.
- Actual model receipt/log: `/tmp/deckcraft-assistant-live-model.log`, elapsed 16201ms, effective `Codex account / gpt-6.1-terra`, signed helper0.1.6. The original dirty presentation retains the exact graph Arc and Undo length after the separate target is edited/saved/reopened.
- Private QA artifacts: `/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-live-acceptance-az7eeg0f/artifacts`: before/after/undo/reopened screenshots, native synthetic deck, slide raster, JSON receipt, and `panel-{600,1440}-{light,dark}.png`. Parent visually reviewed the live edit/Undo/reopen images; source owner inspected narrow dark and wide light captures. The existing narrow ribbon can wrap other command labels; Assistant remains pinned and keyboard operable in both themes and widths.

Screenshots remain private local QA outputs, not published assets. No new asset is added. No CI workflow or engine layer is changed. The helper is required at version0.1.6+; older signed helpers are rejected before spawn and old debug frames before ingestion.

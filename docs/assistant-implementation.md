# AI1 — shared assistant host integration

Status: **Deployed on Mini**, 2026-11-04. Private Assistant Preview; MacBook installation deferred by the owner while offline. No public release.

| Work | State | Acceptance and evidence |
|---|---|---|
| Establish host contract | Verified | Existing bridge protocol 1 / Controller requests retained. Shared helper owns provider UI and approvals. Deck owns document tools. |
| Baseline | Verified | Required full CI ran before edits. Normal profile without craft-fonts passed fmt/pdf-deps/Clippy and reached 468 passing UI tests, with one missing Option-key glyph case. Supplied pinned fonts make that exact normal-profile UI case pass. A transient workspace opt0 retry overflowed a deep-group test; that exact case passes under the normal profile with pinned fonts. No speculative engine change. |
| Native panel and command wiring | Verified | Private Controller/Proxy lifecycle, existing Sparkle icon, keyboard ownership and headless command reachability. |
| Full MCP parity and document safety | Verified | All 25 descriptors/results, live create/open/edit/Undo/save/reopen/render; retain prior dirty graph and Undo; refuse unacknowledged dirty close/revert and stale turn context. |
| Preview controls | Verified | Absolute profile override, standard-updater opt-out and conditional source stamp. |
| Verification | Verified | Full normal-profile CI passed all eight gates before the final shared pin; all 23 WASM crates pass. Safety tests fail against the original dispatchers and pass with guards restored. Final pinned-source scoped tests, strict all-target Clippy, assets, layers, WASM and fmt are recorded below. |
| Model acceptance | Verified | Actual configured Codex account / gpt-6.1-terra edited visible title in 16.201s using signed helper0.1.6. Undo/Redo/save/reopen/render pass; original dirty graph and Undo unchanged. |
| Install / package | Deployed | Mini `/Applications/DeckCraft Assistant Preview.app`, source `a3cf375e`; signed ZIP/DMG and native model acceptance verified below. Standard app unchanged. |
| MacBook preview | Not started | Explicitly deferred by owner: MacBook offline. No further remote retries or Deck installation. |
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

## Mini preview delivery — 2026-11-04

Core source `7c680aa2a6071540dc02241535daf029446c9414`; packaged source
`a3cf375e275e60bdf4429e8a75c1cc4bdbc096e7`. Final committed-source `cargo xtask ci` passed
all eight gates, including all 23 WASM crates (`/private/tmp/deckcraft-assistant-delivery-ci.log`).
Required font input: clean `craft-fonts` checkout `37827adc41fd165f9a9234ac40f94dbad353aa69`.
Font licences and attribution accompany the package. No fonts were copied into this repository.

Versioned artifacts are under `dist/assistant-preview/a3cf375e/`:

| Delivered bytes | SHA-256 |
| --- | --- |
| DMG | `d4a41d9fadfc2b26367e2f6b55cf9466a4c28648070bb5a2b82d6994632538e1` |
| ZIP | `324809337255e4ca2bed0678397b87bfb54c21c380a0067beceeaa5628f3b0f1` |
| Installed native executable | `939597418e5cbcc6f3e70082c19ce333e3c27b818c79f45e945e7635b843a74b` |

Local certificate fingerprint `D7B1B5524FFEB37AB01D3960017BDF6743E3EDFD` and signing identifier
`ai.storyteller.deckcraft.assistant-preview` verified. Not notarized. ZIP extraction, mounted
DMG, copied DMG app and installed bundle signatures passed. Native-file registration is Alternate.
The launcher sets a separate profile and disables standard updates. No earlier preview existed;
standard DeckCraft executable SHA-256 remains
`79a1b1c7883b20b3a7df75792983eed1f383fb7eafad0d44faec819275c63873`.

Actual installed native preview + normal Codex profile + helper0.1.6 / `gpt-6.1-terra` passed
in 19.06 s: exact visible title including its final period, unchanged file until explicit Save,
Undo/Redo, save/reopen and render. Screenshot inspected; no tool rows. The first native fixture
used an unquoted replacement sentence and the model omitted its final period, failing the exact
text assertion; quoting the expected string and its punctuation removed that test ambiguity.
No app source change or weaker assertion was used. Both owned test windows quit normally and
released their OS-assigned loopback listeners. Other documents/profiles were untouched.

Receipts: `/private/tmp/deckcraft-preview-install-mini.log`,
`/private/tmp/deckcraft-preview-native-mini-final.log`,
`/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-preview-native-07802fa_/report.json`.
All source/docs are committed locally. Existing upstream remote grants READ only; no new fork,
new remote, upstream push or public release was created. Native VoiceOver/IME/clipboard and
MacBook Deck acceptance remain pending. Native external-tool changes are outside DeckCraft Undo.


## Latest official base reconciliation — 2026-11-04

Status: **In progress**. The owner reauthorized MacBook delivery and requested latest standard
and private previews on both Macs. Official `v0.15.1` (`9bac60ff53029039c82083ee574c22d74c1541f1`)
is merged into the existing private branch; assistant helper minimum0.1.6, all25 tools, dirty
and stale-target guards, isolated profile, disabled standard updater and source-stamped
packaging are retained. Standard app updates are owned separately and are not part of this
preview installer. No upstream/fork publication is authorized; commits remain local.

| Work | State | Acceptance |
| --- | --- | --- |
| Pre-edit baseline | Verified | `/private/tmp/deckcraft-latest-baseline-ci.log`: all8 gates passed with clean pinned font input37827. Local plan/STATUS and execution-plan files were absent. |
| Official base merge | Verified | Version0.15.1, upstream PPTX media-controls roundtrip and inactive-control-show fixes; preserve existing custom assistant files. Conflicts preserve the custom progress header and new upstream roundtrip test. |
| Final source / package | In progress | Full final CI all8 gates passed; native Terra source acceptance19.131s passed. Signed source-stamped artifacts are next. |
| Mini preview replacement | Not started | Preserve prior a3cf375e rollback, profiles/helper, and standard app; actual installed model/edit/Undo/save/reopen/render. |
| MacBook first preview install | Not started | Separate preview only; same signed artifact, actual installed acceptance. |

Read-only MacBook preflight confirmed AKs-MBPro.local, writable Applications, no existing
DeckCraft Assistant Preview and18GiB free. Package/test data must remain bounded; no unrelated
cleanup is authorized. Exact required fonts checkout37827 is clean and retained.

Merged-source verification: `/private/tmp/deckcraft-latest-final-ci.log` passed all8 gates,
including all23 WASM crates. Native source acceptance `/private/tmp/deckcraft-latest-source-model.log`
passed with configured `gpt-6.1-terra`, signed helper0.1.6, exact visible title edit, Undo/Redo,
save/reopen/render and unchanged prior dirty graph Arc/Undo. Receipt and inspected private
PNG artifacts: `/private/tmp/deckcraft-latest-delivery/source-qa/artifacts/` (19.131s).
No app install is claimed at this source checkpoint; the earlier Mini0.15.0 remains installed.

# AI1 — shared assistant host integration

Status: **Normal assistant-enabled DeckCraft installed and verified on both Macs; top-toolbar toggle available from Home**, 2026-11-05. Active Preview copies are removed on both Macs with verified rollback ZIPs retained; the Mini legacy MCP app shortcut is retired. Previous Preview delivery remains historical. No public release.

The initial workstream table below is historical; current normal-app installation and duplicate
retirement are recorded at the end of this ledger.

| Work | State | Acceptance and evidence |
|---|---|---|
| Establish host contract | Verified | Existing bridge protocol 1 / Controller requests retained. Shared helper owns provider UI and approvals. Deck owns document tools. |
| Baseline | Verified | Required full CI ran before edits. Normal profile without craft-fonts passed fmt/pdf-deps/Clippy and reached 468 passing UI tests, with one missing Option-key glyph case. Supplied pinned fonts make that exact normal-profile UI case pass. A transient workspace opt0 retry overflowed a deep-group test; that exact case passes under the normal profile with pinned fonts. No speculative engine change. |
| Native panel and command wiring | Verified | Private Controller/Proxy lifecycle, existing Sparkle icon, keyboard ownership and headless command reachability. |
| Full MCP parity and document safety | Verified | All 25 descriptors/results, live create/open/edit/Undo/save/reopen/render; retain prior dirty graph and Undo; refuse unacknowledged dirty close/revert and stale turn context. |
| Preview controls | Verified | Absolute profile override, standard-updater opt-out and conditional source stamp. |
| Verification | Verified | Full normal-profile CI passed all eight gates before the final shared pin; all 23 WASM crates pass. Safety tests fail against the original dispatchers and pass with guards restored. Final pinned-source scoped tests, strict all-target Clippy, assets, layers, WASM and fmt are recorded below. |
| Model acceptance | Verified | Latest merged-source Terra19.131s; installed Mini16.95s and MacBook15.06s, helper0.1.6. Exact edit/Undo/Redo/save/reopen/render and source prior-dirty-graph preservation pass. |
| Install / package | Deployed | Both Macs `/Applications/DeckCraft Assistant Preview.app`, version0.15.1/source `dfa02f39`; identical signed bytes and independent installed acceptance. Previous Mini preview retained; standard/config/helper unchanged. |
| MacBook preview | Deployed | First preview install; candidate15.59s and installed15.06s native acceptance passed with normal Codex account. |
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

Native VoiceOver and native IME/clipboard remain unperformed. Both-Mac model/edit acceptance is recorded below. The direct headless close/revert APIs retain upstream behavior;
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

Status: **Deployed on both Macs**. The owner reauthorized MacBook delivery and requested latest standard
and private previews on both Macs. Official `v0.15.1` (`9bac60ff53029039c82083ee574c22d74c1541f1`)
is merged into the existing private branch; assistant helper minimum0.1.6, all25 tools, dirty
and stale-target guards, isolated profile, disabled standard updater and source-stamped
packaging are retained. Standard app updates are owned separately and are not part of this
preview installer. No upstream/fork publication is authorized; commits remain local.

| Work | State | Acceptance |
| --- | --- | --- |
| Pre-edit baseline | Verified | `/private/tmp/deckcraft-latest-baseline-ci.log`: all8 gates passed with clean pinned font input37827. Local plan/STATUS and execution-plan files were absent. |
| Official base merge | Verified | Version0.15.1, upstream PPTX media-controls roundtrip and inactive-control-show fixes; preserve existing custom assistant files. Conflicts preserve the custom progress header and new upstream roundtrip test. |
| Final source / package | Verified | Full final CI all8 gates, native Terra source19.131s, stamped release and signed ZIP/DMG extraction/mount/copy verification passed. |
| Mini preview replacement | Deployed | Source dfa02f39; candidate18.54s and installed16.95s native Terra edit/Undo/Redo/save/reopen/render passed. Prior a3cf375e retained, standard/config/helper unchanged. |
| MacBook first preview install | Deployed | Same signed bytes/source; candidate15.59s and installed15.06s native Terra exact edit/Undo/Redo/save/reopen/render passed. No previous preview existed. |

Read-only MacBook preflight confirmed AKs-MBPro.local, writable Applications, no existing
DeckCraft Assistant Preview and18GiB free. Package/test data must remain bounded; no unrelated
cleanup is authorized. Exact required fonts checkout37827 is clean and retained.

Merged-source verification: `/private/tmp/deckcraft-latest-final-ci.log` passed all8 gates,
including all23 WASM crates. Native source acceptance `/private/tmp/deckcraft-latest-source-model.log`
passed with configured `gpt-6.1-terra`, signed helper0.1.6, exact visible title edit, Undo/Redo,
save/reopen/render and unchanged prior dirty graph Arc/Undo. Receipt and inspected private
PNG artifacts: `/private/tmp/deckcraft-latest-delivery/source-qa/artifacts/` (19.131s).
No app install is claimed at this source checkpoint; the earlier Mini0.15.0 remains installed.


## Latest 0.15.1 package and both-Mac delivery

Delivered source `dfa02f392524c9b23c1d8cc04616efdb24d7adbf` merges the official0.15.1 tag
while preserving the private assistant integration. The source commit is local: upstream
access is READ only; no fork, upstream push or public release was created. Fonts remain the
clean required input `37827adc41fd165f9a9234ac40f94dbad353aa69`.

| Bytes / artifact | SHA-256 |
| --- | --- |
| `dist/assistant-preview/dfa02f39/deckcraft-assistant-preview-0.15.1-dfa02f39-macos-aarch64.dmg` | `9098ddd5a7e995ecb0aa21a817a8a79d982c952173fb0cb4bcf1ecd93aba0c47` |
| Matching ZIP | `3afb6ef5261c893cf64e4d5108e98f196285d29838a53ea086240b349f25a480` |
| Installed native executable, both Macs | `7046140977f312199b60784fa1372606d11656b97dc85c2b6df31df0c056889c` |

The15m07s source-stamped optimized build passed; package ZIP extraction, DMG mounting and
copied-bundle verification passed. Each destination independently checked checksum, full
Info.plist source stamp, CLI version, architecture and the exact local signing certificate
`D7B1B5524FFEB37AB01D3960017BDF6743E3EDFD` / identifier
`ai.storyteller.deckcraft.assistant-preview`. This package is not notarized. An initial
prepare invocation retained a placeholder expected checksum and was refused before mounting
or copying; the corrected invocation used the emitted sidecar checksum. No product change
or installation resulted from that failed preflight.

| Device | State | Candidate native / installed native | Install and preservation |
| --- | --- | --- | --- |
| AKsMini | Deployed |18.54s /16.95s | Prior0.15.0/a3cf375e preview moved intact to rollback; standard app, shared configuration and helper active pointer unchanged. |
| AKs-MBPro.local | Deployed |15.59s /15.06s | First preview install; same bytes; standard app, shared configuration and helper active pointer unchanged. |

All four native runs used isolated app/AI profiles and a synthetic deck, the device's normal
Codex profile/account, configured `gpt-6.1-terra` and helper0.1.6. Exact title equality,
Undo/Redo, unchanged saved file until explicit Save, save/reopen and slide rendering passed.
The test-owned processes exited with code0 and released their OS-assigned loopback sockets;
no existing instance was signalled or unsaved work discarded. Both installed captures were
retrieved/inspected and show the exact visible change and normal chat without tool rows.
Default preview profiles/history were not migrated or copied. The launcher retains its separate
profile, disabled standard updater and Alternate native-file handler. Temporary candidate app
copies were removed after final installed signature checks; QA receipts and images remain.

Mini rollback: `/Users/andy/Library/Craft/app-update-backups/2026-11-04/deckcraft-assistant-preview/previous-yt4b3xfs/DeckCraft Assistant Preview.app`
(sourcea3cf375e, native SHA `939597418e5cbcc6f3e70082c19ce333e3c27b818c79f45e945e7635b843a74b`).
The standard DeckCraft executable SHA remained
`eae8aab1b3a5a56a8a877159a13e85a5f4d088f2ef5154b3e2986001beedc55e` on both Macs during this
preview delivery. Standard0.15.1 updates were separately owned by the coordinator.

Receipts:

- Final full CI, all8 gates including23 WASM crates: `/private/tmp/deckcraft-latest-delivery-final-ci.log`.
- Release/package: `/private/tmp/deckcraft-latest-release.log`, `/private/tmp/deckcraft-latest-package.log`.
- Mini install: `/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-latest-install-qx0pp30b/install-receipt.json`.
- Mini installed native: `/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-preview-native-3qdbh14k/report.json`.
- MacBook install: `/var/folders/z6/7ct4dgns2236tw0d27zdb9s40000gn/T/deckcraft-latest-install-ihmdbbi0/install-receipt.json`.
- MacBook installed native: `/var/folders/z6/7ct4dgns2236tw0d27zdb9s40000gn/T/deckcraft-preview-native-xmc_vzw6/report.json`.
- Copied MacBook reports/private PNGs: `/private/tmp/deckcraft-latest-delivery/book-installed/` on the Mini; scripts/logs remain under `/private/tmp/deckcraft-latest-delivery-dfa02f39/` on the MacBook.

The earlier offline deferral is superseded by the owner's explicit renewed both-Mac request.
Native VoiceOver/IME/clipboard and public distribution remain outside the performed checks;
native external-tool effects remain outside DeckCraft Undo. Source and delivery docs are
committed locally; no upstream-write permission is inferred from installation authorization.


## Single normal app packaging — 2026-11-05

| Work | State | Evidence / limits |
|---|---|---|
| Standard packaging | Verified | `--standard` reuses the existing native0.15.1/source dfa02f39 with standard name/ID/native-file ownership, no Preview profile override, explicit signed repository/bridge and underlying tag/commit metadata. |
| Upstream baseline | Verified | Local official tag v0.15.1=9bac60ff53029039c82083ee574c22d74c1541f1 is an ancestor of dfa02f39; enforced by packaging. |
| Local profile handling | Verified | Mini normal DeckCraft profile has prefs.json/ui.json; no Preview profile present. Shared AI storage already uses the same app ID. No profile files changed. |
| Package tests | Verified | Standard/preview archive identity, update guard, profile/source/signature checks pass; six invalid metadata cases rejected without package output. A ../repo test failed before tightening validation and passes after. |
| Two-Mac installation | Deployed | Coordinator installed the signed normal DeckCraft.app through the integrated launcher; both normal installed paths passed no-model panel/render/profile-preservation checks with helper0.1.7. |
| Launcher update path | In progress | Owned by launcher workstream. Standard wrapper retains --disable-updates so ordinary self-updates cannot remove the assistant. |

No native Rust/UI code changed; the supplied native binary's version/short source are verified
before packaging. Local signing uses exact certificate D7B1B5524FFEB37AB01D3960017BDF6743E3EDFD,
without notarization. Source repository metadata is the explicitly selected existing
storytold/deckcraft remote; no write permission or assistant release feed is implied.

Final package artifacts: `dist/assistant-standard/dfa02f39-underlying/`.
ZIP SHA-256 `22861f4f88ed574a07e0d3854e99ba69c7050e069529e2262312939a6f07f360`;
DMG SHA-256 `b0fd27a531c9177d5d9231bd9f8854284e3494fe6b3f70d50943de10e3cd8dfe`;
signed native SHA-256 `5bfdd37235d9da677b43895aa198703334281be9f2688fa184ffb85f2fde7f03`.
Packager ZIP extraction and DMG mount/copy signatures passed. Both archive-mode verification
scripts pass, as do `bash -n` and `git diff --check`. Full `cargo xtask ci` passed all eight
steps with pinned fonts (including all23 WASM crates; existing WASM warnings remain), log
`/private/tmp/deckcraft-standard-ci-20261105.log`. No new native/UI source or dependency change.
Neither this package test nor historical Preview inference substitutes for the coordinator's
normal-app installed-path acceptance on each Mac. VoiceOver/IME/clipboard not repeated.


### Standard candidate native acceptance — 2026-11-05

| Host | State | Source / exact native hash | Actual configured assistant and checks |
|---|---|---|---|
| AKsMini / arm64 | Verified | dfa02f39 / 5bfdd37235d9da677b43895aa198703334281be9f2688fa184ffb85f2fde7f03 | Codex account / gpt-6.1-terra, helper0.1.6;84.2s. Exact visible title, no save until requested, Undo/Redo, explicit save/reopen/render; owned PID32809 exited0, listener released. |
| AKs-MBPro.local / arm64 | Verified | Same source/hash; independently checked transferred ZIP, native signature and standard ID | Same configured model/helper;15.05s and same native checks; owned PID121 exited0, listener released. |

Both used the signed standard candidate outside /Applications, a disposable document/profile/AI
store/workspace, and the normal local Codex account. No provider/model override was introduced.
Normal installed app/profile, relevant shared AI configuration and app conversations were hashed
before/after and unchanged. Candidate after-edit panel PNGs and saved/reopened slide rasters were
inspected; exact text is `Native standard assistant verified.` including its final period.

Mini receipt: `/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-standard-native-udi0y0q8/report.json`.
Book receipt: `/var/folders/z6/7ct4dgns2236tw0d27zdb9s40000gn/T/deckcraft-standard-native-6t4wdgxn/report.json`.
Copied receipts/PNGs: `/private/tmp/craft-single-app-evidence/deck-{mini,book}/` on Mini.
At this candidate checkpoint, normal installed-path smoke, Preview removal and launcher
delivery were still pending. The later installed-path and retirement records below supersede
that historical delivery state. No installation was performed here.
Physical VoiceOver, IME and clipboard were not repeated.


### Normal installed-path acceptance — 2026-11-05

The coordinator installed the qualified standard candidate through ArtCraft Launcher's integrated
update path at `/Applications/DeckCraft.app` on both Macs. Standard identity
`ai.storyteller.deckcraft`, version0.15.1, native sourcedfa02f39, bridge1 and underlying official
v0.15.1 metadata were independently checked before launch. Native SHA-256 remains
`5bfdd37235d9da677b43895aa198703334281be9f2688fa184ffb85f2fde7f03`.

Both installed paths loaded shared helper0.1.7 and the existing configured Codex account/Terra
route. No inference request was sent. Disposable profile/AI/workspace fixtures opened the same
synthetic baseline; Assistant status became ready and light/dark panel screenshots showed the
new message-box outline. Slide raster output passed. No owner profile, shared AI configuration
or app chat changed, and the installed app remained byte-identical throughout each smoke.
Mini owned PID93017 and Book PID5247 exited normally0 and released their loopback listeners.

Mini receipt: `/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-installed-panel-kha82zub/report.json`.
Book receipt: `/var/folders/z6/7ct4dgns2236tw0d27zdb9s40000gn/T/deckcraft-installed-panel-3axnsa2t/report.json`.
Copied receipts, light/dark PNGs and slide raster:
`/private/tmp/craft-single-app-evidence/deck-installed-{mini,book}/` on Mini.
All four panel PNGs were inspected. The host's dark-mode screenshot also made the synthetic
slide title invisible on the white slide, while the light and independent slide raster retain
it. No document bytes changed. This is an observed host display limitation outside the shared
composer change, not a passing dark document-rendering claim or an attempted engine fix.

The normal app's wrapper keeps ordinary self-updates disabled so an upstream-only package
cannot remove the assistant; ArtCraft Launcher owns compatible replacement. Active Deck Preview removal is complete as recorded below. Launcher configuration and overall
suite inventory remain coordinated centrally; the Deck evidence does not claim the entire
cross-app task is complete.
Physical VoiceOver/IME/clipboard were not repeated.


#### Dark title visibility isolation — 2026-11-05

One additional narrow no-model A/B on the Mini isolated the observed display behavior from the
new helper. The same installed normal native sourcedfa02f39 first opened the synthetic baseline
with Assistant closed. Owned-process-tree snapshots confirmed there was no `craft-assistant`
descendant before either closed-panel screenshot. The light screenshot shows the title; after
switching to dark the title is invisible even though no helper has started. Synchronous document
readback retains the exact title and the synthetic file hash is unchanged.

Later in the same owned process, opening helper0.1.7 and rerendering after the pane resized
restored visible title text in dark mode. This demonstrates redraw-dependent host behavior;
it is not evidence of a permanent dark text-color choice or a diagnosed root cause. It can occur
without any helper process, so the new composer outline is not required to trigger it. No app
or helper source fix was attempted outside the requested scope.

Receipt: `/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-dark-ab-e2yn0s5f/report.json`.
Copied evidence: `/private/tmp/craft-single-app-evidence/deck-dark-ab-mini/`, including
`no-helper-light.png`, `no-helper-dark.png` and `panel-dark.png`; all three were inspected.
Owned PID242 exited normally0, its listener released, and normal installed app/profile/shared
configuration/chat hashes remained unchanged. No model request was sent. No legacy helper
activation or extra installation was needed for this isolation check.


### Preview and legacy shortcut retirement — 2026-11-05

The coordinator verified rollback ZIPs before removing the active
`/Applications/DeckCraft Assistant Preview.app` on both Macs. Read-only checks independently
confirmed both active Preview paths are absent and the normal `/Applications/DeckCraft.app`
remains the qualified assistant-enabled installation. Rollback archives are recovery artifacts,
not additional active application installations.

The Mini's `~/Applications/DeckCraft with MCP.app` legacy shortcut was retired only after known
MCP configuration references were checked; its absence was independently confirmed. Existing
CLI scripts, absolute MCP registrations, credentials, profiles and conversations were preserved.
No source/UI/model changes or additional app installations were made by this documentation
closeout. Candidate model acceptance, final installed no-model rendering and the helper-absent
dark redraw A/B remain the evidence above; the redraw root cause is still unknown and no fix is
claimed. The overall suite task, including normal PDFCraft rollout, is tracked separately and
is not declared complete by this DeckCraft record.


### Discoverable top-toolbar control — 2026-11-05

| Work | State | Acceptance and evidence |
|---|---|---|
| MacBook report diagnosis | Verified | Standard installed source dfa02f39/protocol1 and helper0.1.7; independent installed panel/status/light/dark/render smoke passed, no inference. Existing toggle was only in View ribbon. Receipt `/private/tmp/deckcraft-toolbar-book-before/report.json` on Mini; original Book root ends `deckcraft-installed-panel-z35yqf0n`. Normal profile, AI store and app bytes unchanged; owned PID17886 exited0 and listener released. |
| Title-bar move | Verified | Reuse sparkle toggle beside Light/Dark on every tab, remove View-only duplicate, preserve accessible name and click/keyboard command. Appearance keeps its existing Palette icon in both themes so dark mode does not show two adjacent sparkle icons. Check 600/1440 widths and both themes. |
| Standard package and both-Mac installation | Deployed | Signed standard identity/protocol/source and actual toggle/panel checks on each Mac; preserve rollback and existing data. |

The fresh MacBook check demonstrates the panel is installed and works. The old toggle lived
only in the View ribbon, and startup Home/Backstage does not render a ribbon at all. The title
bar is always rendered, so the move also makes Assistant reachable before opening a deck.
No missing helper or upstream-only app was found.
`plan/STATUS.md` is absent in this checkout. Baseline full CI was started before source changes,
then stopped during cold-cache compilation; it is not a passing baseline claim.

Source qualification: the positioning/accessibility regression failed on the old layout with no
Assistant node on Home, then passed after the move. It checks 600/1440-point light/dark layouts,
adjacency, click/Space toggling, the absence of a second View control, a clean document, and Home
without any presentation. Full `cargo xtask ci` passed all eight gates (fmt, pdf-deps, strict
Clippy, tests, doctests, assets, layers, all23 WASM crates) with the release-pinned craft-fonts
`37827adc41fd165f9a9234ac40f94dbad353aa69`. Log: `/private/tmp/deckcraft-toolbar-ci.log`. Existing
WASM warnings remain. No installation or fresh inference is claimed at this checkpoint; package
and native both-Mac click/panel acceptance remain pending. No provider, helper, protocol or
document-engine change. Physical VoiceOver/IME/clipboard remain untested.

Delivery checkpoint: optimized build of native source `86a35ba2` is running with one Cargo job.
Both hosts independently verified exact current native rollback ZIPs before replacement under
`~/Library/Application Support/Craft/retired-apps/2026-11-05-deck-toolbar.noindex/`; each receipt
records the old native SHA-256 `5bfdd37235d9da677b43895aa198703334281be9f2688fa184ffb85f2fde7f03`.
Verified systems are AKsMini/arm64/macOS27.2 and AKs-MBPro.local/arm64/macOS27.3. No application
replacement has occurred at this checkpoint.

#### Completed top-toolbar delivery — 2026-11-05

Both normal `/Applications/DeckCraft.app` installations are now version0.15.1/native source
`86a35ba2f9ab22a7000ca44c5ce363edc914092d`, based on official v0.15.1/9bac60ff. Their exact signed
native SHA-256 is `f63f1d94ba3acf141d2a7eca79a4a6b30182f4a0ddc2b614d24eab9ba958f92e`. The installed
ArtCraft Launcher performed both protected replacements after independent no-running-Deck checks.
The signed ZIP/DMG extraction, mount/copy and standard archive identity/profile/update-guard
checks passed; invalid metadata was rejected. Artifacts: `dist/toolbar/86a35ba2/`. The native
optimized build used one Cargo job and the same release-pinned permitted fonts as full CI.

| Host | State | Native acceptance and receipt |
|---|---|---|
| AKsMini / arm64 / macOS27.2 | Deployed | Actual top-toolbar click open/close and Home-without-a-deck toggle; helper0.1.7 ready with configured Codex/Terra route;600/1440-point light/dark captures and slide render. Owned PID80763 exited0 and listener released. Receipt `/var/folders/cg/796c5bys74db15ww0b_qvw8c0000gn/T/deckcraft-installed-panel-zz7ag6z3/report.json`. |
| AKs-MBPro.local / arm64 / macOS27.3 | Deployed | Independent same checks, same signed native hash. Owned PID23310 exited0 and listener released. Original receipt `/var/folders/z6/7ct4dgns2236tw0d27zdb9s40000gn/T/deckcraft-installed-panel-2myduo58/report.json`; copied receipt/PNGs `/private/tmp/deckcraft-toolbar-installed-book/` on Mini. |

Representative installed PNGs on each host, including MacBook Home with Assistant open, were
reviewed: the sparkle is distinct from the neighbouring appearance palette in both themes.
All35 functional resource files match the exact pre-update bundle byte-for-byte on both hosts;
AppleDouble `._` archive records are Finder metadata and excluded from that comparison.
Synthetic disk bytes, normal document profiles, shared AI configuration and existing app chats
remained unchanged in both isolated smokes. No inference request was sent. The first candidate
harness used `ui.inspect.home`, which means Backstage over an open presentation, to assert the
empty Home screen; that assertion was corrected to `backstage == "home"`. The corrected candidate
and both installed runs pass; no product code changed for that harness correction.

Exact old application ZIPs and receipts remain in the per-host retirement folder above. The
previous Mini managed cache ZIP/fingerprint are retained under
`~/Library/Caches/Craft Integrated Builds/deckcraft/v0.15.1/before-toolbar-_394no1_/`. Both Macs
still have no active Deck Preview. The owned extracted candidate was unregistered and removed
after verified installed acceptance; only signed archive/cache artifacts remain. No owner
application was closed, no profile merged and no credential/provider route changed.

Native source remains86a35ba2; documentation-only closeout advances the local branch and its
qualified cache fingerprint without changing that signed binary. Existing upstream remote
permissions do not allow a source push; no new fork, upstream-main push, public release or
notarization was attempted. Physical VoiceOver/IME/clipboard and fresh model inference were not
repeated. The unrelated dark-theme redraw limitation recorded earlier remains outside this
change; no engine/parity fix is claimed.

## DeckCraft 0.17 reconciliation — 2026-11-09

| Workstream | State | Evidence and remaining work |
| --- | --- | --- |
| Assistant and updater | Verified | Enabling the assistant disables the ordinary updater even on direct native launches; both updater regressions passed against the pinned release inputs. |
| Turn and input safety | Verified | Presentation changes prevent later helper turns until restart; queued pointer/IME input and slideshow keys fail closed, while synchronous document actions and screenshots remain. Assistant-origin commands cannot control the assistant panel or service through generic execution, batches or the `id` alias; external controls remain available. All 13 focused assistant tests passed, including alias and batch regressions. |
| Merge and release | In progress | Merge conflicts are resolved and all eight full CI stages passed with the exact pinned font checkout and locked offline dependency resolution; wasm passed with two warnings. Logs: `/private/tmp/deckcraft-assistant-focused-20261109-retry.log` and `/private/tmp/deckcraft-v017-full-ci.log`. Signed packaging, native assistant acceptance and protected installation on each Mac remain pending; existing installations are unchanged. |

### DeckCraft 0.17 two-Mac delivery — 2026-11-09

| Workstream | State | Evidence and limitations |
| --- | --- | --- |
| Integrated source | Verified | Two-parent commit `e035264a6e5755f6a26e55896f736016466f83f8` preserves assistant and official v0.17 histories. All eight full CI stages passed with the release-pinned craft-fonts checkout and locked offline dependencies; wasm passed with two warnings. The 13 focused assistant tests and two updater-protection tests passed. Source is on the configured local assistant branch; no upstream push or new remote was attempted. |
| Signed app and CLI | Verified | The GUI and matching arm64 CLI were built and signed from `e035264a`. Independent ZIP extraction and read-only DMG mount verified signature, metadata and matching native bytes; CLI headless MCP initialized and created/inspected a synthetic deck. Artifacts: `/private/tmp/deckcraft-e035-package/`. |
| Mini | Deployed | The app was atomically swapped after a restored-and-verified rollback ZIP. The matching CLI was installed; only the existing MCP command path and PATH symlink changed, with prior settings and symlink target backed up. The exact configured CLI/7990 MCP route inspected synthetic data; installed assistant panel, helper 0.1.7 and light/dark captures passed with normal exit and unchanged profiles. Evidence: `/private/tmp/deckcraft-e035-configured-mini.log`. |
| MacBook | Deployed | Transferred app/CLI bytes and signatures were independently verified. A new 0.17 CLI digest approval was created only for the verified binary; the existing wrapper and MCP arguments remain unchanged, and wrapper diagnosis passed before and after app cutover. The exact configured wrapper/7990 route and installed assistant/helper synthetic smoke passed; normal profiles remained unchanged. Evidence: `/private/tmp/deckcraft-e035-configured-book.log` on that host. |
| Rollback and limits | Verified | Both prior-app ZIPs and CLI/config rollback records are retained under `~/Library/Application Support/Craft/retired-apps/2026-11-09-deckcraft-v017.noindex/`. Previous Mini bundle: `/Applications/.launcher-swap-yenrtw49/DeckCraft.app`; previous MacBook bundle: `/Applications/.launcher-swap-xohjznlm/DeckCraft.app`. No live inference was requested. After the helper observes a presentation change, save and restart before another assistant turn. Queued assistant pointer/IME input and slideshow keys remain disabled until selection-bound execution is implemented; synchronous document commands and bound screenshots remain available. |

## DeckCraft 0.18.1 integration preparation

The local Assistant branch is reconciled with official tag `v0.18.1`
(`7cc73ab1895ed2e30c8afbcada20c70b9ea0a440`). The upstream application and
updater dependency pins remain separate from the existing Assistant fork.
The document-window host, bridge protocol, standard bundle and updater
opt-out packaging are unchanged by this reconciliation.

Prepared source only. The workspace/package version and lockfile references
were checked and the macOS packaging scripts passed shell syntax checks.
Full offline Cargo resolution is blocked by the newly required upstream
Craft library objects not yet cached locally. Run repository CI followed by
standard bundle validation and the Assistant edit/Undo/Redo/save/reopen
acceptance before updating either installed app. No bundle has been delivered.

## Native qualification on a running desktop

The macOS HTML/image round-trip test now uses two synthetic, uniquely named AppKit pasteboards. It exercises the same DeckCraft text and PNG handlers as the application without ever using or restoring the user's general clipboard. The pinned `arboard` 3.7.0 API addition is enabled only in macOS tests; the normal app still uses the standard clipboard constructor. See [`README.DECKCRAFT.md`](../third_party/arboard-3.7.0/README.DECKCRAFT.md) for the original package checksum and license terms. Run `cargo xtask ci` in the same macOS user session with normal AppKit and Metal access; a sandbox that cannot create a private pasteboard or a Metal adapter cannot qualify the native build and should not skip either test. This source change does not install or launch DeckCraft.

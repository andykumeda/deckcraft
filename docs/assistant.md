# Embedded desktop assistant

> **0.17 reconciliation in progress:** After the helper has observed a presentation change, new turns require saving work and restarting DeckCraft because delayed requests cannot identify their originating presentation. Assistant queued pointer/IME input and slideshow keys are temporarily unavailable because their selection is not bound until execution. Synchronous document commands and screenshots remain available. Full source CI passed; signed-package and installed-app verification remain pending.

Normal-app rollout (2026-11-05): `/Applications/DeckCraft.app` now contains the assistant on
both Macs, version0.15.1/native source86a35ba2. The Assistant sparkle toggle is now beside
Light/Dark appearance in the top toolbar, including Home before opening any presentation. It uses normal DeckCraft preferences and the existing
shared assistant store. Both installed paths passed no-model panel/status/render checks with
helper0.1.7; light/dark message-box outlines were inspected. Compatible replacements are owned
by ArtCraft Launcher, while the ordinary upstream self-updater is disabled. The active DeckCraft Assistant Preview copies have been removed on both Macs after verified
rollback ZIPs were retained; the Mini legacy DeckCraft with MCP app shortcut was retired after
its known configuration references were checked. Existing CLI scripts and MCP registrations
were preserved. The overall suite rollout remains separately tracked; this is DeckCraft status. See the
[integration ledger](assistant-implementation.md#normal-installed-path-acceptance--2026-11-05).


Historical Preview delivery (2026-11-04, superseded): `/Applications/DeckCraft Assistant Preview.app`,
version **0.15.1**, delivered source `dfa02f39`, was then separate from standard DeckCraft. Full CI,
signed package checks and actual configured Terra edit/Undo/save/reopen/render passed
independently on the Mini and MacBook. The previous Mini preview is retained for rollback.
Exact evidence and remaining manual checks are in [the integration ledger](assistant-implementation.md#latest-0151-package-and-both-mac-delivery).

The custom desktop host provides an **Assistant** sparkle icon in the top toolbar beside
**Light/Dark appearance**. It is available on every ribbon tab and on Home before opening a
presentation, and opens the shared assistant inside DeckCraft. The helper's gear opens its existing
provider, model and connection settings; the host adds no second provider interface. Browser
inference is unavailable. Host configuration and actual verification are tracked in
[the integration ledger](assistant-implementation.md).

The independently installed Craft assistant owns chat, settings, provider execution and approvals.
This host requires helper **0.1.6 or later**, the first candidate qualified with the permitted font
set and normal Codex-profile startup. Older signed components are rejected before launch; debug
candidates are version-checked before frame ingestion. Update the shared helper before opening
the panel. Protocol compatibility alone does not permit an older font-bearing helper.
DeckCraft owns the presentation operations. The panel exposes all 25 existing MCP tools, with
unchanged descriptors and result/image content, through the same private GUI dispatcher used by
external MCP clients. It starts no network listener. The pre-existing optional `--control` server
remains a separate opt-in loopback interface without authentication.

New/open operations add presentations and preserve existing dirty presentations and their Undo.
Programmatic GUI `file.close` and `file.revert` refuse unsaved changes unless `discard:true` is
explicitly supplied. Raw `app.quit` validates `save`/`discard` booleans and requires an explicit
save/discard choice for dirty presentations; untitled work must first be saved to an exact path.
Programmatic save/saveAs/open/export require explicit file paths (or an existing save path); they
do not silently open native pickers. Explicit menu/UI invocation retains its intended dialogs.
The existing Save/Don't Save and deliberate Revert controls retain their
behavior. The direct engine/headless interfaces retain their existing close/revert behavior.

During a turn the host checks presentation identity, revision and selection before each tool,
then records changes made by that tool. Tool-created/opened presentations remain usable in the
same turn. A user switch or edit stops further actions with a request to start again. Generic
queued GUI input can settle after its control reply; subsequent actions may conservatively need
a fresh turn. Direct document and engine commands are synchronous. Completed edits are never
replayed after a canceled request or an uncertain reply.

Document content required by a task reaches the selected provider through its normal tools.
Provider behavior follows the installed helper and its configured settings; this host does not
promise local-only inference or silently select a fallback connection.

## Custom previews

`DECKCRAFT_PROFILE_DIR` selects an absolute directory for DeckCraft preferences, recents and logs.
Invalid relative overrides fail startup rather than using the ordinary profile. With no override,
the existing platform location remains unchanged. Assistant settings and per-app chats retain the
shared helper's storage convention.

`--disable-updates` blocks both startup and manual checks by the standard DeckCraft updater, so
an official update cannot replace a custom preview. Shared-helper update controls remain in the
assistant. `DECKCRAFT_BUILD_SHA` adds an eight-character source suffix to the desktop `--version`
output when set at build time; unlabelled output remains unchanged.

## Automation and verification

The normal command surface includes `ui.assistant`, `ui.assistant.settings`,
`ui.assistant.send {text,files?}`, `ui.assistant.stop`, `ui.assistant.newChat`,
`ui.assistant.status` and the explicit shared-component update/status/reload controls.
`files` accepts at most 32 exact path strings. An active desktop window and enabled host are
required to send a turn.

The existing MCP interface is documented in [mcp.md](mcp.md). The offscreen QA example
`assistant_shot` accepts JSON-line control requests, bounded waits and screenshot destinations.
It opens a synthetic sample and starts the installed helper only with `{"assistant":true}` in its
script. It does not replace native keyboard, IME, clipboard or VoiceOver qualification.

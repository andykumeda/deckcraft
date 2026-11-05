# Assistant app packaging

Updated 2026-11-05. The requested single-app rollout uses `--standard`; the historical preview
mode remains available for reproducible rollback packaging, not as the intended installed app.

## Normal app with Assistant

```sh
CRAFT_FONTS_DIR=/path/to/reviewed/craft-fonts MACOS_SIGN_IDENTITY=EXACT_CERTIFICATE_SHA1 \
CRAFT_UPDATE_REPOSITORY=owner/repository CRAFT_ASSISTANT_BRIDGE_PROTOCOL=1 \
CRAFT_UPSTREAM_TAG=vVERSION CRAFT_UPSTREAM_SHA=FULL_UPSTREAM_COMMIT \
packaging/macos/assistant-preview.sh --standard --binary target/release/deckcraft \
  --version VERSION --build-sha FULL_CUSTOM_COMMIT --arch aarch64 --output-dir dist/assistant-standard
```

This packages `DeckCraft.app` with normal identity `ai.storyteller.deckcraft`, normal document
preferences and native-file ownership. It retains the Finder PATH setup, without a Preview
profile override. Existing shared AI settings and chats use the same store. Profiles and
credentials are not copied. Preserve any old Preview profile for recovery rather than merging
preferences over the normal profile.

The signed metadata includes the configured repository/protocol and exact underlying official
tag/commit. The packager verifies that the tag resolves to that commit and is an ancestor of
the custom source stamped into the supplied native binary. It rejects missing/invalid metadata.
The ordinary upstream self-updater remains disabled for this launcher-managed build: an
unmodified official package would remove the custom assistant. ArtCraft Launcher must select
and validate an assistant-enabled replacement; packaging alone does not implement that flow.

The existing version, architecture, font notices, exact signing, ZIP extraction and DMG
mount/copy checks apply to both modes. Verify a resulting archive with:

```sh
CRAFT_FONTS_DIR=/path/to/reviewed/craft-fonts \
  packaging/macos/test-assistant-package.sh path/to/archive.zip standard
```

The check validates actual archive metadata, normal profile behavior, updater opt-out, source
and signature, plus rejection of six malformed/missing metadata inputs. Use `preview` for a
historical archive. No installation or public release is performed by either script.

## Historical preview packaging


Earlier previews reused the shared in-window Craft assistant and were installed separately at
`/Applications/DeckCraft Assistant Preview.app` with bundle identity
`ai.storyteller.deckcraft.assistant-preview`. Its launcher sets a separate profile under
`~/Library/Application Support/DeckCraft Assistant Preview` and passes `--disable-updates`.

Build the verified source with the required pinned craft-fonts input and `DECKCRAFT_BUILD_SHA`
set to its full commit, then package the already-built executable:

```sh
CRAFT_FONTS_DIR=/path/to/reviewed/craft-fonts packaging/macos/assistant-preview.sh --binary target/release/deckcraft \
  --version VERSION --build-sha COMMIT --arch aarch64 --output-dir dist/assistant-preview
```

The packager requires the same reviewed font checkout to include its licences and attribution.
It checks version/commit, architecture, updater opt-out, extracted ZIP signatures,
mounted DMG signatures and a copied DMG app before publishing version/commit-named artifacts
and SHA-256 checksums. Set `MACOS_SIGN_IDENTITY` explicitly for the configured local signing
certificate; ad-hoc signing is only for local development. No notarization is performed.

The preview registers as an alternate native-file handler so the standard app retains ownership.
Keep the standard DeckCraft app and existing documents in place. Before replacing an existing
preview, save/quit it normally and retain a rollback copy. Shared helper/configuration updates
use the suite's existing installation path; credentials, chats and provider configuration are
never bundled into the preview. Normal Codex capabilities follow the destination user's Codex
profile and approval policy. App document tool edits use normal Undo; native external tool
changes are governed by Codex and are outside DeckCraft Undo.

Historical status: **0.15.1 Preview was deployed on both Macs** on2026-11-04, source `dfa02f39`.
Active Preview copies were removed on2026-11-05 after verified rollback ZIPs; the normal
assistant-enabled DeckCraft.app is now the installed entry point on both Macs.
Full CI, signed ZIP/DMG extraction/mount/copy checks and independent installed native Terra
edit/Undo/Redo/save/reopen/render passed. Standard apps/configuration/helper remain unchanged
by this preview install. The previous Mini0.15.0 preview is retained for rollback; MacBook
received its first preview. Exact checksums, receipts and remaining manual checks are in
[the delivery ledger](../../docs/assistant-implementation.md#latest-0151-package-and-both-mac-delivery).

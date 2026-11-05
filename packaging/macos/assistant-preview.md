# Assistant preview packaging

The preview reuses the shared in-window Craft assistant. It is installed separately at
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

Status: **Deployed on Mini**, 2026-11-04, packaged source `a3cf375e`. Full final CI, signed
ZIP/DMG extraction/mount/copy checks, installed signature and native Terra edit/Undo/save/reopen
passed. Standard DeckCraft is unchanged. MacBook installation is deferred while offline.
Exact checksums, receipts and remaining manual checks are in [the delivery ledger](../../docs/assistant-implementation.md#mini-preview-delivery--2026-11-04).

Latest0.15.1 reconciliation: full source CI and native Terra acceptance passed; new versioned
artifacts and both-Mac delivery are in progress in the integration ledger. Retain the existing
Mini preview as rollback and use the same signed bytes on the MacBook.

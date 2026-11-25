# DeckCraft vendor note

This vendored dependency is `arboard` 3.7.0, published by the Arboard contributors under `MIT OR Apache-2.0`. The source is the [crates.io 3.7.0 package](https://crates.io/crates/arboard/3.7.0), corresponding to upstream [5f5c8637911ba219edee619105a19b4f74e66a9f](https://github.com/1Password/arboard/tree/5f5c8637911ba219edee619105a19b4f74e66a9f). The original `.crate` SHA-256 was `aeb9553e62312c8756a5979254fc6d7da8bbeb5986a1e17037fab932f7037917`; the original license texts and provenance metadata are retained.

The only dependency patch is the opt-in `appkit-test-pasteboard` feature in `Cargo.toml`, `src/lib.rs` and `src/platform/osx.rs`. It wraps AppKit's unique pasteboard constructor and rejects absent, empty and general pasteboard names before returning a handle. DeckCraft enables it only as a macOS dev dependency, so hosted `cargo xtask ci` can verify the same production HTML/TIFF handling without reading, writing or trying to restore the user's live clipboard. The native application still selects the ordinary platform clipboard through the stock `Clipboard::new()` API. Drop this patch if a future reviewed upstream version exposes an equivalent isolated constructor.

The vendored upstream README has only trailing whitespace normalized; executable source is otherwise unchanged.

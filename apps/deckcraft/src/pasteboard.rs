//! System pasteboard: HTML rich text, and a picture (TIFF on macOS, via arboard).
//!
//! Pages keeps bold, italic and underline when the pasteboard carries HTML plus the same plain
//! words. A shape with no text is copied as an image by the UI; this module only reads a picture
//! back (Keynote's TIFF) as PNG bytes.

/// HTML currently on the pasteboard, when there is some.
pub fn html() -> Option<String> {
    html_on(&mut arboard::Clipboard::new().ok()?)
}

fn html_on(cb: &mut arboard::Clipboard) -> Option<String> {
    let html = cb.get().html().ok()?;
    let html = html.trim();
    if html.is_empty() { None } else { Some(html.to_string()) }
}

/// Write `html` and the plain alternative `text`. `false` when the pasteboard refuses it.
pub fn set_html(html: &str, text: &str) -> bool {
    let Ok(mut cb) = arboard::Clipboard::new() else { return false };
    set_html_on(&mut cb, html, text)
}

fn set_html_on(cb: &mut arboard::Clipboard, html: &str, text: &str) -> bool {
    cb.set_html(html, Some(text)).is_ok()
}

/// The pasteboard picture as PNG bytes (TIFF on macOS is decoded by arboard).
pub fn image_png() -> Option<Vec<u8>> {
    image_png_on(&mut arboard::Clipboard::new().ok()?)
}

fn image_png_on(cb: &mut arboard::Clipboard) -> Option<Vec<u8>> {
    let img = cb.get_image().ok()?;
    let width = u32::try_from(img.width).ok()?;
    let height = u32::try_from(img.height).ok()?;
    let rgba = image::RgbaImage::from_raw(width, height, img.bytes.into_owned())?;
    let mut out = Vec::new();
    rgba.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
    Some(out)
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::borrow::Cow;

    /// Exercise the app's HTML and image handling on AppKit without touching the user clipboard.
    #[test]
    fn html_and_a_picture_round_trip_on_macos() {
        let mut board = Fixture::new().expect("unique AppKit pasteboard is available (never the general board)");
        let mut other = Fixture::new().expect("second unique AppKit pasteboard is available");
        other.0.set_text("unrelated fixture").expect("second private pasteboard is writable");
        assert!(super::set_html_on(&mut board.0, "<b>DeckCraft</b>", "DeckCraft"), "set html");
        let html = super::html_on(&mut board.0).expect("private board contains rich text");
        assert!(html.to_lowercase().contains("<b>deckcraft</b>"), "{html}");
        assert_eq!(board.0.get_text().expect("private board contains plain text"), "DeckCraft");
        assert!(super::html_on(&mut other.0).is_none(), "HTML stays on the first private board");
        let img = arboard::ImageData { width: 1, height: 1, bytes: Cow::Owned(vec![255, 0, 0, 255]) };
        board.0.set_image(img).expect("set image");
        let png = super::image_png_on(&mut board.0).expect("png");
        let decoded = image::load_from_memory(&png).expect("decode").to_rgba8();
        let p = decoded.get_pixel(0, 0);
        assert!(p[0] > 200 && p[1] < 40 && p[3] > 200, "{p:?}");
        assert_eq!(other.0.get_text().expect("second fixture is unchanged"), "unrelated fixture");
        assert!(super::image_png_on(&mut other.0).is_none(), "image stays on the first private board");
    }

    struct Fixture(arboard::Clipboard);

    impl Fixture {
        fn new() -> Result<Self, arboard::Error> {
            arboard::Clipboard::new_unique_pasteboard().map(Self)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = self.0.clear();
        }
    }
}

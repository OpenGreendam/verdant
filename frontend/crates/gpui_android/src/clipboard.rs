//! Android clipboard abstraction with safe host/unavailable fallback.

use gpui::ClipboardItem;
use std::sync::Mutex;

/// Clipboard transport abstraction so Android JNI `ClipboardManager` calls and
/// non-JNI host tests share the same `read_from_clipboard` / `write_to_clipboard` flow.
pub(crate) trait ClipboardBackend {
    fn read(&self) -> Option<ClipboardItem>;
    fn write(&self, item: ClipboardItem);
}

/// Safe fallback clipboard used when JNI env/activity is unavailable (e.g. host unit
/// tests or after `MainEvent::Destroy`).
#[derive(Default)]
pub(crate) struct FallbackClipboard {
    item: Mutex<Option<ClipboardItem>>,
}

impl ClipboardBackend for FallbackClipboard {
    fn read(&self) -> Option<ClipboardItem> {
        self.item.lock().unwrap().clone()
    }

    fn write(&self, item: ClipboardItem) {
        *self.item.lock().unwrap() = Some(item);
    }
}

/// Attempts to read from `primary`, falling back safely to `None` when the backend
/// returns nothing or is unavailable.
pub(crate) fn read_with_fallback(
    primary: Option<&dyn ClipboardBackend>,
    fallback: &FallbackClipboard,
) -> Option<ClipboardItem> {
    primary.and_then(ClipboardBackend::read).or_else(|| fallback.read())
}

/// Writes to `fallback` and, when available, forwards the item to `primary`.
pub(crate) fn write_with_fallback(
    primary: Option<&dyn ClipboardBackend>,
    fallback: &FallbackClipboard,
    item: ClipboardItem,
) {
    fallback.write(item.clone());
    if let Some(primary) = primary {
        primary.write(item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct UnavailableBackend;

    impl ClipboardBackend for UnavailableBackend {
        fn read(&self) -> Option<ClipboardItem> {
            None
        }

        fn write(&self, _item: ClipboardItem) {}
    }

    #[test]
    fn fallback_clipboard_roundtrips_text_without_jni() {
        let fallback = FallbackClipboard::default();
        assert!(read_with_fallback(None, &fallback).is_none());

        write_with_fallback(None, &fallback, ClipboardItem::new_string("verdant".to_owned()));
        let read = read_with_fallback(None, &fallback).expect("fallback item");
        assert_eq!(read.text().as_deref(), Some("verdant"));
    }

    #[test]
    fn unavailable_jni_backend_falls_back_safely() {
        let fallback = FallbackClipboard::default();
        let backend = UnavailableBackend;
        write_with_fallback(Some(&backend), &fallback, ClipboardItem::new_string("abc".into()));
        assert_eq!(
            read_with_fallback(Some(&backend), &fallback).and_then(|i| i.text()).as_deref(),
            Some("abc")
        );
    }
}

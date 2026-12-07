//! Storage Access Framework (SAF) helpers for MIME filtering, `content://` URI
//! validation, and staged cache filename sanitization.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::path::{Path, PathBuf};

/// Returns `true` if `uri` uses Android's `content://` scheme.
pub(crate) fn is_content_uri(uri: &str) -> bool {
    uri.starts_with("content://")
}

/// Maps common file extensions or MIME specs into Android MIME filter strings.
pub(crate) fn normalize_mime_filters(inputs: &[&str]) -> Vec<String> {
    let mut mimes = Vec::new();
    for raw in inputs {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mime = if trimmed.contains('/') {
            trimmed.to_owned()
        } else {
            let ext = trimmed.trim_start_matches('.').to_ascii_lowercase();
            match ext.as_str() {
                "zip" => "application/zip".to_owned(),
                "wav" => "audio/wav".to_owned(),
                "flac" => "audio/flac".to_owned(),
                "mp3" => "audio/mpeg".to_owned(),
                "ogg" => "audio/ogg".to_owned(),
                "mid" | "midi" => "audio/midi".to_owned(),
                "json" => "application/json".to_owned(),
                "txt" => "text/plain".to_owned(),
                "verp" | "vproj" => "application/octet-stream".to_owned(),
                _ => "*/*".to_owned(),
            }
        };
        if !mimes.contains(&mime) {
            mimes.push(mime);
        }
    }
    if mimes.is_empty() {
        mimes.push("*/*".to_owned());
    }
    mimes
}

/// Sanitizes an untrusted SAF display name into a single safe filename component.
pub(crate) fn sanitize_display_name(name: Option<&str>, fallback: &str) -> String {
    let raw = name.unwrap_or("").trim();
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = leaf
        .chars()
        .map(|ch| {
            if ch.is_ascii_control() || ch == '\0' {
                '_'
            } else {
                ch
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        fallback.to_owned()
    } else {
        cleaned
    }
}

/// Computes a safe staged file path under `cache_dir/saf-import/<request_id>-<name>`.
pub(crate) fn staged_cache_path(cache_dir: &Path, request_id: u64, display_name: Option<&str>) -> PathBuf {
    let safe_name = sanitize_display_name(display_name, "document");
    cache_dir.join("saf-import").join(format!("{request_id}-{safe_name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_extensions_and_mimes() {
        assert_eq!(normalize_mime_filters(&["zip", ".wav", "audio/wav"]), vec![
            "application/zip",
            "audio/wav",
        ]);
        assert_eq!(normalize_mime_filters(&[]), vec!["*/*"]);
    }

    #[test]
    fn sanitizes_display_names_against_traversal() {
        assert_eq!(sanitize_display_name(Some("../../evil.zip"), "doc"), "evil.zip");
        assert_eq!(sanitize_display_name(Some(".."), "doc"), "doc");
        assert_eq!(sanitize_display_name(Some(""), "doc"), "doc");
        assert_eq!(sanitize_display_name(Some("voice-pack.zip"), "doc"), "voice-pack.zip");
    }

    #[test]
    fn checks_content_uri_scheme() {
        assert!(is_content_uri("content://com.android.externalstorage.documents/document/1"));
        assert!(!is_content_uri("file:///tmp/test"));
    }
}

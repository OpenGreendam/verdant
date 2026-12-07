//! Deprecated re-export facade for [`verdant_domain::voice_format`].

pub use verdant_domain::voice_format::*;

#[cfg(test)]
mod tests {
    #[test]
    fn reexport_facade_exposes_voice_format_api() {
        assert_eq!(super::SCHEMA, verdant_domain::voice_format::SCHEMA);
        assert_eq!(super::PACKAGE_FILES.len(), 5);
        assert!(super::valid_sha256(&"a".repeat(64)));
    }
}

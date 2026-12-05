//! Storage picture flags (R61-07): `--storage=car|saddlebags|hold` and `--noise-demo`.
//!
//! Only the parser lives here. The storage screen is opened in R61-08 and the noise rings in R61-10.

/// Every `--storage=` name, as the warning lists them.
pub const STORAGE_NAMES: &[&str] = &["car", "saddlebags", "hold"];

/// The storage screen a picture run opens on, with demo items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageDemo {
    Car,
    Saddlebags,
    Hold,
}

/// Parses `car`, `saddlebags` or `hold` (exact lower-case match). Anything else is `None`.
pub fn parse_storage(value: &str) -> Option<StorageDemo> {
    match value {
        "car" => Some(StorageDemo::Car),
        "saddlebags" => Some(StorageDemo::Saddlebags),
        "hold" => Some(StorageDemo::Hold),
        _ => None,
    }
}

/// The warning text for a `--storage=` value that did not parse.
pub fn storage_flag_warning(value: &str) -> String {
    format!(
        "--storage={value}: unknown name; use {}",
        STORAGE_NAMES.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_flag_parses_the_three_names() {
        assert_eq!(parse_storage("car"), Some(StorageDemo::Car));
        assert_eq!(parse_storage("saddlebags"), Some(StorageDemo::Saddlebags));
        assert_eq!(parse_storage("hold"), Some(StorageDemo::Hold));
    }

    #[test]
    fn storage_flag_rejects_other_text() {
        assert_eq!(parse_storage("Car"), None);
        assert_eq!(parse_storage("horse"), None);
        assert_eq!(parse_storage(""), None);
    }

    #[test]
    fn storage_flag_warning_names_the_options() {
        let text = storage_flag_warning("horse");
        assert!(text.contains("car"), "{text}");
        assert!(text.contains("saddlebags"), "{text}");
        assert!(text.contains("hold"), "{text}");
        assert!(text.contains("horse"), "{text}");
    }

    #[test]
    fn storage_flag_default_is_none_and_noise_off() {
        let flags = super::super::TestFlags::default();
        assert_eq!(flags.storage, None);
        assert!(!flags.noise_demo);
    }
}

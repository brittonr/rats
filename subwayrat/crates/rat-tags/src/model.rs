//! Tag data model: validation, parse, format.

const TAG_SEPARATOR: char = ':';
const TAG_UNDERSCORE: u8 = b'_';
const TAG_HYPHEN: u8 = b'-';

/// Format tags as `:tag1:tag2:` string. Empty vec → empty string.
pub fn format(tags: &[String]) -> String {
    if tags.is_empty() {
        String::new()
    } else {
        format!(":{}:", tags.join(":"))
    }
}

/// Parse `:tag1:tag2:` string into a Vec.
pub fn parse(input: &str) -> Vec<String> {
    input
        .split(TAG_SEPARATOR)
        .filter(|tag| !tag.is_empty())
        .map(ToString::to_string)
        .collect()
}

/// Check if a tag string is valid (alphanumeric + underscore + hyphen).
pub fn is_valid(tag: &str) -> bool {
    !tag.is_empty()
        && tag.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || byte == TAG_UNDERSCORE || byte == TAG_HYPHEN
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn format_roundtrip() {
        let tags = vec!["work".to_string(), "urgent".to_string()];
        let serialized = super::format(&tags);
        assert_eq!(serialized, ":work:urgent:");
        assert_eq!(super::parse(&serialized), tags);
    }

    #[test]
    fn format_empty() {
        assert_eq!(super::format(&[]), "");
    }

    #[test]
    fn validates_allowed_and_rejected_inputs() {
        assert!(super::is_valid("work"));
        assert!(super::is_valid("my-tag"));
        assert!(super::is_valid("tag_123"));
        assert!(!super::is_valid(""));
        assert!(!super::is_valid("has space"));
        assert!(!super::is_valid("has:colon"));
    }
}

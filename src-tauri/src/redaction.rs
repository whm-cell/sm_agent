const SECRET_MARKERS: &[&str] = &[
    "token=",
    "token:",
    "api_key=",
    "api_key:",
    "apikey=",
    "apikey:",
    "secret=",
    "secret:",
    "password=",
    "password:",
    "authorization=",
    "authorization:",
    "bearer ",
];

pub fn redact_for_display(value: &str) -> String {
    redact_sensitive_segments(&redact_local_paths(value))
}

pub fn contains_sensitive_marker(value: &str) -> bool {
    let lowered = value.to_ascii_lowercase();
    SECRET_MARKERS.iter().any(|marker| lowered.contains(marker))
}

fn redact_local_paths(value: &str) -> String {
    match std::env::var("HOME") {
        Ok(home) => redact_local_path_with_home(value, &home),
        Err(_) => value.to_string(),
    }
}

fn redact_local_path_with_home(value: &str, home: &str) -> String {
    if home.len() <= 1 {
        return value.to_string();
    }

    value.replace(home, "~")
}

fn redact_sensitive_segments(value: &str) -> String {
    SECRET_MARKERS
        .iter()
        .fold(value.to_string(), |current, marker| {
            redact_after_marker(&current, marker)
        })
}

fn redact_after_marker(value: &str, marker: &str) -> String {
    let lowered = value.to_ascii_lowercase();
    let mut output = String::new();
    let mut cursor = 0;

    while let Some(relative_start) = lowered[cursor..].find(marker) {
        let start = cursor + relative_start;
        let value_start = start + marker.len();
        output.push_str(&value[cursor..value_start]);

        let rest = &value[value_start..];
        let value_length = rest
            .find(|character: char| {
                character.is_whitespace() || matches!(character, '&' | ',' | ';')
            })
            .unwrap_or(rest.len());

        if value_length > 0 {
            output.push_str("[redacted]");
        }

        cursor = value_start + value_length;
    }

    output.push_str(&value[cursor..]);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_home_path_for_display() {
        let redacted =
            redact_local_path_with_home("/Users/alice/.codex/skills/example", "/Users/alice");

        assert_eq!(redacted, "~/.codex/skills/example");
    }

    #[test]
    fn redacts_token_like_values() {
        let redacted = redact_for_display(
            "url=https://example.test/catalog.json?token=abc123 api_key=secret-value",
        );

        assert!(redacted.contains("token=[redacted]"));
        assert!(redacted.contains("api_key=[redacted]"));
        assert!(!redacted.contains("abc123"));
        assert!(!redacted.contains("secret-value"));
    }

    #[test]
    fn detects_sensitive_markers() {
        assert!(contains_sensitive_marker(
            "https://example.test?token=abc123"
        ));
        assert!(contains_sensitive_marker("Authorization: Bearer abc123"));
        assert!(!contains_sensitive_marker(
            "https://example.test/catalog.json"
        ));
    }
}

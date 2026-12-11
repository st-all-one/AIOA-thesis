//! Conditional gate support: scan normalized canonical payloads for forbidden
//! values. Findings carry no offending literal, only a redacted hint.

use crate::json::{self, Json};

pub(crate) const HINT: &str = concat!(
    "remova ator/token do golden",
    "/ctx; saídas grandes viram sha256 + seed/fixture"
);

fn is_separator(ch: char) -> bool {
    !ch.is_ascii_alphanumeric()
        && ch != '-'
        && ch != '_'
        && ch != '/'
        && ch != ':'
        && ch != '.'
        && ch != '@'
        && ch != '='
}

fn redacted(value: &str) -> bool {
    let bare = value.trim_matches(is_separator).to_ascii_lowercase();
    bare.is_empty()
        || bare.contains("redact")
        || bare.chars().all(|ch| ch == '*' || ch == 'x')
}

fn credential_shaped(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let value = ["-----begin", "bearer"]
        .iter()
        .find_map(|marker| lower.find(marker).map(|index| &lower[index + marker.len()..]))
        .or_else(|| {
            ["password=", "secret=", "api_key=", "apikey=", "api-token="]
                .iter()
                .find_map(|marker| lower.split_once(marker).map(|(_, value)| value))
        });
    value.is_some_and(|value| !redacted(value))
}

fn forbidden_token(token: &str) -> bool {
    let bare = token.trim_matches(is_separator);
    email_shaped(bare)
        || path_shaped(bare)
        || timestamp_shaped(bare)
        || uuid_shaped(bare)
}

fn email_shaped(word: &str) -> bool {
    let Some((local, domain)) = word.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && domain
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_alphanumeric()))
}

fn uuid_shaped(word: &str) -> bool {
    let parts: Vec<&str> = word.split('-').collect();
    parts.len() == 5
        && parts[0].len() == 8
        && parts[1].len() == 4
        && parts[2].len() == 4
        && parts[3].len() == 4
        && parts[4].len() == 12
        && word.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-')
}

fn timestamp_shaped(word: &str) -> bool {
    let bytes = word.as_bytes();
    bytes.len() == 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[19] == b'Z'
        && [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
            .iter()
            .all(|index| bytes[*index].is_ascii_digit())
}

fn path_shaped(token: &str) -> bool {
    token.starts_with('/') && token.len() > 1
}

pub(crate) fn scan_value_text(text: &str) -> bool {
    credential_shaped(text) || text.split(is_separator).any(forbidden_token)
}

/// Only string *values* are visited. Keys are deliberately skipped: `token`
/// is a canonical billing field name, not a credential pattern.
fn walk(value: &Json, found: &mut bool) {
    match value {
        Json::Obj(entries) => {
            for (_, child) in entries {
                walk(child, found);
            }
        }
        Json::Arr(values) => {
            for child in values {
                walk(child, found);
            }
        }
        Json::Str(text) => *found |= scan_value_text(text),
        _ => {}
    }
}

/// `text` must be canonical JSON (the parsed, normalized payload stringified).
pub(crate) fn scan_canonical(text: &str) -> Option<usize> {
    let value = json::parse(text).ok()?;
    let mut found = false;
    walk(&value, &mut found);
    if found {
        Some(1)
    } else {
        None
    }
}
#[cfg(test)]
mod e2e_tests {
    use super::HINT;
    use crate::cli::Args;
    use crate::json::{self, Json};
    use crate::manifest;
    use crate::tooling::discover;
    use crate::tooling::gen;
    use std::fs;
    use std::path::{Path, PathBuf};

    const EMAIL: &str = "leak.tester@example.invalid";
    const TOKEN: &str = "Bearer sk-test-4f6a8b2c";
    const SKIP: &str = "secrets gate skipped: golden copy unavailable";

    struct Fixture {
        root: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("repo-secrets-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let base = Path::new(env!("CARGO_MANIFEST_DIR"));
            for relative in discover::collect(base) {
                let source = base.join(&relative);
                let target = root.join(&relative);
                fs::create_dir_all(target.parent().expect("fixture parent")).expect("fixture dir");
                fs::copy(&source, &target).expect("fixture copy");
            }
            Self { root }
        }

        fn verify(&self) -> Json {
            let manifests = manifest::load_all(&self.root).expect("manifests load");
            let mut args = Args::default();
            args.verb = "verify".to_string();
            args.all = true;
            let payload = crate::cli::commands::execute(&args, &self.root, &manifests)
                .expect("verify handler");
            let reports = payload
                .get("gates")
                .and_then(Json::as_arr)
                .expect("gate array");
            assert_eq!(reports.len(), 15);
            let baseline: Vec<&Json> = reports
                .iter()
                .filter(|report| {
                    !matches!(
                        report.get("id").and_then(Json::as_str),
                        Some("secrets.absent" | "gen.only_path")
                    )
                })
                .collect();
            assert_eq!(baseline.len(), 13);
            for report in &baseline {
                assert_eq!(
                    report.get("status").and_then(Json::as_str),
                    Some("pass"),
                    "{}",
                    report.get("id").and_then(Json::as_str).unwrap_or("?")
                );
            }
            reports
                .iter()
                .find(|report| report.get("id").and_then(Json::as_str) == Some("secrets.absent"))
                .expect("conditional gate is registered after the baselines")
                .clone()
        }

        fn inject(&self) {
            let path = self.root.join(gen::golden_path("billing", "ctx"));
            let original = fs::read_to_string(&path).expect("golden copy");
            let injected = original.replace(
                "\"module\":\"billing\"",
                &format!("\"reviewer\":\"{}\",\"auth\":\"{}\",\"module\":\"billing\"", EMAIL, TOKEN),
            );
            assert_ne!(injected, original);
            assert_eq!(
                json::parse(&injected).ok().map(|value| value.stringify()),
                Some(injected.trim().to_string())
            );
            fs::write(&path, injected).expect("inject fake secret");
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn secrets_gate_fails_on_injected_golden_and_skips_without_canonical_copy() {
        let fixture = Fixture::new();
        let clean = fixture.verify();
        assert_eq!(clean.get("status").and_then(Json::as_str), Some("pass"));
        assert_eq!(clean.get("file").and_then(Json::as_str), Some("-"));

        fixture.inject();
        let failed = fixture.verify();
        assert_eq!(failed.get("status").and_then(Json::as_str), Some("fail"));
        assert_eq!(
            failed.get("file").and_then(Json::as_str),
            Some(gen::golden_path("billing", "ctx").as_str())
        );
        let hint = failed.get("hint").and_then(Json::as_str).expect("redacted hint");
        assert_eq!(hint, HINT);
        assert!(!hint.contains(EMAIL));
        assert!(!hint.contains(TOKEN));

        fs::remove_file(fixture.root.join(gen::golden_path("billing", "ctx")))
            .expect("remove injected golden copy");
        let skipped = fixture.verify();
        assert_eq!(skipped.get("status").and_then(Json::as_str), Some("pass"));
        assert_eq!(skipped.get("hint").and_then(Json::as_str), Some(SKIP));
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_values_without_matching_the_token_field_name() {
        let mut canonical = Json::obj();
        canonical.push("token", Json::str("billing"));
        assert_eq!(scan_canonical(&canonical.stringify()), None);

        let mut injected = Json::obj();
        injected.push("token", Json::str("billing"));
        injected.push("owner", Json::str("leak.tester@example.invalid"));
        assert_eq!(scan_canonical(&injected.stringify()), Some(1));
    }
    #[test]
    fn credential_paths_and_generated_values_are_forbidden_but_redactions_are_not() {
        for value in [
            "-----BEGIN PRIVATE KEY-----",
            "Bearer sk-test-4f6a8b2c",
            "password=hunter2",
            "secret=live-key",
            "/home/one/.ssh/id_ed25519",
            "2026-01-02T03:04:05Z",
            "550e8400-e29b-41d4-a716-446655440000",
        ] {
            assert!(scan_value_text(value), "{}", value);
        }
        for value in ["password=REDACTED", "secret=****", "token=billing"] {
            assert!(!scan_value_text(value), "{}", value);
        }
    }

}

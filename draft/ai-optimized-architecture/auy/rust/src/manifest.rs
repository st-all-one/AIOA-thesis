//! Machine-readable module manifests: flat front matter, one key per line.
//! A manifest is the smallest unit an agent must read before changing a module.

use std::fs;
use std::path::Path;

pub(crate) const MODULES: &[&str] = &["billing", "payments"];

const REQUIRED_BILLING: &[&str] = &[
    "id",
    "token",
    "public.contracts",
    "public.events",
    "data.tables",
    "commands.test",
    "commands.verify",
    "commands.context",
    "read_first",
    "invariants",
];

const REQUIRED_PAYMENTS: &[&str] = &[
    "id",
    "token",
    "public.contracts",
    "public.events",
    "commands.test",
    "commands.verify",
    "commands.context",
    "read_first",
    "invariants",
];

#[derive(Clone, Debug)]
pub(crate) struct ManifestError {
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) message: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Manifest {
    pub(crate) id: String,
    pub(crate) token: String,
    pub(crate) path: String,
    pub(crate) contracts: Vec<String>,
    pub(crate) events: Vec<String>,
    pub(crate) tables: Vec<String>,
    pub(crate) commands: Vec<(String, String)>,
    pub(crate) read_first: Vec<String>,
    pub(crate) invariants: Vec<String>,
}

impl Manifest {
    pub(crate) fn command(&self, key: &str) -> Option<&str> {
        self.commands
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

pub(crate) fn manifest_path(module: &str) -> String {
    format!("{}/MANIFEST.md", module)
}

pub(crate) fn load(root: &Path, module: &str) -> Result<Manifest, ManifestError> {
    let relative = manifest_path(module);
    let path = root.join(&relative);
    let text = fs::read_to_string(&path).map_err(|error| ManifestError {
        file: relative.clone(),
        line: 1,
        message: format!("cannot read manifest: {}", error),
    })?;

    let lines: Vec<&str> = text.lines().collect();
    if lines.first().copied().unwrap_or("").trim() != "---" {
        return Err(ManifestError {
            file: relative,
            line: 1,
            message: "manifest must start with ---".to_string(),
        });
    }
    let closing = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.trim() == "---")
        .map(|(index, _)| index)
        .ok_or_else(|| ManifestError {
            file: relative.clone(),
            line: 1,
            message: "manifest needs a closing ---".to_string(),
        })?;
    if lines.iter().skip(closing + 1).any(|line| line.trim() == "---") {
        return Err(ManifestError {
            file: relative,
            line: closing + 1,
            message: "manifest needs exactly two --- delimiters".to_string(),
        });
    }

    let mut fields: Vec<(String, String, usize)> = Vec::new();
    for (index, line) in lines.iter().enumerate().skip(1).take(closing - 1) {
        let number = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            return Err(ManifestError {
                file: relative,
                line: number,
                message: "expected key: value".to_string(),
            });
        };
        let key = key.trim().to_string();
        let value = value.trim().to_string();
        if value.is_empty() {
            return Err(ManifestError {
                file: relative,
                line: number,
                message: format!("empty value for {}", key),
            });
        }
        if fields.iter().any(|(existing, _, _)| existing == &key) {
            return Err(ManifestError {
                file: relative,
                line: number,
                message: format!("duplicate key {}", key),
            });
        }
        fields.push((key, value, number));
    }

    let required: &[&str] = if module == "billing" {
        REQUIRED_BILLING
    } else {
        REQUIRED_PAYMENTS
    };
    for key in required {
        if !fields.iter().any(|(existing, _, _)| existing == key) {
            return Err(ManifestError {
                file: relative,
                line: closing + 1,
                message: format!("missing required key {}", key),
            });
        }
    }
    for (key, _, line) in &fields {
        if !required.contains(&key.as_str()) {
            return Err(ManifestError {
                file: relative,
                line: *line,
                message: format!("unknown key {}", key),
            });
        }
    }

    let get = |key: &str| -> String {
        fields
            .iter()
            .find(|(existing, _, _)| existing == key)
            .map(|(_, value, _)| value.clone())
            .unwrap_or_default()
    };
    let id = get("id");
    if id != module {
        return Err(ManifestError {
            file: relative,
            line: fields[0].2,
            message: format!("id {} does not match directory {}", id, module),
        });
    }
    let token = get("token");
    if token.is_empty() {
        return Err(ManifestError {
            file: relative,
            line: fields[1].2,
            message: "empty token".to_string(),
        });
    }

    let commands = ["test", "verify", "context"]
        .iter()
        .map(|name| (name.to_string(), get(&format!("commands.{}", name))))
        .collect();

    Ok(Manifest {
        id,
        token,
        path: relative,
        contracts: list(&get("public.contracts")),
        events: list(&get("public.events")),
        tables: list(&get("data.tables")),
        commands,
        read_first: list(&get("read_first")),
        invariants: list(&get("invariants")),
    })
}

pub(crate) fn load_all(root: &Path) -> Result<Vec<Manifest>, ManifestError> {
    MODULES
        .iter()
        .map(|module| load(root, module))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repository_manifests() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let manifests = load_all(root).expect("manifests must parse");
        assert_eq!(manifests.len(), 2);
        assert_eq!(manifests[0].token, "billing");
        assert!(manifests[0]
            .command("verify")
            .unwrap()
            .contains("verify module=billing"));
    }
}

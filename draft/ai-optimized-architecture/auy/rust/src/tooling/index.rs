//! `index.json` is generated, never hand-edited. Its hash commits to the
//! manifest bytes in token order, so a silent contract edit cannot pass verify.

use crate::billing::api::AppError;
use crate::fnv::{hex8, OFFSET_BASIS, PRIME};
use crate::json::Json;
use crate::manifest::Manifest;
use std::fs;
use std::path::Path;

pub(crate) const INDEX_PATH: &str = "index.json";

pub(crate) fn manifests_hash(root: &Path, manifests: &[Manifest]) -> Result<String, AppError> {
    let mut sorted: Vec<&Manifest> = manifests.iter().collect();
    sorted.sort_by(|left, right| left.token.cmp(&right.token));
    let mut hash = OFFSET_BASIS;
    for manifest in sorted {
        let bytes = fs::read(root.join(&manifest.path)).map_err(|error| {
            AppError::io(
                format!("cannot hash {}: {}", manifest.path, error),
                "cargo run --bin repo -- --json index --all",
            )
        })?;
        for byte in bytes {
            hash ^= byte as u32;
            hash = hash.wrapping_mul(PRIME);
        }
    }
    Ok(hex8(hash))
}

pub(crate) fn build(manifests: &[Manifest], hash: &str) -> Json {
    let mut sorted: Vec<&Manifest> = manifests.iter().collect();
    sorted.sort_by(|left, right| left.token.cmp(&right.token));
    let modules = sorted
        .iter()
        .map(|manifest| {
            let mut module = Json::obj();
            module.push("id", Json::str(&manifest.id));
            module.push("token", Json::str(&manifest.token));
            module.push("manifest", Json::str(&manifest.path));
            module.push(
                "contracts",
                Json::arr(manifest.contracts.iter().map(|item| Json::str(item)).collect()),
            );
            module.push(
                "events",
                Json::arr(manifest.events.iter().map(|item| Json::str(item)).collect()),
            );
            module.push(
                "tables",
                Json::arr(manifest.tables.iter().map(|item| Json::str(item)).collect()),
            );
            module
        })
        .collect();

    let mut value = Json::obj();
    value.push("@generated", Json::str("repo index"));
    value.push("version", Json::num(1));
    value.push("manifestsHash", Json::str(hash));
    value.push("modules", Json::arr(modules));
    value
}
pub(crate) fn write(root: &Path, value: &Json) -> Result<(), AppError> {
    fs::write(root.join(INDEX_PATH), format!("{}\n", value.stringify())).map_err(|error| {
        AppError::io(
            format!("cannot write {}: {}", INDEX_PATH, error),
            "cargo run --bin repo -- --json index --all",
        )
    })
}

pub(crate) fn read(root: &Path) -> Result<Json, AppError> {
    let text = fs::read_to_string(root.join(INDEX_PATH)).map_err(|error| {
        AppError::io(
            format!("cannot read {}: {}", INDEX_PATH, error),
            "cargo run --bin repo -- --json index --all",
        )
    })?;
    crate::json::parse(&text).map_err(|error| {
        AppError::new(
            "E_SCHEMA",
            format!("{} is not valid JSON: {}", INDEX_PATH, error),
            "cargo run --bin repo -- --json index --all",
        )
    })
}

pub(crate) fn stored_hash(value: &Json) -> Option<&str> {
    value.get("manifestsHash").and_then(Json::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fnv::fnv1a_32;

    #[test]
    fn hash_matches_reference_fnv_over_concatenated_manifests() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let manifests = crate::manifest::load_all(root).expect("manifests parse");
        let mut bytes = Vec::new();
        let mut sorted = manifests.clone();
        sorted.sort_by(|left, right| left.token.cmp(&right.token));
        for manifest in sorted {
            bytes.extend(fs::read(root.join(manifest.path)).expect("manifest bytes"));
        }
        assert_eq!(
            manifests_hash(root, &manifests).unwrap(),
            hex8(fnv1a_32(&bytes))
        );
    }
}

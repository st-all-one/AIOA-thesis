//! Context is budgeted: three files by default, all with `--full`.
//! Every answer ends with the verify command, so the next step is never guessed.

use crate::json::Json;
use crate::manifest::Manifest;

pub(crate) const DEFAULT_BUDGET: usize = 3;

pub(crate) fn build(manifest: &Manifest, full: bool) -> Json {
    let all = &manifest.read_first;
    let taken = if full {
        all.len()
    } else {
        DEFAULT_BUDGET.min(all.len())
    };
    let dropped = all.len() - taken;
    let reason = if dropped > 0 {
        format!("read_first budget: {} of {}; use --full", taken, all.len())
    } else {
        "--full: no budget applied".to_string()
    };

    let mut value = Json::obj();
    value.push("module", Json::str(&manifest.id));
    value.push(
        "token",
        Json::str(&manifest.token),
    );
    value.push(
        "read_first",
        Json::arr(
            all.iter()
                .take(taken)
                .map(|file| Json::str(file))
                .collect(),
        ),
    );
    value.push("truncated", Json::boolean(dropped > 0));
    value.push("dropped", Json::num(dropped as i64));
    value.push("reason", Json::str(reason));
    value.push("invariants", Json::arr(
        manifest.invariants.iter().map(|item| Json::str(item)).collect(),
    ));
    value.push(
        "verify",
        Json::str(format!("repo verify module={}", manifest.id)),
    );
    value
}

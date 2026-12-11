//! Fourteen baseline gates plus one conditional gate, fixed order, accumulated
//! failures. Each gate reads files: nothing here merely declares a name.

use crate::billing::api::AppError;
use crate::json::Json;
use crate::manifest::{self, Manifest};
use crate::tooling::ctx;
use crate::tooling::discover;
use crate::tooling::gen;
use crate::tooling::index;
use crate::tooling::secrets;
use std::path::{Path, PathBuf};
use std::time::Instant;

const EXPECTED_OPS: &[&str] = &["issue_invoice", "cancel_invoice", "add_discount"];

pub(crate) struct GateReport {
    pub(crate) id: &'static str,
    pub(crate) status: &'static str,
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) hint: String,
    pub(crate) ms: u64,
}

impl GateReport {
    pub(crate) fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("id", Json::str(self.id));
        value.push("status", Json::str(self.status));
        value.push("file", Json::str(&self.file));
        value.push("line", Json::num(self.line as i64));
        value.push("hint", Json::str(&self.hint));
        value.push("ms", Json::num(self.ms as i64));
        value
    }
}

struct Finding {
    ok: bool,
    file: String,
    line: usize,
    hint: String,
}

fn pass(hint: impl Into<String>) -> Finding {
    Finding {
        ok: true,
        file: "-".to_string(),
        line: 0,
        hint: hint.into(),
    }
}

fn fail(file: &str, line: usize, hint: impl Into<String>) -> Finding {
    Finding {
        ok: false,
        file: file.to_string(),
        line,
        hint: hint.into(),
    }
}

struct Ctx {
    root: PathBuf,
    manifests: Vec<Manifest>,
    files: Vec<(String, String)>,
}

impl Ctx {
    fn source(&self, relative: &str) -> Option<&str> {
        self.files
            .iter()
            .find(|(path, _)| path == relative)
            .map(|(_, text)| text.as_str())
    }

    fn rust_sources(&self) -> impl Iterator<Item = &(String, String)> {
        self.files
            .iter()
            .filter(|(path, _)| path.ends_with(".rs"))
    }
}

fn manifest_valid(ctx: &Ctx) -> Finding {
    for manifest in &ctx.manifests {
        match manifest::load(&ctx.root, &manifest.id) {
            Ok(parsed) if parsed.id == manifest.id && !parsed.token.is_empty() => {}
            Ok(_) => {
                return fail(
                    &manifest.path,
                    2,
                    "manifest id and token must be non-empty and match the module",
                )
            }
            Err(error) => return fail(&error.file, error.line, error.message),
        }
    }
    if ctx.manifests.len() != manifest::MODULES.len() {
        return fail("MANIFEST.md", 1, "expected one manifest per module");
    }
    pass(format!("{} manifests parsed with all required keys", ctx.manifests.len()))
}

fn token_unique(ctx: &Ctx) -> Finding {
    for (index, manifest) in ctx.manifests.iter().enumerate() {
        if let Some(other) = ctx.manifests.iter().skip(index + 1).find(|other| other.token == manifest.token) {
            return fail(&other.path, 3, format!("duplicate token '{}'", manifest.token));
        }
        if manifest.token != manifest.id {
            return fail(&manifest.path, 3, "token must equal module id");
        }
    }
    pass("billing, payments tokens are unique")
}

fn bare_public(line: &str) -> bool {
    let trimmed = line.trim_start();
    if !trimmed.starts_with("pub ") {
        return false;
    }
    !matches!(
        trimmed[4..].split_whitespace().next(),
        Some("crate" | "super" | "self")
    )
}

fn surface_exports(ctx: &Ctx) -> Finding {
    for (path, text) in ctx.rust_sources() {
        let inside_api = path.ends_with("/api/mod.rs") || path.contains("/api/");
        if inside_api {
            continue;
        }
        for (index, line) in text.lines().enumerate() {
            if bare_public(line) {
                return fail(
                    path,
                    index + 1,
                    "public surface must live in api/; use pub(crate) for internal wiring",
                );
            }
        }
    }
    for manifest in &ctx.manifests {
        let api = format!("{}/api/mod.rs", manifest.id);
        let Some(text) = ctx.source(&api) else {
            return fail(&api, 1, "module needs an explicit public surface");
        };
        for contract in &manifest.contracts {
            let exports = text
                .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                .any(|word| word == contract);
            let reexported = text.contains("pub use") && exports;
            if !reexported {
                return fail(&api, 1, format!("contract {} is not re-exported", contract));
            }
        }
    }
    pass("all public items are in api/ and every manifest contract is exported")
}

fn boundary_imports(ctx: &Ctx) -> Finding {
    for (path, text) in ctx.rust_sources() {
        let in_use_cases = path.starts_with("billing/use-cases/");
        let in_payments = path.starts_with("payments/");
        let in_billing_api = path.starts_with("billing/api/");
        if !in_use_cases && !in_payments && !in_billing_api {
            continue;
        }
        for (index, line) in text.lines().enumerate() {
            let import = line.trim_start().starts_with("use ");
            if in_use_cases && import {
                for forbidden in ["adapters", "crate::cli", "crate::tooling", "payments::", "std::time", "std::env"] {
                    if line.contains(forbidden) {
                        return fail(path, index + 1, format!("use cases cannot import {}", forbidden));
                    }
                }
            }
            if in_billing_api && import && line.contains("adapters") {
                return fail(path, index + 1, "api/ cannot import adapters");
            }
            if in_payments && import && line.contains("billing::") && !line.contains("billing::api") {
                return fail(path, index + 1, "payments may import billing/api only");
            }
        }
    }
    pass("use cases depend on ports; payments imports billing/api only")
}

fn boundary_data(ctx: &Ctx) -> Finding {
    for (path, text) in ctx.rust_sources() {
        if !path.starts_with("billing/") && !path.starts_with("payments/") {
            continue;
        }
        for (index, line) in text.lines().enumerate() {
            if line.contains("billing.invoices") && path != "billing/adapters/memory.rs" {
                return fail(path, index + 1, "table name belongs only in the in-memory adapter");
            }
            if (path.starts_with("billing/api/") || path.starts_with("billing/use-cases/"))
                && ["SELECT ", "INSERT ", "UPDATE ", "DELETE ", "FROM "]
                    .iter()
                    .any(|keyword| line.contains(keyword))
            {
                return fail(path, index + 1, "SQL does not belong in api/ or use-cases/");
            }
        }
    }
    pass("billing.invoices is named in one adapter only")
}

fn test_located(ctx: &Ctx) -> Finding {
    for module in manifest::MODULES {
        let prefix = format!("{}/tests/", module);
        let found = ctx
            .files
            .iter()
            .find(|(path, text)| path.starts_with(&prefix) && text.contains("#[test]"));
        if found.is_none() {
            return fail(
                &format!("{}/tests", module),
                1,
                "module needs located tests with #[test]",
            );
        }
    }
    pass("each module has tests in its tests/ directory")
}

fn commands_live(ctx: &Ctx) -> Finding {
    let readme = match ctx.source("README.md") {
        Some(text) => text,
        None => return fail("README.md", 1, "README.md is missing"),
    };
    for manifest in &ctx.manifests {
        for key in ["test", "verify", "context"] {
            let Some(command) = manifest.command(key) else {
                return fail(&manifest.path, 1, format!("missing commands.{}", key));
            };
            if !readme.contains(command) {
                return fail("README.md", 1, format!("README must document: {}", command));
            }
            let expected = format!("module={}", manifest.id);
            if (key == "verify" || key == "context") && !command.contains(&expected) {
                return fail(&manifest.path, 1, format!("commands.{} must target {}", key, manifest.id));
            }
            if key == "test" && command != "cargo test" {
                return fail(&manifest.path, 1, "commands.test must be cargo test");
            }
        }
    }
    let cargo = match ctx.source("Cargo.toml") {
        Some(text) if text.contains("name = \"repo\"") && text.contains("src/bin/repo.rs") => text,
        _ => return fail("Cargo.toml", 1, "repo binary must be declared"),
    };
    if ctx.source("src/bin/repo.rs").is_none() || cargo.is_empty() {
        return fail("src/bin/repo.rs", 1, "binary entry point is missing");
    }
    pass("manifest commands map to the repo binary and documented invocations")
}

fn verify_only_gate(ctx: &Ctx) -> Finding {
    let mut callers = Vec::new();
    for (path, text) in ctx.rust_sources().filter(|(path, _)| path != "src/tooling/gates.rs") {
        for (index, line) in text.lines().enumerate() {
            if line.contains("gates::run_all") {
                callers.push((path.clone(), index + 1));
            }
        }
    }
    if callers.len() != 1 || callers[0].0 != "src/cli/commands.rs" {
        let (file, line) = callers.first().cloned().unwrap_or(("src/cli/commands.rs".to_string(), 1));
        return fail(&file, line, "only the verify handler may run the gate suite");
    }
    let cli = ctx.source("src/cli/mod.rs").unwrap_or("");
    if !cli.contains("\"verify\"") {
        return fail("src/cli/mod.rs", 1, "verify must be a registered CLI verb");
    }
    pass("gates run only through `repo verify`")
}

fn ctx_always_verifies(ctx: &Ctx) -> Finding {
    for manifest in &ctx.manifests {
        for full in [false, true] {
            let value = ctx::build(manifest, full);
            let expected = format!("repo verify module={}", manifest.id);
            match value.get("verify").and_then(Json::as_str) {
                Some(actual) if actual == expected => {}
                _ => {
                    return fail(
                        &manifest.path,
                        1,
                        format!("ctx must end with verify=\"{}\"", expected),
                    )
                }
            }
        }
    }
    let source = ctx.source("src/tooling/ctx.rs").unwrap_or("");
    if !source.contains("\"verify\"") {
        return fail("src/tooling/ctx.rs", 1, "ctx builder must emit the verify field");
    }
    pass("ctx ends with the module-specific verify command in both modes")
}

fn index_fresh(ctx: &Ctx) -> Finding {
    let hash = match index::manifests_hash(&ctx.root, &ctx.manifests) {
        Ok(hash) => hash,
        Err(error) => return fail(index::INDEX_PATH, 1, error.message),
    };
    let stored = match index::read(&ctx.root) {
        Ok(value) => value,
        Err(error) => return fail(index::INDEX_PATH, 1, error.message),
    };
    match index::stored_hash(&stored) {
        Some(actual) if actual == hash => {}
        _ => {
            return fail(
                index::INDEX_PATH,
                2,
                format!(
                    "manifestsHash is stale (expected {}); run: cargo run --bin repo -- --json index --all",
                    hash
                ),
            )
        }
    }
    let modules = stored
        .get("modules")
        .and_then(Json::as_arr)
        .map_or(0, |values| values.len());
    if modules != ctx.manifests.len() {
        return fail(index::INDEX_PATH, 2, "index must list every module");
    }
    pass(format!("index manifestsHash {} matches manifests", hash))
}

fn gen_only_path(ctx: &Ctx) -> Finding {
    let events = gen::events_source(&gen::expected_events(&ctx.manifests));
    match ctx.source(gen::EVENTS_PATH) {
        Some(actual) if actual == events && actual.contains("@generated by repo gen") => {}
        _ => {
            return fail(
                gen::EVENTS_PATH,
                1,
                "EVENTS is stale or missing the @generated by repo gen marker",
            )
        }
    }
    let golden = match gen::golden_files(&ctx.manifests) {
        Ok(files) => files,
        Err(error) => return fail(gen::GOLDEN_PREFIX, 1, error.message),
    };
    for path in gen::golden_paths() {
        let expected = golden
            .iter()
            .find(|(candidate, _)| candidate == &path)
            .map(|(_, body)| body.as_str())
            .unwrap_or_default();
        match ctx.source(&path) {
            Some(actual) if actual == expected && actual.contains("@generated by repo gen") => {}
            _ => return fail(&path, 1, format!("{} is stale or unmarked", path)),
        }
    }
    for (path, text) in ctx.rust_sources() {
        if path == "src/tooling/gen.rs" {
            continue;
        }
        for (index, line) in text.lines().enumerate() {
            if line.contains(gen::EVENTS_PATH) || line.contains(gen::GOLDEN_PREFIX) {
                return fail(path, index + 1, "only the gen command may write generated paths");
            }
        }
    }
    pass("generated files match their inputs and have one writer")
}

fn determinism_injected(ctx: &Ctx) -> Finding {
    let forbidden = [
        "SystemTime",
        "Instant::now",
        "rand::",
        "thread_rng",
        "std::env",
        "resolve(",
    ];
    let mut checked = 0usize;
    for (path, text) in &ctx.files {
        if !path.starts_with("billing/use-cases/") || !path.ends_with(".rs") || path.ends_with("mod.rs") {
            continue;
        }
        checked += 1;
        for (index, line) in text.lines().enumerate() {
            for token in forbidden {
                if line.contains(token) {
                    return fail(path, index + 1, format!("use cases must not use {}", token));
                }
            }
            if line.contains("::new(") && !line.contains("AppError::new(") {
                return fail(path, index + 1, "use cases never construct adapters; ports are injected");
            }
        }
        if !text.contains("let span = \"billing.")
            || !text.contains(".span(span,")
            || !text.contains(".log_event(")
        {
            return fail(path, 1, "use case must emit span and log_event under one billing.* name");
        }
    }
    if checked != 3 {
        return fail("billing/use-cases", 1, "expected three use-case files");
    }
    pass("use cases receive clock, ids and ports; no ambient time or randomness")
}

fn errors_structured(ctx: &Ctx) -> Finding {
    let error_source = ctx.source("billing/api/error.rs").unwrap_or("");
    for field in ["pub code:", "pub message:", "pub reproduce:", "pub hint:", "pub retryable:"] {
        if !error_source.contains(field) {
            return fail("billing/api/error.rs", 1, format!("AppError needs field {}", field));
        }
    }
    for (path, text) in &ctx.files {
        if !path.starts_with("billing/use-cases/") || !path.ends_with(".rs") {
            continue;
        }
        if !text.contains("Result<Invoice, AppError>") {
            return fail(path, 1, "use case must return Result<Invoice, AppError>");
        }
        for (index, line) in text.lines().enumerate() {
            for token in ["panic!", "unwrap(", "expect(", "Err(format!", "Err(String"] {
                if line.contains(token) {
                    return fail(path, index + 1, format!("errors must be structured, not {}", token));
                }
            }
        }
    }
    pass("errors carry code, message, reproduce, hint and retryable")
}

fn dispatch_fail_loud(ctx: &Ctx) -> Finding {
    let source = ctx.source("billing/use-cases/mod.rs").unwrap_or("");
    if source.matches("terminal: true").count() != 3
        || source.matches("error: \"E_").count() != 3
    {
        return fail(
            "billing/use-cases/mod.rs",
            1,
            "dispatch table needs three rows with terminal, error and run",
        );
    }
    for op in EXPECTED_OPS {
        if !source.contains(&format!("id: \"{}\"", op))
            || !source.contains(&format!("run: {}::run", op))
        {
            return fail("billing/use-cases/mod.rs", 1, format!("missing dispatch row for {}", op));
        }
    }
    let options = crate::billing::use_cases::op_options();
    let expected: Vec<String> = EXPECTED_OPS.iter().map(|op| op.to_string()).collect();
    if options != expected {
        return fail("billing/use-cases/mod.rs", 1, "dispatch options differ from the closed set");
    }
    let error = AppError::unmatched("op", "nope", &options);
    if error.code != "E_UNMATCHED"
        || !EXPECTED_OPS.iter().all(|op| error.message.contains(op))
        || error.hint.as_deref().map_or(true, |hint| !hint.contains("suggestion"))
    {
        return fail("billing/api/error.rs", 1, "unmatched errors must list valid options and a suggestion");
    }
    pass("unknown operations fail with E_UNMATCHED and the valid options")
}

/// Conditional: active only where canonical CLI/golden artifacts exist.
/// It never replaces a baseline gate, and the hint never echoes a finding.
fn secrets_absent(ctx: &Ctx) -> Finding {
    let golden_paths = gen::golden_paths();
    let generated = gen::golden_files(&ctx.manifests).ok();
    if !golden_paths.iter().all(|path| ctx.source(path).is_some())
        || !golden_paths.iter().all(|path| generated.as_ref().map_or(false, |files| files.iter().any(|(candidate, _)| candidate == path)))
    {
        return pass("secrets gate skipped: golden copy unavailable");
    }
    for path in &golden_paths {
        let text = ctx.source(path).expect("canonical golden copy was verified");
        if let Some(line) = secrets::scan_canonical(text.trim()) {
            return fail(path, line, secrets::HINT);
        }
    }
    for manifest in &ctx.manifests {
        for full in [false, true] {
            let payload = ctx::build(manifest, full).stringify();
            if let Some(line) = secrets::scan_canonical(&payload) {
                return fail(&manifest.path, line, secrets::HINT);
            }
        }
    }
    pass("golden and ctx payloads contain no actor, credential, path or generated value")
}

type GateFn = fn(&Ctx) -> Finding;

const GATES: &[(&str, GateFn)] = &[
    ("manifest.valid", manifest_valid),
    ("token.unique", token_unique),
    ("surface.exports", surface_exports),
    ("boundary.imports", boundary_imports),
    ("boundary.data", boundary_data),
    ("test.located", test_located),
    ("commands.live", commands_live),
    ("verify.only_gate", verify_only_gate),
    ("ctx.always_verifies", ctx_always_verifies),
    ("index.fresh", index_fresh),
    ("gen.only_path", gen_only_path),
    ("determinism.injected", determinism_injected),
    ("errors.structured", errors_structured),
    ("dispatch.fail_loud", dispatch_fail_loud),
    ("secrets.absent", secrets_absent),
];

pub(crate) fn run_all(root: &Path, manifests: &[Manifest]) -> Vec<GateReport> {
    let ctx = Ctx {
        root: root.to_path_buf(),
        manifests: manifests.to_vec(),
        files: discover::collect(root)
            .into_iter()
            .map(|path| {
                let text = discover::read(root, &path).unwrap_or_default();
                (path, text)
            })
            .collect(),
    };

    GATES
        .iter()
        .map(|(id, gate)| {
            let started = Instant::now();
            let finding = gate(&ctx);
            GateReport {
                id,
                status: if finding.ok { "pass" } else { "fail" },
                file: finding.file,
                line: finding.line,
                hint: finding.hint,
                ms: started.elapsed().as_millis() as u64,
            }
        })
        .collect()
}

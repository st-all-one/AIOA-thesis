//! Machine surface: JSON on stdout, logs on stderr, closed exit codes.
//! Every rejection is an AppError with a reproduce command — never prose.

pub(crate) mod commands;

use crate::billing::api::AppError;
use crate::json::Json;
use crate::manifest;
use std::io::Write;
use std::path::Path;

pub(crate) const VERBS: &[&str] = &["index", "ctx", "test", "verify", "run", "gen"];
pub(crate) const OPS: &[&str] = &["issue_invoice", "cancel_invoice", "add_discount"];
pub(crate) const PROJECTIONS: &[&str] = &["json", "summary", "trace", "semantic"];

#[derive(Default)]
pub(crate) struct Args {
    pub(crate) verb: String,
    pub(crate) modules: Vec<String>,
    pub(crate) ops: Vec<String>,
    pub(crate) projections: Vec<String>,
    pub(crate) all: bool,
    pub(crate) full: bool,
    pub(crate) check: bool,
    pub(crate) input: Option<String>,
}

fn options(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn distance(left: &str, right: &str) -> usize {
    let mut row: Vec<usize> = (0..=right.len()).collect();
    for (i, a) in left.bytes().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, b) in right.bytes().enumerate() {
            let old = row[j + 1];
            row[j + 1] = if a == b {
                previous
            } else {
                1 + previous.min(row[j]).min(old)
            };
            previous = old;
        }
    }
    row[right.len()]
}

fn suggestion(value: &str, valid: &[String]) -> String {
    valid
        .iter()
        .min_by_key(|candidate| distance(value, candidate))
        .cloned()
        .unwrap_or_default()
}

fn push_values(
    target: &mut Vec<String>,
    raw: &str,
    name: &str,
    valid: &[String],
) -> Result<(), AppError> {
    for item in raw.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if !valid.iter().any(|candidate| candidate == item) {
            return Err(AppError::new(
                "E_INVALID",
                format!("invalid {} '{}'; valid: {}", name, item, valid.join(",")),
                format!("repo --json {} {}={}", "verify", name, item),
            )
            .with_hint(format!(
                "choose one of: {}; suggestion: {}",
                valid.join(","),
                suggestion(item, valid)
            )));
        }
        if !target.iter().any(|existing| existing == item) {
            target.push(item.to_string());
        }
    }
    Ok(())
}

pub(crate) fn parse(args: &[String]) -> Result<Args, AppError> {
    let mut parsed = Args::default();
    let mut index = 0usize;
    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "--json" => {}
            "--all" => parsed.all = true,
            "--full" => parsed.full = true,
            "--check" => parsed.check = true,
            "--input" => {
                index += 1;
                parsed.input = Some(args.get(index).cloned().ok_or_else(|| {
                    AppError::invalid(
                        "--input needs a JSON argument",
                        "repo --json run op=issue_invoice --input",
                        "pass a quoted JSON object after --input",
                    )
                })?);
            }
            _ if arg.starts_with("module=") => push_values(
                &mut parsed.modules,
                &arg["module=".len()..],
                "module",
                &options(manifest::MODULES),
            )?,
            _ if arg.starts_with("op=") => {
                push_values(&mut parsed.ops, &arg["op=".len()..], "op", &options(OPS))?
            }
            _ if arg.starts_with("projection=") => push_values(
                &mut parsed.projections,
                &arg["projection=".len()..],
                "projection",
                &options(PROJECTIONS),
            )?,
            _ if arg.starts_with('-') => {
                return Err(AppError::invalid(
                    format!("unknown flag '{}'", arg),
                    format!("repo --json {}", args.join(" ")),
                    "use --json, --all, --full, --check or --input",
                ))
            }
            _ if parsed.verb.is_empty() => {
                if !VERBS.contains(&arg.as_str()) {
                    return Err(AppError::unmatched("verb", arg, &options(VERBS)));
                }
                parsed.verb = arg.clone();
            }
            _ => {
                return Err(AppError::invalid(
                    "space-separated values are not accepted",
                    format!("repo --json {}", args.join(" ")),
                    "use key=value, e.g. module=billing (repeat or comma separated)",
                ))
            }
        }
        index += 1;
    }
    if parsed.verb.is_empty() {
        return Err(AppError::unmatched("verb", "", &options(VERBS)));
    }
    Ok(parsed)
}

pub(crate) fn command_string(args: &Args) -> String {
    let mut parts = vec![args.verb.clone()];
    if !args.modules.is_empty() {
        parts.push(format!("module={}", args.modules.join(",")));
    }
    if !args.ops.is_empty() {
        parts.push(format!("op={}", args.ops.join(",")));
    }
    if !args.projections.is_empty() {
        parts.push(format!("projection={}", args.projections.join(",")));
    }
    if args.all {
        parts.push("--all".to_string());
    }
    if args.full {
        parts.push("--full".to_string());
    }
    if args.check {
        parts.push("--check".to_string());
    }
    if let Some(input) = &args.input {
        parts.push(format!("--input {}", input));
    }
    parts.join(" ")
}

fn exit_code(error: &AppError) -> i32 {
    match error.code {
        "E_INVALID" | "E_UNMATCHED" => 2,
        "E_NOT_FOUND" => 3,
        "E_CONFLICT" => 4,
        "E_IO" => 5,
        "E_TIMEOUT" => 6,
        "E_CONFIG" => 7,
        "E_SCHEMA" => 8,
        "E_INTERNAL" => 70,
        _ => 70,
    }
}

fn emit(_command: &str, value: &Json) -> i32 {
    let mut line = value.stringify();
    line.push('\n');
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    match handle.write_all(line.as_bytes()).and_then(|_| handle.flush()) {
        Ok(()) => 0,
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => 0,
        Err(error) => {
            eprintln!("repo: stdout write failed: {}", error);
            5
        }
    }
}

fn success_envelope(command: &str, data: Json) -> Json {
    let mut value = Json::obj();
    value.push("success", Json::boolean(true));
    value.push("command", Json::str(command));
    value.push("data", data);
    value.push("warnings", Json::arr(Vec::new()));
    value
}

fn failure_envelope(command: &str, error: &AppError) -> Json {
    let mut value = Json::obj();
    value.push("success", Json::boolean(false));
    value.push("command", Json::str(command));
    value.push("error", error.to_json());
    value.push("warnings", Json::arr(Vec::new()));
    value
}

pub(crate) fn run(argv: &[String]) -> i32 {
    let args = match parse(argv) {
        Ok(args) => args,
        Err(error) => {
            let command = format!("repo {}", argv.join(" "));
            eprintln!("repo: parse failed: {}", error.code);
            let code = exit_code(&error);
            let written = emit(&command, &failure_envelope(&command, &error));
            return if written != 0 { written } else { code };
        }
    };
    let command = command_string(&args);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifests = match manifest::load_all(root) {
        Ok(manifests) => manifests,
        Err(error) => {
            let failure = AppError::new("E_CONFIG", error.message, format!("repo --json {}", command))
                .with_hint(format!("fix {} at line {}", error.file, error.line));
            eprintln!("repo: manifest failed: {}", failure.code);
            return emit(&command, &failure_envelope(&command, &failure));
        }
    };

    match commands::execute(&args, root, &manifests) {
        Ok(data) => {
            eprintln!("repo: {} ok", command);
            emit(&command, &success_envelope(&command, data))
        }
        Err(error) => {
            eprintln!("repo: {} failed: {}", command, error.code);
            let code = exit_code(&error);
            let envelope = failure_envelope(&command, &error);
            let written = emit(&command, &envelope);
            if written != 0 {
                written
            } else {
                code
            }
        }
    }
}

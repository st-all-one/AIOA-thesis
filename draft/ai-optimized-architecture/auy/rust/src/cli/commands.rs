//! Each verb is a thin, typed adapter over the engine. Validation happens
//! before execution and always names the valid closed set.

use crate::billing::api::AppError;
use crate::cli::Args;
use crate::json::{self, Json};
use crate::manifest::Manifest;
use crate::tooling::{ctx, gen, gates, index, selftest};
use crate::tooling::execute::execute as run_operation;
use std::path::Path;

fn selected<'a>(args: &Args, manifests: &'a [Manifest]) -> Result<Vec<&'a Manifest>, AppError> {
    if args.modules.is_empty() {
        if args.all {
            return Ok(manifests.iter().collect());
        }
        return Err(AppError::invalid(
            "module is required; use --all for every module",
            "repo --json verify",
            "repo --json verify --all or repo --json verify module=billing",
        ));
    }
    args.modules
        .iter()
        .map(|id| {
            manifests
                .iter()
                .find(|manifest| &manifest.id == id)
                .ok_or_else(|| AppError::not_found(
                    format!("module '{}' does not exist", id),
                    format!("repo --json verify module={}", id),
                    "valid modules: billing,payments",
                ))
        })
        .collect()
}

fn single_module<'a>(args: &Args, manifests: &'a [Manifest]) -> Result<&'a Manifest, AppError> {
    if args.all || args.modules.len() != 1 {
        return Err(AppError::invalid(
            "exactly one module= is required for ctx",
            "repo --json ctx --all",
            "repo --json ctx module=billing",
        ));
    }
    selected(args, manifests)?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::new("E_INTERNAL", "module selection empty", "repo --json ctx module=billing"))
}

fn filter_index(value: &Json, modules: &[String]) -> Json {
    let mut output = value.clone();
    if !modules.is_empty() {
        let filtered: Vec<Json> = value
            .get("modules")
            .and_then(Json::as_arr)
            .unwrap_or(&[])
            .iter()
            .filter(|module| {
                module
                    .get("id")
                    .and_then(Json::as_str)
                    .map_or(false, |id| modules.iter().any(|selected| selected == id))
            })
            .cloned()
            .collect();
        output = Json::obj();
        output.push("@generated", Json::str("repo index"));
        output.push("version", Json::num(1));
        output.push("manifestsHash", Json::str(
            value.get("manifestsHash").and_then(Json::as_str).unwrap_or(""),
        ));
        output.push("modules", Json::arr(filtered));
    }
    output
}

pub(crate) fn execute(
    args: &Args,
    root: &Path,
    manifests: &[Manifest],
) -> Result<Json, AppError> {
    match args.verb.as_str() {
        "index" => {
            if args.modules.is_empty() && !args.all {
                return Err(AppError::invalid(
                    "index requires module= or --all",
                    "repo --json index",
                    "repo --json index --all",
                ));
            }
            let hash = index::manifests_hash(root, manifests)?;
            let value = index::build(manifests, &hash);
            index::write(root, &value)?;
            Ok(filter_index(&value, &args.modules))
        }
        "ctx" => {
            let manifest = single_module(args, manifests)?;
            Ok(ctx::build(manifest, args.full))
        }
        "test" => {
            let modules = selected(args, manifests)?;
            let mut value = selftest::run();
            value.push(
                "modules",
                Json::arr(
                    modules
                        .iter()
                        .map(|manifest| Json::str(&manifest.id))
                        .collect(),
                ),
            );
            Ok(value)
        }
        "verify" => {
            let modules = selected(args, manifests)?;
            let reports = gates::run_all(root, manifests);
            let failed: Vec<&gates::GateReport> = reports
                .iter()
                .filter(|report| report.status == "fail")
                .collect();
            let total_ms: u64 = reports.iter().map(|report| report.ms).sum();
            let mut value = Json::obj();
            value.push(
                "module",
                Json::str(
                    &modules
                        .iter()
                        .map(|manifest| manifest.id.as_str())
                        .collect::<Vec<_>>()
                        .join(","),
                ),
            );
            value.push("status", Json::str(if failed.is_empty() { "pass" } else { "fail" }));
            value.push("gates", Json::arr(reports.iter().map(|report| report.to_json()).collect()));
            value.push("passed", Json::num((reports.len() - failed.len()) as i64));
            value.push("failed", Json::num(failed.len() as i64));
            value.push("totalMs", Json::num(total_ms as i64));
            if !failed.is_empty() {
                value.push(
                    "hint",
                    Json::str(format!(
                        "failing gates: {}",
                        failed
                            .iter()
                            .map(|report| report.id)
                            .collect::<Vec<_>>()
                            .join(",")
                    )),
                );
            }
            Ok(value)
        }
        "run" => {
            if !args.modules.is_empty() || args.all || args.full || args.check {
                return Err(AppError::invalid(
                    "run accepts only op=, projection= and --input",
                    "repo --json run module=billing",
                    "repo --json run op=issue_invoice --input '{\"sku\":\"A\",\"amountMinor\":1000}'",
                ));
            }
            if args.ops.len() != 1 {
                return Err(AppError::invalid(
                    "exactly one op= is required",
                    "repo --json run",
                    "valid ops: issue_invoice,cancel_invoice,add_discount",
                ));
            }
            let raw = args.input.as_deref().ok_or_else(|| {
                AppError::schema(
                    "--input is required",
                    "repo --json run op=issue_invoice",
                    "append --input '{\"sku\":\"A\",\"amountMinor\":1000}'",
                )
            })?;
            let input = json::parse(raw).map_err(|error| {
                AppError::schema(
                    format!("invalid JSON input: {}", error),
                    format!("repo --json run op={} --input '{}'", args.ops[0], raw),
                    "send a JSON object with integer fields",
                )
            })?;
            run_operation(&args.ops[0], &input, &args.projections)
        }
        "gen" => {
            if !args.modules.is_empty() || !args.ops.is_empty() || !args.projections.is_empty()
                || args.all || args.full || args.input.is_some()
            {
                return Err(AppError::invalid(
                    "gen accepts only --check",
                    "repo --json gen module=billing",
                    "repo --json gen --check",
                ));
            }
            gen::apply(root, manifests, args.check)
        }
        _ => Err(AppError::unmatched("verb", &args.verb, &["index", "ctx", "test", "verify", "run", "gen"]
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>())),
    }
}

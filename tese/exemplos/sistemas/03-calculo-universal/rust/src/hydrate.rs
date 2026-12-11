use crate::commit::{self, evaluate, fnv1a, ok, projections, strategy_allowed, POLICY};
use crate::contract::{Ast, Envelope, Expression, Policy, Rational, Rounding, StructuredError};

pub fn failure(code: &'static str, message: &'static str, reproduce: &'static str, hint: &'static str) -> Envelope {
    Envelope {
        success: false,
        command: "hydrate",
        data: None,
        error: Some(StructuredError {
            code,
            message,
            reproduce,
            hint,
            retryable: false,
        }),
        warnings: Vec::new(),
    }
}

pub fn policy_mismatch() -> Envelope {
    failure(
        "policy.mismatch",
        "Politica selada divergente.",
        "repo run hydrate --json",
        "Use a politica selada do traco.",
    )
}

pub fn unmatched() -> Envelope {
    Envelope {
        success: false,
        command: "commit",
        data: None,
        error: Some(StructuredError {
            code: "unmatched.operation",
            message: "Operacao desconhecida.",
            reproduce: "repo run <verb> --json",
            hint: "Operacoes validas: commit, hydrate",
            retryable: false,
        }),
        warnings: Vec::new(),
    }
}

fn field(trace_json: &str, name: &str) -> Option<String> {
    let needle = format!("\"{name}\":");
    let mut from = 0;
    while let Some(index) = trace_json[from..].find(&needle) {
        let start = from + index + needle.len();
        let rest = &trace_json[start..];
        let Some(quote) = rest.find('"') else {
            from = start;
            continue;
        };
        let value = &rest[quote + 1..];
        if let Some(end) = value.find('"') {
            return Some(value[..end].to_string());
        }
        from = start;
    }
    None
}

fn integer_field(trace_json: &str, name: &str) -> Option<i128> {
    let needle = format!("\"{name}\":");
    let start = trace_json.find(&needle)? + needle.len();
    let rest = trace_json[start..].trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '-')?;
    rest[..end].parse().ok()
}


fn trace_policy(trace_json: &str) -> Option<Policy> {
    Some(Policy {
        seal_policy_id: field(trace_json, "sealPolicyId")?,
        encoder: field(trace_json, "encoder")?,
        round_strategy: field(trace_json, "roundStrategy")?,
        context_label: field(trace_json, "contextLabel")?,
        actor_hash: field(trace_json, "actorHash")?,
    })
}

fn policies_equal(a: &Policy, b: &Policy) -> bool {
    a.seal_policy_id == b.seal_policy_id
        && a.encoder == b.encoder
        && a.round_strategy == b.round_strategy
        && a.context_label == b.context_label
        && a.actor_hash == b.actor_hash
}

fn trace_ast(trace_json: &str, policy: &Policy) -> Option<Ast> {
    let principal = integer_field(trace_json, "principal")?;
    let n = integer_field(trace_json, "n")?;
    let d = integer_field(trace_json, "d")?;
    let time = u32::try_from(integer_field(trace_json, "time")?).ok()?;
    let strategy = field(trace_json, "strategy")?;
    let places = u32::try_from(integer_field(trace_json, "places")?).ok()?;
    let version = field(trace_json, "version")?;
    if d == 0 || version != commit::ast().version || strategy != policy.round_strategy {
        return None;
    }
    Some(Ast {
        version: commit::ast().version,
        expression: Expression {
            principal,
            rate: Rational { n, d },
            time,
        },
        policy: policy.clone(),
        rounding: Rounding { strategy, places },
    })
}

fn schema_ok(trace_json: &str) -> bool {
    field(trace_json, "version").as_deref() == Some(commit::ast().version)
        && field(trace_json, "strategy").as_deref() == Some(commit::ast().rounding.strategy.as_str())
        && integer_field(trace_json, "places").is_some()
}

pub fn hydrate(trace_json: &str, ctx: &Policy) -> Envelope {
    let Some(trace_strategy) = field(trace_json, "roundStrategy") else {
        return failure(
            "schema.invalid",
            "Traco sem estrategia de arredondamento.",
            "repo run hydrate --json",
            "Reemita o traco com roundStrategy explicito.",
        );
    };
    if !strategy_allowed(&trace_strategy) {
        return failure(
            "schema.invalid",
            "Estrategia de arredondamento nao reconhecida.",
            "repo run hydrate --json",
            "Use NBR5891.",
        );
    }
    if !schema_ok(trace_json) {
        return failure(
            "ast.version",
            "Schema da AST desconhecido.",
            "repo run hydrate --json",
            "Use o schema calc.v1.",
        );
    }
    let Some(trace_policy) = trace_policy(trace_json) else {
        return failure(
            "schema.invalid",
            "Politica selada ausente do traco.",
            "repo run hydrate --json",
            "Reemita o traco com a politica selada completa.",
        );
    };
    if !policies_equal(&trace_policy, &POLICY) {
        return policy_mismatch();
    }
    let Some(signature) = field(trace_json, "signature") else {
        return failure(
            "schema.invalid",
            "Traco sem assinatura.",
            "repo run hydrate --json",
            "Reemita o traco com assinatura.",
        );
    };
    let expected_ast = Ast {
        expression: commit::ast().expression.clone(),
        rounding: commit::ast().rounding.clone(),
        policy: trace_policy.clone(),
        version: commit::ast().version,
    };
    let expected = fnv1a(&crate::commit::canonical_form(
        &expected_ast,
        &evaluate(&commit::ast().expression),
    ));
    if signature != expected {
        return failure(
            "ast.signature",
            "Assinatura da AST divergente.",
            "repo run hydrate --json",
            "Reemita o traco com a assinatura da politica selada.",
        );
    }
    if !policies_equal(ctx, &trace_policy) {
        return policy_mismatch();
    }
    let Some(ast) = trace_ast(trace_json, &trace_policy) else {
        return failure(
            "schema.invalid",
            "AST do traco invalida.",
            "repo run hydrate --json",
            "Reemita o traco com AST completa.",
        );
    };
    let Some(data) = projections(&ast) else {
        return policy_mismatch();
    };
    ok("hydrate", data)
}

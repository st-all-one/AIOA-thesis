use crate::contract::{
    Ast, Envelope, Expression, Policy, Projections, Rational, Rounding, Semantic, StructuredError,
    Trace,
};

pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn rational_json(value: &Rational) -> String {
    format!("{{\"n\":{},\"d\":{}}}", value.n, value.d)
}

fn policy_json(policy: &Policy) -> String {
    format!(
        "{{\"actorHash\":{},\"contextLabel\":{},\"encoder\":{},\"roundStrategy\":{},\"sealPolicyId\":{}}}",
        quote(&policy.actor_hash),
        quote(&policy.context_label),
        quote(&policy.encoder),
        quote(&policy.round_strategy),
        quote(&policy.seal_policy_id),
    )
}

pub fn expression_json(expr: &Expression) -> String {
    format!(
        "{{\"principal\":{},\"rate\":{},\"time\":{}}}",
        expr.principal,
        rational_json(&expr.rate),
        expr.time,
    )
}

fn rounding_json(rounding: &Rounding) -> String {
    format!(
        "{{\"places\":{},\"strategy\":{}}}",
        rounding.places,
        quote(&rounding.strategy),
    )
}

fn ast_json(ast: &Ast) -> String {
    format!(
        "{{\"expression\":{},\"policy\":{},\"rounding\":{},\"version\":{}}}",
        expression_json(&ast.expression),
        policy_json(&ast.policy),
        rounding_json(&ast.rounding),
        quote(ast.version),
    )
}

fn trace_json(trace: &Trace) -> String {
    format!(
        "{{\"ast\":{},\"finalResult\":{},\"roundStrategy\":{},\"signature\":{}}}",
        ast_json(&trace.ast),
        rational_json(&trace.final_result),
        quote(&trace.round_strategy),
        quote(&trace.signature),
    )
}

fn semantic_json(sem: &Semantic) -> String {
    format!(
        "{{\"id\":{},\"name\":{},\"nature\":{},\"value\":{},\"lang\":{},\"status\":{},\"alternative\":{}}}",
        quote(sem.id),
        quote(sem.name),
        quote(sem.nature),
        quote(sem.value),
        quote(sem.lang),
        quote(sem.status),
        quote(sem.alternative),
    )
}

fn error_json(error: &StructuredError) -> String {
    format!(
        "{{\"code\":{},\"hint\":{},\"message\":{},\"reproduce\":{},\"retryable\":{}}}",
        quote(error.code),
        quote(error.hint),
        quote(error.message),
        quote(error.reproduce),
        error.retryable,
    )
}

fn warnings_json(_warnings: &[String]) -> String {
    "[]".to_string()
}

pub fn envelope_json(envelope: &Envelope) -> String {
    let data = match &envelope.data {
        Some(p) => format!("{{\"projections\":{}}}", projections_json(&p.projections)),
        None => "null".to_string(),
    };
    let error = match &envelope.error {
        Some(e) => error_json(e),
        None => "null".to_string(),
    };
    format!(
        "{{\"command\":{},\"data\":{},\"error\":{},\"success\":{},\"warnings\":{}}}",
        quote(envelope.command),
        data,
        error,
        envelope.success,
        warnings_json(&envelope.warnings),
    )
}

pub fn projections_json(projections: &Projections) -> String {
    format!(
        "{{\"json\":{},\"semantic\":{},\"summary\":{},\"trace\":{}}}",
        quote(&projections.json),
        semantic_json(&projections.semantic),
        quote(&projections.summary),
        trace_json(&projections.trace),
    )
}

pub fn pretty(value: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut indent = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for c in value.chars() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                out.push(c);
            }
            '{' | '[' => {
                indent += 1;
                out.push(c);
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
            }
            '}' | ']' => {
                indent = indent.saturating_sub(1);
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
                out.push(c);
            }
            ',' => {
                out.push(c);
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
            }
            ':' => {
                out.push(c);
                out.push(' ');
            }
            c if c.is_whitespace() => {}
            c => out.push(c),
        }
    }
    if indent != 0 || in_string {
        return Err("json invalido".to_string());
    }
    out.push('\n');
    Ok(out)
}

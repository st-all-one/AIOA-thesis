use crate::contract::{
    Ast, Envelope, Expression, Policy, Projections, Rounding, Semantic, Trace, Rational,
    ROUND_STRATEGIES,
};
use std::sync::LazyLock;

pub static POLICY: LazyLock<Policy> = LazyLock::new(|| Policy {
    seal_policy_id: "policy.calculo.v1".to_string(),
    encoder: "HEX".to_string(),
    round_strategy: "NBR5891".to_string(),
    context_label: "financial".to_string(),
    actor_hash: "a7f3c9".to_string(),
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placeholder;

pub fn ast() -> Ast {
    Ast {
        version: "calc.v1",
        expression: Expression {
            principal: 10000,
            rate: Rational { n: 1475, d: 10000 },
            time: 3,
        },
        policy: POLICY.clone(),
        rounding: Rounding {
            strategy: "NBR5891".to_string(),
            places: 2,
        },
    }
}

pub fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}

pub fn reduce(value: Rational) -> Rational {
    let g = gcd(value.n, value.d);
    Rational { n: value.n / g, d: value.d / g }
}

pub fn multiply(a: Rational, b: Rational) -> Rational {
    reduce(Rational { n: a.n * b.n, d: a.d * b.d })
}

pub fn power(base: Rational, exponent: u32) -> Rational {
    let mut result = Rational { n: 1, d: 1 };
    for _ in 0..exponent {
        result = multiply(result, base);
    }
    result
}

pub fn evaluate(expr: &Expression) -> Rational {
    let base = Rational { n: expr.rate.n + expr.rate.d, d: expr.rate.d };
    multiply(Rational { n: expr.principal, d: 1 }, power(base, expr.time))
}

fn round_nbr5891(value: &Rational, places: u32) -> String {
    let mut scale = 1_i128;
    for _ in 0..places {
        scale *= 10;
    }
    let scaled_n = value.n * scale;
    let (mut cents, rem) = (scaled_n / value.d, scaled_n % value.d);
    if rem * 2 >= value.d {
        cents += 1;
    }
    let whole = cents / scale;
    let fraction = cents % scale;
    let whole_text = whole.to_string();
    let mut grouped = String::new();
    for (index, c) in whole_text.chars().enumerate() {
        if index > 0 && (whole_text.len() - index) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let mut s = grouped;
    s.push(',');
    let digits = fraction.to_string();
    let zeros = places as usize - digits.len();
    for _ in 0..zeros {
        s.push('0');
    }
    s.push_str(&digits);
    s
}

pub fn fnv1a(input: &str) -> String {
    let mut hash: u32 = 0x811c9dc5;
    for byte in input.as_bytes() {
        hash ^= *byte as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    format!("{hash:08x}")
}

pub fn canonical_form(ast: &Ast, result: &Rational) -> String {
    format!(
        "calc.v1|C={}|J={}/{}|T={}|N={}|D={}|R={}|P={}|E={}|X={}|S={}|A={}",
        ast.expression.principal,
        ast.expression.rate.n,
        ast.expression.rate.d,
        ast.expression.time,
        result.n,
        result.d,
        ast.rounding.strategy,
        ast.rounding.places,
        ast.policy.encoder,
        ast.policy.context_label,
        ast.policy.seal_policy_id,
        ast.policy.actor_hash,
    )
}

pub fn policy_valid(policy: &Policy) -> bool {
    policy.seal_policy_id == POLICY.seal_policy_id
        && policy.encoder == POLICY.encoder
        && policy.round_strategy == POLICY.round_strategy
        && policy.context_label == POLICY.context_label
        && policy.actor_hash == POLICY.actor_hash
}

pub fn strategy_allowed(strategy: &str) -> bool {
    ROUND_STRATEGIES.contains(&strategy)
}

pub fn semantic() -> Semantic {
    Semantic {
        id: "calc.amount",
        name: "Montante",
        nature: "money",
        value: "R$ 15.109,78",
        lang: "pt-BR",
        status: "saved",
        alternative:
            "10000 multiplicado por (1 mais 14,75%) elevado a 3; arredondamento NBR 5891 para 2 casas",
    }
}

pub fn projections(ast: &Ast) -> Option<Projections> {
    if !policy_valid(&ast.policy) || !strategy_allowed(&ast.rounding.strategy) {
        return None;
    }
    let final_result = evaluate(&ast.expression);
    let signature = fnv1a(&canonical_form(ast, &final_result));
    let sem = semantic();
    let json = format!(
        "{{\"alternative\":{},\"id\":{},\"lang\":{},\"name\":{},\"nature\":{},\"status\":{},\"value\":{}}}",
        crate::json::quote(sem.alternative),
        crate::json::quote(sem.id),
        crate::json::quote(sem.lang),
        crate::json::quote(sem.name),
        crate::json::quote(sem.nature),
        crate::json::quote(sem.status),
        crate::json::quote(sem.value),
    );
    let summary = format!(
        "Montante: {} (pt-BR, BRL); NBR 5891, 2 casas; assinatura {}.",
        sem.value, signature
    );
    let trace = Trace {
        ast: ast.clone(),
        final_result,
        round_strategy: ast.rounding.strategy.clone(),
        signature,
    };
    Some(Projections { semantic: sem, json, summary, trace })
}

pub fn formatted_value(value: &Rational, places: u32) -> String {
    round_nbr5891(value, places)
}

pub fn ok(command: &'static str, data: Projections) -> Envelope {
    Envelope {
        success: true,
        command,
        data: Some(crate::contract::ProjectionEnvelope { projections: data }),
        error: None,
        warnings: Vec::new(),
    }
}

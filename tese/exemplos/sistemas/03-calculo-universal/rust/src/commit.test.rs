use crate::commit::{self, 
    evaluate, formatted_value, fnv1a, ok, projections, strategy_allowed, POLICY,
};
use crate::contract::{Policy, Rational, OPERATIONS, ROUND_STRATEGIES, SYSTEM};
use crate::hydrate::{hydrate, policy_mismatch, unmatched};
use crate::json::{envelope_json, projections_json};

fn golden(name: &str) -> String {
    let path = format!("{}/../golden/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).expect("golden disponivel")
}

fn normalized(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn exact_rational_and_nbr5891_rounding() {
    assert_eq!(evaluate(&commit::ast().expression), Rational { n: 96702579, d: 6400 });
    assert_eq!(formatted_value(&evaluate(&commit::ast().expression), 2), "15.109,78");
}

#[test]
fn deterministic_projections_match_golden() {
    let data = projections(&commit::ast()).expect("projecoes");
    let actual = envelope_json(&ok("commit", data));
    assert_eq!(normalized(&actual), normalized(&golden("commit.json")));
}

#[test]
fn replay_reproduces_same_signature() {
    let data = projections(&commit::ast()).expect("projecoes");
    let trace = projections_json(&data);
    let first = hydrate(&trace, &POLICY);
    let second = hydrate(&trace, &POLICY);
    assert!(first.success && second.success);
    assert_eq!(first.data, second.data);
    assert_eq!(
        first.data.as_ref().unwrap().projections.trace.signature,
        data.trace.signature
    );
    assert_eq!(normalized(&envelope_json(&first)), normalized(&golden("replay.json")));
}

#[test]
fn policy_mismatch_fails() {
    let foreign_ctx = Policy {
        seal_policy_id: "policy.outra.v1".to_string(),
        ..POLICY.clone()
    };
    let data = projections(&commit::ast()).expect("projecoes");
    let replay = hydrate(&projections_json(&data), &foreign_ctx);
    assert_eq!(replay.error.as_ref().map(|e| e.code), Some("policy.mismatch"));
    assert_eq!(normalized(&envelope_json(&replay)), normalized(&golden("policy_mismatch.json")));
}

#[test]
fn pii_absent_from_projections() {
    let data = projections(&commit::ast()).expect("projecoes");
    let rendered = projections_json(&data);
    for needle in ["@", "uuid", "token", "username", "/home/", "2026-"] {
        assert!(!rendered.to_lowercase().contains(needle), "PII: {needle}");
    }
    assert_eq!(POLICY.actor_hash.as_str(), "a7f3c9");
}

#[test]
fn closed_strategy_set() {
    assert_eq!(ROUND_STRATEGIES, ["NBR5891"]);
    assert!(strategy_allowed("NBR5891"));
    assert!(!strategy_allowed("HALF_UP"));
}

#[test]
fn signature_is_stable() {
    assert_eq!(fnv1a("calc.v1|A=a7f3c9"), fnv1a("calc.v1|A=a7f3c9"));
    assert_ne!(fnv1a("calc.v1|A=a7f3c9"), fnv1a("calc.v1|A=a7f3ca"));
}

#[test]
fn error_contracts() {
    assert_eq!(unmatched().error.unwrap().code, "unmatched.operation");
    assert_eq!(policy_mismatch().error.unwrap().code, "policy.mismatch");
    assert_eq!(OPERATIONS, ["commit", "hydrate"]);
    assert_eq!(SYSTEM, "calculo-universal");
}

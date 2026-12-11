mod adapter;
mod commit;
mod contract;
mod hydrate;
mod json;
mod composition;

use std::io::{self, Read, Write};

use contract::{Envelope, OPERATIONS, SYSTEM};

fn usage() -> Envelope {
    Envelope {
        success: false,
        command: "commit",
        data: None,
        error: Some(contract::StructuredError {
            code: "unmatched.operation",
            message: "Operacao desconhecida.",
            reproduce: "repo run <verb> --json",
            hint: "Operacoes validas: commit, hydrate",
            retryable: false,
        }),
        warnings: Vec::new(),
    }
}

fn dispatch(verb: &str, input: Option<&str>) -> Envelope {
    let _ports = composition::ports();
    match verb {
        "commit" => commit::ok("commit", commit::projections(&commit::ast()).expect("AST valida")),
        "hydrate" => hydrate::hydrate(input.unwrap_or("{}"), &commit::POLICY),
        _ => usage(),
    }
}

fn output(envelope: &Envelope, compact: bool) -> String {
    let json = json::envelope_json(envelope);
    if compact {
        json::pretty(&json).unwrap_or(json)
    } else {
        json
    }
}

fn read_stdin() -> String {
    let mut buffer = String::new();
    let _ = io::stdin().read_to_string(&mut buffer);
    buffer
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let verb = args.first().map(|s| s.as_str()).unwrap_or("");
    let envelope = if verb == "hydrate" {
        dispatch(verb, Some(&read_stdin()))
    } else {
        dispatch(verb, None)
    };
    let pretty = args.iter().any(|a| a == "--json" || a == "--pretty");
    println!("{}", output(&envelope, pretty));
    let _ = io::stdout().flush();
    if !envelope.success {
        std::process::exit(2);
    }
    let _ = SYSTEM;
    let _ = OPERATIONS;
}

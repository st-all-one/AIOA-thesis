#[path = "../json.rs"]
mod json;
#[path = "../hash.rs"]
mod hash;
#[path = "../api/mod.rs"]
mod api;
#[path = "../adapters/mod.rs"]
mod adapters;
#[path = "../usecase/mod.rs"]
mod usecase;
#[path = "../composition.rs"]
mod composition;
#[path = "../tests.rs"]
#[cfg(test)]
mod tests;

use crate::api::Receipts;
use crate::composition::Runtime;
use crate::json::Json;
use std::io::Write;

fn emit(value: &Json) -> i32 {
    let mut line = value.stringify();
    line.push('\n');
    let mut stdout = std::io::stdout().lock();
    match stdout.write_all(line.as_bytes()).and_then(|_| stdout.flush()) {
        Ok(()) => 0,
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => 0,
        Err(error) => {
            eprintln!("pagamentos: stdout write failed: {error}");
            5
        }
    }
}

fn envelope(command: &str, data: Json, error: Option<Json>, success: bool, warnings: Vec<Json>) -> Json {
    let mut value = Json::obj();
    value.push("success", Json::boolean(success));
    value.push("command", Json::str(command));
    value.push("data", data);
    if let Some(error) = error {
        value.push("error", error);
    } else {
        value.push("error", Json::Null);
    }
    value.push("warnings", Json::arr(warnings));
    value
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = if args.is_empty() { String::new() } else { args[0].clone() };
    let runtime = Runtime::wired();
    let mut data = Json::obj();
    match command.as_str() {
        "run" if args.get(1).map(String::as_str) == Some("record_received") => {
            let semantic = runtime
                .dispatch(
                    api::SCHEMA,
                    api::EVENT,
                    api::OPERATION,
                    &api::Event::InvoiceIssued(api::InvoiceIssued {
                        invoice_id: "INV-0001".to_string(),
                        amount_minor: 22500,
                    }),
                )
                .expect("declared input");
            data.push("semantic", semantic);
            std::process::exit(emit(&envelope("run", data, None, true, vec![])));
        }
        "run" if args.get(1).map(String::as_str) == Some("replay") => {
            let event = api::Event::InvoiceIssued(api::InvoiceIssued {
                invoice_id: "INV-0001".to_string(),
                amount_minor: 22500,
            });
            for _ in 0..2 {
                let _ = runtime.dispatch(api::SCHEMA, api::EVENT, api::OPERATION, &event);
            }
            let semantic = runtime
                .dispatch(api::SCHEMA, api::EVENT, api::OPERATION, &event)
                .expect("declared input");
            data.push("semantic", semantic);
            data.push("receipt_count", Json::num(runtime.receipts.count() as i64));
            std::process::exit(emit(&envelope("run", data, None, true, vec![])));
        }
        "run" if args.get(1).map(String::as_str) == Some("unmatched") => {
            let error = runtime.dispatch(
                "event/unknown",
                api::EVENT,
                api::OPERATION,
                &api::Event::InvoiceIssued(api::InvoiceIssued {
                    invoice_id: "INV-0001".to_string(),
                    amount_minor: 22500,
                }),
            )
            .expect_err("unknown schema");
            std::process::exit(emit(&envelope(
                "run",
                Json::obj(),
                Some(error.to_json()),
                false,
                vec![],
            )));
        }
        "golden" => {
            let canonical = "{\"amountMinor\":22500,\"emitter\":\"faturamento\",\"event\":\"InvoiceIssued\",\"invoice_id\":\"INV-0001\",\"operation\":{\"id\":\"record_received\"},\"schema\":\"event/1\"}";
            let event_id = hash::sha256_hex(canonical.as_bytes());
            let mut input = Json::obj();
            input.push("schema", Json::str(api::SCHEMA));
            input.push("operation", {
                let mut op = Json::obj();
                op.push("id", Json::str(api::OPERATION));
                op
            });
            input.push("event", Json::str(api::EVENT));
            input.push("emitter", Json::str("faturamento"));
            input.push("invoice_id", Json::str("INV-0001"));
            input.push("amountMinor", Json::num(22500));
            input.push("event_id", Json::str(&event_id));
            let mut receipt = Json::obj();
            receipt.push("id", Json::str("REC-0001"));
            receipt.push("event_id", Json::str(&event_id));
            receipt.push("invoice_id", Json::str("INV-0001"));
            receipt.push("amountMinor", Json::num(22500));
            data.push("input", input);
            data.push("receipt", receipt);
            data.push("actor_hash", Json::str("94bcaaa4"));
            std::process::exit(emit(&envelope("golden", data, None, true, vec![])));
        }
        _ => {
            eprintln!("pagamentos: unsupported command: {command}");
            std::process::exit(2);
        }
    }
}

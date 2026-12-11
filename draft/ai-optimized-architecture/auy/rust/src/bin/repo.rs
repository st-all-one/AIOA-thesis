//! One binary, one machine surface. All product code stays behind it; the
//! process boundary is the contract, so stdout is JSON and stderr is log.

#[path = "../cli/mod.rs"]
mod cli;
#[path = "../fnv.rs"]
mod fnv;
#[path = "../json.rs"]
mod json;
#[path = "../manifest.rs"]
mod manifest;
#[path = "../tooling/mod.rs"]
mod tooling;
#[path = "../../billing/mod.rs"]
mod billing;
#[path = "../../payments/mod.rs"]
mod payments;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(cli::run(&args));
}

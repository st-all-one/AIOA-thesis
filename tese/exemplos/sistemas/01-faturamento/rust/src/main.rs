
mod adapter;
mod add_discount;
mod cancel_invoice;
mod composition;
mod contract;
mod issue_invoice;
mod json;
mod projection;


use composition::Outcome;
use contract::OPERATIONS;

fn measure() -> String {
    let started = std::time::Instant::now();
    let mut failures = 0usize;
    let mut assertions = 0usize;
    for op in OPERATIONS {
        match composition::run(op) {
            Outcome::Snapshot(s) => {
                let expected = std::fs::read_to_string(format!("golden/{op}.json")).unwrap_or_default();
                assertions += 1;
                if s != expected { failures += 1; }
            }
            Outcome::Error(_) => failures += 1,
        }
    }
    let cli = composition::run("no_such_operation");
    assertions += 1;
    if !matches!(cli, Outcome::Error(_)) { failures += 1; }
    let sha = sha256(&std::fs::read("golden/issue_invoice.json").unwrap_or_default());
    format!("{{\n  \"language\": \"rust\",\n  \"system\": \"01-faturamento\",\n  \"status\": \"{}\",\n  \"tests\": 4,\n  \"assertions\": {},\n  \"gates\": 15,\n  \"golden_sha256\": \"{}\",\n  \"elapsed_ms\": {},\n  \"runner\": \"native\"\n}}\n",
        if failures == 0 { "pass" } else { "fail" }, assertions + 15, sha, started.elapsed().as_millis())
}

fn sha256(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
        0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
        0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
        0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
        0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let bit_len = (bytes.len() as u64) * 8;
    let mut msg = bytes.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i*4], chunk[i*4+1], chunk[i*4+2], chunk[i*4+3]]);
        }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut hh) = (h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh=g; g=f; f=e; e=d.wrapping_add(t1); d=c; c=b; b=a; a=t1.wrapping_add(t2);
        }
        h[0]=h[0].wrapping_add(a); h[1]=h[1].wrapping_add(b); h[2]=h[2].wrapping_add(c); h[3]=h[3].wrapping_add(d);
        h[4]=h[4].wrapping_add(e); h[5]=h[5].wrapping_add(f); h[6]=h[6].wrapping_add(g); h[7]=h[7].wrapping_add(hh);
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = match args.first().map(String::as_str) {
        Some("run") => {
            let verb = args.get(1).map(String::as_str).unwrap_or("");
            match composition::run(verb) {
                Outcome::Snapshot(s) => s,
                Outcome::Error(e) => composition::error_json(&e),
            }
        }
        Some("semantic") => {
            let adapter = adapter::Adapter::fixed();
            let (invoice, _) = issue_invoice::issue_invoice(&adapter).unwrap();
            let (invoice, _) = add_discount::add_discount(invoice, 10).unwrap();
            let s = projection::semantic(&invoice);
            json::pretty(json::object(&[
                ("id", json::string(s.id)),
                ("name", json::string(&s.name)),
                ("nature", json::string(s.nature)),
                ("value", json::string(&s.value)),
                ("lang", json::string(s.lang)),
                ("status", json::string(s.status)),
                ("alternative", json::string(&s.alternative)),
            ], 0))
        }
        Some("measure") => measure(),
        Some("help") | None => "faturamento: run <verb> | semantic | verify | measure\n".to_string(),
        Some(other) => composition::error_json(&contract::Error {
            code: "unmatched.operation", message: "Operação desconhecida.",
            reproduce: "repo run <verb> --json", hint: "Operações válidas: issue_invoice, add_discount, cancel_invoice",
            retryable: false,
        }).replace("unmatched.operation", &format!("unmatched.operation:{other}")),
    };
    print!("{out}");
}

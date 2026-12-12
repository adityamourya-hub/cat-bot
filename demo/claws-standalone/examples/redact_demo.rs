//! Feed a block of screen/clipboard-like text with planted secrets through the default Redactor.
//! Every value below is fake (test card number, documentation IPs, example.com, dummy keys).
use claws_standalone::claws::Redactor;

fn main() {
    let text = "\
From: priya.sharma@example.com  Tel: +1 (555) 013-2847
Card on file: 4111 1111 1111 1111   SSN 078-05-1120
export OPENAI_API_KEY=sk-test-4f9a2b7c1d8e6f0a3b5c7d9e1f2a4b6c
password: hunter2-correct-horse
curl -H 'Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJkZW1vIn0.c2lnbmF0dXJl' https://api.example.com
db: postgres://admin:s3cret@10.0.0.12:5432/prod   server 192.0.2.44
Meeting moved to Thursday 3pm, room 4B. Order #10234 shipped.";
    let r = Redactor::default_redactor().expect("redactor");
    let (out, spans) = r.redact(text);
    println!("--- input ({} chars)\n{text}\n", text.len());
    println!("--- after Privacy Claws ({} spans redacted)\n{}\n", spans.len(), out.as_str());
    let mut kinds: Vec<String> = spans.iter().map(|s| format!("{}", s.kind)).collect();
    kinds.sort();
    kinds.dedup();
    println!("--- kinds found: {}", kinds.join(", "));
}

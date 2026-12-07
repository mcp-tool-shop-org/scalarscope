//! Deterministic corpus & mutation fuzz tests covering the exact same
//! untrusted-input boundaries as `rust/fuzz/fuzz_targets/*.rs`.
//!
//! Runs in `cargo test` on every platform (including stable Windows CI) to
//! verify panic-freedom and bundle integrity invariants across malformed,
//! truncated, adversarial, and byte-mutated inputs.

use std::path::PathBuf;

use scalarscope::bundle;
use scalarscope::geometry;
use scalarscope::geometry_deltas::{Alignment, DeltaConfig};
use scalarscope::knobs;
use scalarscope::open;
use scalarscope::runtrace;

struct XorShift64(u64);

impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn mutate_bytes(&mut self, seed: &[u8]) -> Vec<u8> {
        let mut out = seed.to_vec();
        if out.is_empty() {
            let len = (self.next() as usize) % 64;
            out.resize(len, 0);
            for b in &mut out {
                *b = self.next() as u8;
            }
            return out;
        }
        let ops = 1 + (self.next() as usize % 6);
        for _ in 0..ops {
            match self.next() % 5 {
                0 if !out.is_empty() => {
                    let idx = self.next() as usize % out.len();
                    out[idx] ^= 1u8 << (self.next() % 8);
                }
                1 if !out.is_empty() => {
                    let idx = self.next() as usize % out.len();
                    out[idx] = self.next() as u8;
                }
                2 if out.len() > 1 => {
                    let cut = self.next() as usize % out.len();
                    out.truncate(cut);
                }
                3 if out.len() < 8192 => {
                    let idx = self.next() as usize % (out.len() + 1);
                    out.insert(idx, self.next() as u8);
                }
                _ if out.len() > 2 => {
                    let a = self.next() as usize % out.len();
                    let b = self.next() as usize % out.len();
                    out.swap(a, b);
                }
                _ => {}
            }
        }
        out
    }
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("rust/ lives under repo root")
        .to_path_buf()
}

#[test]
fn open_text_and_log_never_panic_on_adversarial_and_mutated_inputs() {
    let seeds: Vec<&str> = vec![
        "",
        "   \r\n\t  ",
        "step,latency_ms\n0,NaN\n1,inf\n2,-inf\n3,1e309\n",
        "step,latency_ms,throughput,memory_mb,elapsed_s,cpu_percent,gpu_percent\n1,12.5,80,100,0.1,50,60\n2,13.0,79,101,0.2,51,61\n",
        "step,latency_ms\n-9223372036854775808,0\n9223372036854775807,-0.0\n",
        "{}",
        "[]",
        "null",
        "\"just a string\"",
        "{\"traceEvents\":[{\"ph\":\"X\",\"name\":\"ProfilerStep#1\",\"ts\":0,\"dur\":-1}]}",
        "{\"loss_history\":[],\"final_loss\":0.5}",
        "{\"loss_history\":[1.2, 0.8, 0.4],\"final_loss\":0.4}",
        "{\"schemaVersion\":\"1.0\",\"scalars\":{\"series\":[{\"name\":\"latency_ms\",\"values\":[1.0,null,2.0]}]}}",
        "{\"trajectory\":{\"timesteps\":[]},\"run_metadata\":{\"run_id\":\"x\"}}",
        "TensorRT step 0 latency_ms: 12.5\nstep 1 latency_ms: abc\nstep 2 latency_ms: 999999999999999999999999999999\n",
        "batch_size=32_lr=1e-4_empty=_==_weird=🔥_num=NaN",
        "step,latency_ms\n\u{0000},\u{FEFF}1.0\n",
    ];

    let mut rng = XorShift64(0x5CA1_A25C_0BE0_0001);
    for seed in &seeds {
        let _ = open::is_runtime_log(seed);
        let _ = knobs::from_name(seed);
        if let Ok(side) = scalarscope::open_text(seed, "corpus") {
            let _ = scalarscope::pair(&side, &side);
        }
        if let Ok(side) = open::open_log(seed, "corpus") {
            let _ = scalarscope::pair(&side, &side);
        }

        for _ in 0..20 {
            let mutated = rng.mutate_bytes(seed.as_bytes());
            let lossy = String::from_utf8_lossy(&mutated);
            let _ = open::is_runtime_log(&lossy);
            let _ = knobs::from_name(&lossy);
            if let Ok(side) = scalarscope::open_text(&lossy, "mutated") {
                let _ = scalarscope::pair(&side, &side);
            }
            if let Ok(side) = open::open_log(&lossy, "mutated") {
                let _ = scalarscope::pair(&side, &side);
            }
        }
    }
}

#[test]
fn bundle_verify_and_open_reject_tampered_and_corrupted_archives() {
    // Exercise arbitrary non-ZIP and truncated bytes.
    let raw_seeds: &[&[u8]] = &[
        b"",
        b"not a zip",
        b"PK\x03\x04",
        b"PK\x05\x06\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00",
        b"{\"bundleHash\":\"abc\"}",
    ];
    let mut rng = XorShift64(0xB0AD_1E5E_A100_0002);
    for seed in raw_seeds {
        let _ = bundle::verify(seed);
        let _ = bundle::open_bytes(seed);
        for _ in 0..25 {
            let mutated = rng.mutate_bytes(seed);
            let verified = bundle::verify(&mutated);
            let opened = bundle::open_bytes(&mutated);
            if let Ok(check) = &verified {
                if !check.valid {
                    if let Ok(b) = &opened {
                        assert!(!b.verified, "tampered bytes must never open as verified");
                    }
                }
            }
        }
    }

    // Exercise mutations of a real sealed .scbundle fixture.
    let fixture_path = repo_root()
        .join("tests")
        .join("Fixtures")
        .join("Bundles")
        .join("rust-inference-review.scbundle");
    let valid_bytes = std::fs::read(&fixture_path).expect("bundle fixture exists");
    let baseline = bundle::verify(&valid_bytes).expect("baseline verify succeeds");
    assert!(baseline.valid, "baseline fixture must verify cleanly");

    // Single-byte tamper at 40 deterministic offsets must never open as verified.
    for step in 0..40 {
        let mut tampered = valid_bytes.clone();
        let idx = (step * 293 + 17) % tampered.len();
        tampered[idx] ^= 0x01;
        let verified = bundle::verify(&tampered);
        let opened = bundle::open_bytes(&tampered);
        if let Ok(check) = &verified {
            if !check.valid {
                if let Ok(b) = &opened {
                    assert!(
                        !b.verified,
                        "byte tamper at offset {idx} returned verified=true despite {:?}",
                        check.codes
                    );
                }
            }
        }
    }

    // Random multi-op mutations on the real bundle must never panic or violate verify/open agreement.
    for _ in 0..100 {
        let mutated = rng.mutate_bytes(&valid_bytes);
        let verified = bundle::verify(&mutated);
        let opened = bundle::open_bytes(&mutated);
        if let Ok(check) = &verified {
            if !check.valid {
                if let Ok(b) = &opened {
                    assert!(
                        !b.verified,
                        "mutated bundle returned verified=true despite {:?}",
                        check.codes
                    );
                }
            }
        }
    }
}

#[test]
fn geometry_and_runtrace_parsers_handle_malformed_json_without_panicking() {
    let json_seeds = [
        r#"{"trajectory":{"timesteps":[{"t":0,"state_2d":[0.0,1.0],"velocity":[1.0]}]},"run_metadata":{"run_id":"r1","step_axis":"checkpoint_by_item","checkpoints":0}}"#,
        r#"{"trajectory":{"timesteps":[{"t":0,"state_2d":[0.0,0.0],"curvature":0.0},{"t":1,"state_2d":[1.0,2.0],"curvature":0.5}]},"run_metadata":{"run_id":"r2","step_axis":"training_step","scalar_source":"fixed_per_item"},"geometry":{"eigenvalues":[{"t":0,"values":[0.0,0.0]},{"t":1,"values":[-1.0,0.0]}]}}"#,
        r#"{"schema_version":"2.0","trajectory":{"timesteps":[{"t":0,"state_2d":[1.0]}]},"run_metadata":{}}"#,
        r#"{"schemaVersion":"1.0","timeline":{"steps":[1,1,0]},"scalars":{"series":[{"name":"latency_ms","values":[1.0,null,null,null]}]}}"#,
        r#"{"schemaVersion":"1.0","timeline":{"steps":"bad"},"scalars":{"series":[]}}"#,
        r#"{"schemaVersion":"1.0","timeline":{"steps":[0,1,2]},"scalars":{"series":[{"name":"","values":[1.0]}]}}"#,
        r#"{"schemaVersion":"1.0","timeline":{"steps":[0,1,2]},"scalars":{"series":[{"name":"latency_ms","values":[1.0,2.0,3.0]}]},"milestones":{"list":[{"type":"warmup_end","step":99}]}}"#,
    ];

    let config = DeltaConfig::default();
    let mut rng = XorShift64(0x6E0E_72AC_E000_0003);

    for seed in &json_seeds {
        let value: serde_json::Value = serde_json::from_str(seed).expect("valid seed JSON");
        if geometry::looks_like_geometry(&value) {
            if let Ok(opened) = geometry::read(&value) {
                let _ = scalarscope::geometry_deltas::compute_with_summary(
                    &opened.run,
                    &opened.run,
                    Alignment::ByStep,
                    1.0,
                    &config,
                );
            }
        }
        if let Some(map) = value.as_object() {
            if runtrace::looks_like_runtrace(map) {
                if let Ok(trace) = runtrace::parse(map) {
                    let _ = runtrace::validate(&trace);
                    let _ = runtrace::guardrails(&trace);
                }
            }
        }

        for _ in 0..20 {
            let mutated = rng.mutate_bytes(seed.as_bytes());
            if let Ok(text) = std::str::from_utf8(&mutated) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(text) {
                    if geometry::looks_like_geometry(&val) {
                        if let Ok(opened) = geometry::read(&val) {
                            let _ = scalarscope::geometry_deltas::compute_with_summary(
                                &opened.run,
                                &opened.run,
                                Alignment::ByStep,
                                1.0,
                                &config,
                            );
                        }
                    }
                    if let Some(map) = val.as_object() {
                        if runtrace::looks_like_runtrace(map) {
                            if let Ok(trace) = runtrace::parse(map) {
                                let _ = runtrace::validate(&trace);
                                let _ = runtrace::guardrails(&trace);
                            }
                        }
                    }
                }
            }
        }
    }
}

#![no_main]

use libfuzzer_sys::fuzz_target;
use scalarscope::geometry_deltas::{Alignment, DeltaConfig};

fuzz_target!(|data: &[u8]| {
    if data.len() > 262_144 {
        return;
    }
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return;
    };

    if scalarscope::geometry::looks_like_geometry(&value) {
        if let Ok(opened) = scalarscope::geometry::read(&value) {
            let config = DeltaConfig::default();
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
        if scalarscope::runtrace::looks_like_runtrace(map) {
            if let Ok(trace) = scalarscope::runtrace::parse(map) {
                let _ = scalarscope::runtrace::validate(&trace);
                let _ = scalarscope::runtrace::guardrails(&trace);
            }
        }
    }
});

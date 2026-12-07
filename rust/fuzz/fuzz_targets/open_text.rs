#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 262_144 {
        return;
    }
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };

    let _ = scalarscope::open::is_runtime_log(text);
    let _ = scalarscope::knobs::from_name(text);

    if let Ok(side) = scalarscope::open_text(text, "fuzz") {
        let _ = scalarscope::pair(&side, &side);
    }

    if let Ok(side) = scalarscope::open::open_log(text, "fuzz") {
        let _ = scalarscope::pair(&side, &side);
    }
});

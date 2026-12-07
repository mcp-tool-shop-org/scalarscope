#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 262_144 {
        return;
    }

    let verified = scalarscope::bundle::verify(data);
    let opened = scalarscope::bundle::open_bytes(data);

    // Security invariant: if verification explicitly reports an invalid bundle,
    // open_bytes must never return a verified bundle.
    if let Ok(check) = &verified {
        if !check.valid {
            if let Ok(bundle) = &opened {
                assert!(
                    !bundle.verified,
                    "open_bytes returned verified=true despite verify() rejecting with {:?}",
                    check.codes
                );
            }
        }
    }
});

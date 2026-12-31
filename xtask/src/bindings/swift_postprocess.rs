use anyhow::{Result, bail};

pub(crate) fn postprocess_swift(source: &str) -> Result<String> {
    let mut output = String::with_capacity(source.len());
    let mut imports = 0;
    let mut calls = 0;
    let mut make_calls = 0;
    let mut successes = 0;
    let mut errors = 0;
    let mut helpers = 0;
    let mut error_helpers = 0;

    for line in source.lines() {
        let trimmed = line.trim_start();
        let rewritten = match line {
            "import wallet_engineFFI" => {
                imports += 1;
                "@preconcurrency import wallet_engineFFI"
            }
            "private func uniffiTraitInterfaceCallAsync<T>(" => {
                helpers += 1;
                "private func uniffiTraitInterfaceCallAsync<T: Sendable>("
            }
            "private func uniffiTraitInterfaceCallAsyncWithError<T, E>(" => {
                error_helpers += 1;
                "private func uniffiTraitInterfaceCallAsyncWithError<T: Sendable, E: Sendable>("
            }
            _ => line,
        };
        // UniFFI 0.33 emits Sendable async callbacks. Count those emitted by the
        // generator so a changed template still fails instead of silently slipping through.
        if trimmed == "uniffiTraitInterfaceCallAsync(" || trimmed == "uniffiTraitInterfaceCallAsyncWithError(" {
            calls += 1;
        } else if trimmed.starts_with("let makeCall: @Sendable () async throws -> ") {
            make_calls += 1;
        } else if trimmed.starts_with("let uniffiHandleSuccess: @Sendable (") {
            successes += 1;
        } else if trimmed.starts_with("let uniffiHandleError: @Sendable (Int8, RustBuffer) -> ") {
            errors += 1;
        }
        output.push_str(rewritten);
        output.push('\n');
    }

    if imports != 1 || helpers != 1 || error_helpers != 1 {
        bail!("expected one wallet_engineFFI import and one of each UniFFI async callback helper");
    }
    if calls == 0 || calls != make_calls || calls != successes || calls != errors {
        bail!("incomplete Sendable async callbacks: calls={calls}, makeCall={make_calls}, success={successes}, error={errors}");
    }
    Ok(output)
}

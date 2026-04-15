// Template: Error Handling Patterns
// Purpose: Demonstrates proper error handling for TPM operations
// Usage: Copy and customize for robust error handling
//
// Run: cargo run --example error_handling --features=abstraction

use tss_esapi::{
    Error, Result, WrapperErrorKind, ReturnCode,
    abstraction::transient::TransientKeyContext,
    TctiNameConf,
};

fn main() {
    let result = run_tpm_operations();
    match result {
        Ok(()) => println!("All operations succeeded"),
        Err(e) => handle_tpm_error(e),
    }
}

fn run_tpm_operations() -> Result<()> {
    let mut ctx = TransientKeyContext::builder()
        .with_tcti(TctiNameConf::Device(Default::default()))
        .with_root_key_auth_size(32)  // Max allowed auth size
        .build()?;

    // This will fail if auth_size > 32
    let _ = ctx.create_key(
        tss_esapi::abstraction::transient::KeyParams::Rsa {
            size: tss_esapi::interface_types::algorithm::RsaKeyBits::Rsa2048,
            scheme: tss_esapi::structures::RsaScheme::RsaEs,
            pub_exponent: tss_esapi::structures::RsaExponent::ZERO_EXPONENT,
        },
        64, // This will cause WrongParamSize error!
    );

    Ok(())
}

fn handle_tpm_error(error: Error) {
    match error {
        Error::WrapperError(kind) => match kind {
            WrapperErrorKind::WrongParamSize => {
                eprintln!("Error: Parameter size is invalid (e.g., auth_size > 32)");
            }
            WrapperErrorKind::ParamsMissing => {
                eprintln!("Error: Required parameter not provided");
            }
            WrapperErrorKind::InconsistentParams => {
                eprintln!("Error: Inconsistent parameters (e.g., RSA size/scheme mismatch)");
            }
            WrapperErrorKind::UnsupportedParam => {
                eprintln!("Error: Parameter value not yet supported");
            }
            WrapperErrorKind::InvalidParam => {
                eprintln!("Error: Invalid parameter value");
            }
            WrapperErrorKind::WrongValueFromTpm => {
                eprintln!("Error: TPM returned unexpected value");
            }
            WrapperErrorKind::MissingAuthSession => {
                eprintln!("Error: Authorization session not set - use set_sessions()");
            }
            WrapperErrorKind::InvalidHandleState => {
                eprintln!("Error: Handle in wrong state");
            }
            WrapperErrorKind::InternalError => {
                eprintln!("Error: Internal library error");
            }
        },
        Error::TssError(return_code) => {
            eprintln!("TPM Error: {:?}", return_code);
            // Parse TPM response codes
            if let ReturnCode::Tpm(tpm_rc) = return_code {
                eprintln!("TPM error code: {:?}", tpm_rc);
            }
        }
    }
}

// Pattern: Using ensure_success for FFI calls
fn direct_tss_call_example() -> Result<()> {
    // ReturnCode::ensure_success(unsafe { Esys_SomeCommand(...) }, |ret| {
    //     error!("TSS call failed: {:#010X}", ret);
    // })?;
    Ok(())
}

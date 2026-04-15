# Error Handling Reference

## Error Type

```rust
use tss_esapi::{Error, Result, WrapperErrorKind, ReturnCode};

pub enum Error {
    WrapperError(WrapperErrorKind),  // Internal wrapper errors
    TssError(ReturnCode),            // TPM response codes
}

pub type Result<T> = std::result::Result<T, Error>;
```

## WrapperErrorKind Variants (8 total, marked `#[non_exhaustive]`)

```rust
pub enum WrapperErrorKind {
    WrongParamSize,        // Size/length param violates restrictions
    ParamsMissing,         // Required param not passed to builder
    InconsistentParams,   // Parameter values/variants inconsistent
    UnsupportedParam,      // Parameter value not yet supported
    InvalidParam,         // Parameter invalid for this type
    WrongValueFromTpm,     // TPM returned invalid value
    MissingAuthSession,    // Auth session not set before call
    InvalidHandleState,   // Handle not in required state
    InternalError,        // Unexpected internal error
}
```

## TPM Return Code Structure

```rust
// ReturnCode::ensure_success pattern
ReturnCode::ensure_success(unsafe { Esys_SomeCommand(...) }, |ret| {
    error!("TPM call failed: {:#010X}", ret);
})?;

// Parse TPM RC
match return_code {
    ReturnCode::Tpm(TpmResponseCode::FormatZero(code)) => { ... }
    ReturnCode::Tpm(TpmResponseCode::FormatOne(code)) => { ... }
    ReturnCode::Sapi(code) => { ... }
    ReturnCode::Esapi(code) => { ... }
    ReturnCode::Base(base_code) => { ... }
    _ => { ... }
}
```

## Pattern Matching

```rust
match result {
    Ok(value) => use(value),
    Err(Error::WrapperError(kind)) => match kind {
        WrapperErrorKind::WrongParamSize => {
            // Auth value > 32 bytes, RSA key size invalid, etc.
        }
        WrapperErrorKind::MissingAuthSession => {
            // Need to set session: context.set_sessions(...)
        }
        WrapperErrorKind::InconsistentParams => {
            // RSA scheme/size mismatch, ECC curve/scheme mismatch
        }
        WrapperErrorKind::UnsupportedParam => {
            // Algorithm/param not supported by library
        }
        _ => { /* handle other wrapper errors */ }
    },
    Err(Error::TssError(rc)) => {
        // TPM-level error, check specification
    }
}
```

---
name: rust-tss-esapi
description: Use when working with rust-tss-esapi crate (TPM 2.0 TSS ESAPI bindings), or when encountering WrapperErrorKind variants (WrongParamSize, ParamsMissing, InconsistentParams, UnsupportedParam, InvalidParam, WrongValueFromTpm, MissingAuthSession, InvalidHandleState, InternalError), ReturnCode/TssError, TctiNameConf (Device/Tabrmd/Mssim/Swtpm/LibTpms/Tbs), Context/TransientKeyContext, KeyParams/KeyMaterial, or TPM-related FFI bindings.
---

# rust-tss-esapi

Rust bindings to [TCG TSS 2.0 Enhanced System API](https://trustedcomputinggroup.org/resource/tcg-tss-2-0-enhanced-system-api-esapi-specification/) (ESAPI). Interfaces TPM 2.0 via FFI (`tss-esapi-sys`) with optional Rust abstractions.

## When to Use

**Load this skill when working with:**
- TPM 2.0 key creation, signing, encryption (RSA/ECC)
- Signature attestation, verification, or key attestation
- PCR operations, NV storage, hierarchy management
- `WrapperErrorKind` errors (WrongParamSize, ParamsMissing, InconsistentParams, MissingAuthSession, InvalidHandleState)
- `TssError` / `ReturnCode` from TPM commands
- `Context` or `TransientKeyContext` initialization/configuration

## Core Model

```
Application
    └─ TransientKeyContext (high-level: auto session/handle lifecycle)
        └─ Context (low-level: direct TPM command dispatch)
            └─ tss-esapi-sys (FFI → TSS2 stack → TPM hardware)
```

| Layer | Use When |
|-------|----------|
| `TransientKeyContext` | Keys, signing, encryption — prefer this |
| `Context` | PCR, NV, hierarchies, fine-grained control |

## Quick Reference Table

| Module/Type | Purpose |
|------------|---------|
| `Context` | Low-level TPM command dispatch |
| `TransientKeyContext` | High-level key operations (auto cleanup) |
| `TctiNameConf` | TCTI configuration (Device/Tabrmd/Simulator) |
| `TabrmdConfig` | TABRMD resource manager configuration |
| `KeyParams` | RSA/ECC key algorithm parameters |
| `KeyMaterial` | Created key (public + encrypted private) |
| `ObjectWrapper` | Key with material, params, and auth |
| `Auth` | Authentication value wrapper |
| `Digest` | TPM digest type |
| `Signature` | TPM signature type |
| `PublicKey` | RSA or ECC public key |
| `Error` / `WrapperErrorKind` | Wrapper and TPM error types |
| `ReturnCode` | TPM response codes |
| `ObjectAttributesBuilder` | Build key attribute flags |
| `SessionAttributesBuilder` | Build session attribute flags |

## Key Patterns

- **`Result<T>`** = `std::result::Result<T, Error>`
- **Builders**: `PublicBuilder`, `ObjectAttributesBuilder`, `TransientKeyContextBuilder`
- **Handle cleanup**: `context.flush_context(handle)` after temporary key load
- **Sessions**: `context.set_sessions((Some(session), None, None))` before auth operations
- **Auth size**: Must be ≤ 32 bytes
- **Enum variants**: `WrapperErrorKind` is `#[non_exhaustive]`

## Feature Flags

| Feature | Enables |
|---------|---------|
| `abstraction` (default) | TransientKeyContext, abstractions |
| `rustcrypto` | RSA, ECC, SHA via rust-crypto |
| `rustcrypto-full` | All crypto (RSA 4096, all ECC curves) |
| `serde` | Serialization for Public, KeyMaterial, etc. |
| `integration-tests` | Internal test utilities |

## Templates

Ready-to-use code templates for common patterns:

| Template | Purpose |
|---------|---------|
| [templates/rsa_key_sign.rs](templates/rsa_key_sign.rs) | RSA key creation and signing |
| [templates/ecc_key_sign.rs](templates/ecc_key_sign.rs) | ECC key creation and ECDSA signing |
| [templates/rsa_encrypt_decrypt.rs](templates/rsa_encrypt_decrypt.rs) | RSA-OAEP encryption/decryption |
| [templates/context_setup.rs](templates/context_setup.rs) | TCTI configuration options |
| [templates/handle_session_mgmt.rs](templates/handle_session_mgmt.rs) | Manual handle/session lifecycle |
| [templates/error_handling.rs](templates/error_handling.rs) | Error handling patterns |

## Detailed References

- [Key Operations](references/key_operations.md) — KeyParams, KeyMaterial, KeyAttributes, load_external_public_key
- [Context & Sessions](references/context_sessions.md) — TCTI, session management, TransientKeyContextBuilder
- [Error Handling](references/error_handling.md) — WrapperErrorKind (all 8 variants), ReturnCode patterns
- [TPM Operations](references/tpm_operations.md) — PCR, NV, Hierarchy, Attestation
- [Common Mistakes](references/common_mistakes.md) — auth sessions, handle leaks, TCTI threading

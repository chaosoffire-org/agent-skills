# Common Mistakes

## Missing Authorization Session

**Error:** `WrapperErrorKind::MissingAuthSession`

**Cause:** Operation requiring authorization called without active session.

**Fix:**
```rust
// Before auth-required operations
context.set_sessions((Some(session), None, None));
```

## Handle Leaks

**Error:** "maximum number of slots exceeded" or handle-related failures

**Cause:** Temporary keys loaded but not flushed.

**Fix:**
```rust
// After loading temporary key for operations
let key_handle = context.load(...)?;
let result = context.sign(key_handle, ...)?;
// Immediately flush
context.flush_context(key_handle.into())?;
```

**With TransientKeyContext:** Handles are automatically cleaned up.

## Wrong Auth Size

**Error:** `WrapperErrorKind::WrongParamSize`

**Cause:** Auth value size exceeds 32 bytes.

**Fix:** Ensure auth_size ≤ 32 when calling `create_key` or builder methods.

## Inconsistent RSA Parameters

**Error:** `WrapperErrorKind::InconsistentParams`

**Cause:** Mismatch between RSA key size and scheme compatibility.

**Valid RSA key sizes:** 1024, 2048, 3072, 4096

**Common issue:** RSA-ES/OAEP schemes require decryption key attribute set.

## TCTI Threading Issues

**Symptom:** Unexpected failures with multi-threaded access

**Cause:** Device TCTI not thread-safe.

**Fix:** Use TABRMD TCTI for multi-user/multi-thread access:
```rust
Context::new_with_tabrmd(TabrmdConfig::default())?
```

## Context Drop Without Cleanup

**Cause:** `Context` dropped while handles/sessions still outstanding.

**Fix:** `Context` automatically flushes handles on drop, but clean up explicitly when practical:
```rust
context.flush_context(handle)?;
context.flush_context(session_handle.into())?;
```

## Ignoring unwrap/expect in Normal Operation

**Problem:** Library policy forbids `unwrap`/`expect` that can fail during normal operation.

**Fix:** Return proper errors instead of panicking.

# TPM Operations Reference

Operations requiring direct Context access (not TransientKeyContext).

## PCR Operations

```rust
use tss_esapi::constants::pcr::{PcrSelectSize, PcrEventType};

// Read PCR
let digest = context.pcr_read(pcr_bank, pcr_index)?;

// Read PCR with allocation
let (read_result, _update_counter) = context.pcr_read_extend(pcr_bank, pcr_index, &digest)?;

// Extend PCR
context.pcr_extend(pcr_handle, pcr_index, &digest)?;

// Allocate PCR banks
context.pcr_allocate(auth_handle, pcr_select, allocation_size)?;

// Reset PCR
context.pcr_reset(pcr_handle)?;
```

## NV Operations

```rust
use tss_esapi::constants::nv_index_type::NvIndexType;
use tss_esapi::structures::NvPublic;

// Define NV index
let nv_public = NvPublic::new(
    nv_index,
    NvIndexType::NVDATA,
    attributes,
    auth_policy,
    data_size,
)?;
let nv_handle = context.nv_define_space(owner_handle, auth, nv_public)?;

// Write NV
context.nv_write(nv_handle, data, offset)?;

// Read NV
let data = context.nv_read(nv_handle, size, offset)?;

// Read public
let (nv_public, _) = context.nv_read_public(nv_handle)?;

// Undefine space
context.nv_undefine_space(owner_handle, nv_handle)?;
```

## Hierarchy Operations

```rust
use tss_esapi::interface_types::reserved_handles::Hierarchy;

// Clear hierarchy auth and reset TPM
context.hierarchy_changeauth(Hierarchy::Owner, new_auth)?;

// Control hierarchy
context.hierarchy_control(auth_handle, hierarchy, enable)?;

// Get hierarchy info
let name = context.read_public(primary_handle)?;

// Create primary key in hierarchy
let create_result = context.create_primary(
    hierarchy,
    in_public,
    auth_value,
    outside_info,
    creation_pcr,
)?;
```

## Key Attestation

```rust
use tss_esapi::structures::{Attest, CertifyInfo};

// MakeCredential (store secret in TPM)
let (credential_blob, secret_encrypted) = context.make_credential(
    handle,           // key handle
    credential,       // secret to store
    name,            // name of the object
)?;

// ActivateCredential (retrieve secret from TPM)
let secret = context.activate_credential(
    activate_handle,  // key to decrypt
    cred_handle,      // credential blob handle
    credential_blob,
    secret_encrypted,
)?;

// Certify (prove key is in TPM)
let certify_info = context.certify(
    sign_handle,      // signing key
    certify_handle,   // key to certify
    qualifying_data,  // external data
)?;

// Quote (PCR quote)
let quote = context.quote(
    sign_handle,
    qualifying_data,
    pcr_select,
)?;
```

## Context Save/Load

```rust
// Save context (persist across app restarts)
let tpm_context = context.context_save(handle)?;
let session_context = context.context_save(session_handle)?;

// Load context
let loaded_handle = context.context_load(tpm_context)?;

// Flush context (cleanup)
context.flush_context(handle)?;
```

## TPM Properties

```rust
// Get TPM capability/property
let property = context.get_tpm_property(PropertyTag::Manufacturer)?;

// Read capability
let (capability_data, _) = context.read_capability(
    CapabilityType::TPMProperties,
    property_count,
)?;
```

## Session Execution Helpers

```rust
// Execute with automatic session cleanup
let result = context.execute_with_session(session, |ctx| {
    ctx.some_command(...)
})?;

// Execute with null auth session (auto-creates/cleans up)
let result = context.execute_with_nullauth_session(|ctx| {
    ctx.some_command(...)
})?;

// Execute with temporary object (auto-flushes on drop)
let result = context.execute_with_temporary_object(public, |ctx, handle| {
    ctx.use_object(handle)
})?;
```

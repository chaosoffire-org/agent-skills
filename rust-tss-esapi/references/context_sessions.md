# Context & Sessions Reference

## TCTI Configuration

TCTI (TPM Command Transmission Interface) determines how commands reach the TPM.

```rust
use tss_esapi::TctiNameConf;
use tss_esapi::tcti_ldr::{TabrmdConfig, DeviceConfig, TpmSimulatorConfig};
use std::path::PathBuf;

// TCTI variants
TctiNameConf::Device(DeviceConfig)           // Device TCTI - direct TPM access (Linux: /dev/tpm0)
TctiNameConf::Tabrmd(TabrmdConfig)           // TABRMD - resource manager daemon (multi-user)
TctiNameConf::Mssim(TpmSimulatorConfig)      // Microsoft TPM simulator
TctiNameConf::Swtpm(TpmSimulatorConfig)      // SWTPM simulator
TctiNameConf::LibTpms { state: Option<PathBuf> }  // Libtpms library
TctiNameConf::Tbs                            // Windows TPM Base Services
```

### DeviceConfig Options

```rust
use tss_esapi::tcti_ldr::DeviceConfig;

// Default device path (/dev/tpm0 or /dev/tpmrm0)
DeviceConfig::default()

// Custom device path
DeviceConfig::new("/dev/tpm0")
```

### TabrmdConfig Options

```rust
use tss_esapi::tcti_ldr::{TabrmdConfig, BusType};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

// Default TABRMD (uses environment or system bus)
TabrmdConfig::default()

// Custom socket address
TabrmdConfig::Socket {
    address: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 2321),
}

// Custom bus name
TabrmdConfig::new("com.intel.tss2.tabrmd".to_string())

// Bus types
BusType::System  // System bus (default)
BusType::Session // Session bus
```

### TpmSimulatorConfig Options

```rust
use tss_esapi::tcti_ldr::TpmSimulatorConfig;
use std::net::SocketAddr;

// TCP connection
TpmSimulatorConfig::Tcp {
    address: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 2321),
}

// Unix socket
TpmSimulatorConfig::Unix {
    path: PathBuf::from("/tmp/swtpm"),
}
```

## Context Creation

```rust
use tss_esapi::{Context, TctiNameConf};

// Device TCTI — direct TPM access (single-user, not thread-safe)
let context = Context::new(TctiNameConf::Device(Default::default()))?;

// TABRMD TCTI — via resource manager daemon (multi-user, thread-safe)
let context = Context::new_with_tabrmd(TabrmdConfig::default())?;

// Custom TABRMD socket address
let context = Context::new(TctiNameConf::Tabrmd(TabrmdConfig::Socket {
    address: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 2321),
}))?;
```

## Session Management (Context-level)

```rust
use tss_esapi::interface_types::session_handles::AuthSession;

// Start HMAC session
let session: AuthSession = context.start_auth_session(
    None,                      // tpm_key (entity to bind)
    None,                      // encrypted_sal<PASSWORD>
    None,                      // nonce_caller
    SessionType::Hmac,
    SymmetricDefinitionObject::AES_256_CFB,  // or custom
    HashingAlgorithm::Sha256,
)?;

// Set session attributes for encryption/decryption
let (attrs, mask) = SessionAttributesBuilder::new()
    .with_decrypt(true)
    .with_encrypt(true)
    .build();
context.tr_sess_set_attributes(session, attrs, mask)?;

// Activate session
context.set_sessions((Some(session), None, None));

// Check current sessions
let (session, _, _) = context.sessions();
```

## Session Execution Helpers

```rust
// Execute with specific session
let result = context.execute_with_session(session, |ctx| {
    ctx.some_command(...)
})?;

// Execute with auto-created null auth session
let result = context.execute_with_nullauth_session(|ctx| {
    ctx.some_command(...)
})?;

// Execute without any active session
let result = context.execute_without_session(|ctx| {
    ctx.some_command(...)
})?;

// Execute with temporary object (auto-flushes)
let result = context.execute_with_temporary_object(public, |ctx, handle| {
    ctx.use_object(handle)
})?;
```

## Handle Types

```rust
use tss_esapi::handles::{ObjectHandle, KeyHandle, SessionHandle};
use tss_esapi::interface_types::session_handles::AuthSession;

// Flush handle when done
context.flush_context(key_handle.into())?;

// Convert between handle types
let obj_handle: ObjectHandle = key_handle.into();

// Auth sessions vs policy sessions
let auth_session: AuthSession = session.into();
```

## TransientKeyContextBuilder

```rust
use tss_esapi::abstraction::transient::TransientKeyContextBuilder;
use tss_esapi::structures::SymmetricDefinitionObject;
use tss_esapi::interface_types::algorithm::HashingAlgorithm;
use tss_esapi::interface_types::reserved_handles::Hierarchy;

TransientKeyContextBuilder::new()
    .with_tcti(TctiNameConf::Device(Default::default()))
    .with_root_hierarchy(Hierarchy::Owner)  // Owner, Platform, Endorsement
    .with_root_key_size(2048)               // 1024, 2048, 3072, 4096
    .with_root_key_auth_size(32)            // max 32 bytes
    .with_default_context_cipher(SymmetricDefinitionObject::AES_256_CFB)
    .with_session_hash_alg(HashingAlgorithm::Sha256)
    .build()?;

// Error conditions:
// - WrongParamSize if root_key_auth_size > 32
// - InvalidParam if root_key_size not in {1024, 2048, 3072, 4096}
```

## Hierarchy Auth

```rust
use tss_esapi::interface_types::reserved_handles::Hierarchy;

let ctx = TransientKeyContextBuilder::new()
    .with_hierarchy_auth(Hierarchy::Owner, vec![0u8; 32])
    .with_hierarchy_auth(Hierarchy::Platform, vec![0u8; 32])
    .build()?;
```

## Hierarchy Types

```rust
use tss_esapi::interface_types::reserved_handles::Hierarchy;

Hierarchy::Owner        // Owner hierarchy (most common)
Hierarchy::Platform     // Platform hierarchy
Hierarchy::Endorsement // Endorsement hierarchy
Hierarchy::Null        // No hierarchy
```

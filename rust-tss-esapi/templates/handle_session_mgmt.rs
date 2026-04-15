// Template: Handle and Session Management
// Purpose: Demonstrates proper handle/session lifecycle management
// Usage: Copy and customize for manual Context operations
//
// Run: cargo run --example handle_session_mgmt
//
// WARNING: Prefer TransientKeyContext for automatic cleanup

use tss_esapi::{
    Context, TctiNameConf, Result,
    handles::KeyHandle,
    interface_types::{
        algorithm::{HashingAlgorithm, SessionType},
        reserved_handles::Hierarchy,
    },
    structures::{SymmetricDefinition, Auth, Public},
    attributes::SessionAttributesBuilder,
};
use std::convert::TryFrom;

fn main() -> Result<()> {
    let mut context = Context::new(TctiNameConf::Device(Default::default()))?;

    // Start HMAC session with encryption/decryption attributes
    let session = context.start_auth_session(
        None,                      // tpm_key
        None,                      // encrypted_sal<PASSWORD>
        None,                      // nonce_caller
        SessionType::Hmac,
        SymmetricDefinition::AES_256_CFB,
        HashingAlgorithm::Sha256,
    )?;

    // Configure session attributes
    let (attrs, mask) = SessionAttributesBuilder::new()
        .with_decrypt(true)
        .with_encrypt(true)
        .build();
    context.tr_sess_set_attributes(session, attrs, mask)?;

    // Activate session
    context.set_sessions((Some(session), None, None));

    // Now execute operations requiring authorization
    let result = context.execute_with_session(session, |ctx| {
        // Your authenticated operations here
        ctx.get_tpm_property(tss_esapi::constants::PropertyTag::Manufacturer)
    })?;

    // Alternative: execute_with_nullauth_session for operations
    // that need an auth session but use empty auth
    let _ = context.execute_with_nullauth_session(|ctx| {
        ctx.get_tpm_property(tss_esapi::constants::PropertyTag::VendorString)
    });

    // Manual handle operations (TransientKeyContext handles this automatically)
    // Create primary key
    let primary = context.create_primary(
        Hierarchy::Owner,
        Public::default(),
        None,
        None,
        None,
        None,
    )?;

    // Load temporary key
    let temp_key = context.load(
        primary.key_handle,
        Vec::new().try_into()?,  // private blob
        Public::default(),
    )?;

    // IMPORTANT: Flush handles when done to prevent leaks
    context.flush_context(temp_key.into())?;
    context.flush_context(primary.key_handle.into())?;

    // Sessions are automatically cleaned up when Context is dropped
    // But you can clear them explicitly
    context.clear_sessions();

    Ok(())
}

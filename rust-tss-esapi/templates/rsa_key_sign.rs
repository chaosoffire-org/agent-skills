// Template: RSA Key Creation and Signing
// Purpose: Create RSA key in TPM and perform signing operations
// Usage: Copy and customize for RSA signing with TPM-backed keys
//
// Run: cargo run --example rsa_key_sign --features=abstraction
//
// Requires: TPM 2.0 device or simulator

use tss_esapi::abstraction::transient::{TransientKeyContext, KeyParams};
use tss_esapi::structures::{HashScheme, Digest};
use tss_esapi::interface_types::algorithm::{HashingAlgorithm, PublicAlgorithm, RsaKeyBits, RsaScheme};
use tss_esapi::TctiNameConf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create TransientKeyContext with Device TCTI
    // Use TABRMD TCTI for multi-user/multi-thread access:
    // TransientKeyContextBuilder::new()
    //     .with_tcti(TctiNameConf::Tabrmd(Default::default()))
    let mut ctx = TransientKeyContext::builder()
        .with_tcti(TctiNameConf::Device(Default::default()))
        .with_root_key_size(2048)
        .build()?;

    // Define RSA key parameters
    let key_params = KeyParams::Rsa {
        size: RsaKeyBits::Rsa2048,
        scheme: RsaScheme::RsaSsa(HashScheme::new(HashingAlgorithm::Sha256)),
        pub_exponent: tss_esapi::structures::RsaExponent::ZERO_EXPONENT,
    };

    // Create RSA key with 32-byte auth value
    let (key_material, key_auth) = ctx.create_key(key_params, 32)?;
    println!("RSA key created successfully");
    println!("Public key: {:?}", key_material.public());

    // Prepare digest (pre-hash the data)
    let data = b"Message to sign";
    let mut hash = [0u8; 32];
    sha2::Sha256::digest_to_slice(data, &mut hash)?;
    let digest = Digest::try_from(hash.to_vec())?;

    // Sign the digest
    let signature = ctx.sign(key_material, key_params, key_auth, digest.clone())?;
    println!("Signature created: {:?}", signature);

    // Verify signature
    let verified = ctx.verify_signature(key_material, key_params, digest, signature)?;
    println!("Signature verified: {:?}", verified);

    Ok(())
}

// Template: ECC Key Creation and Signing
// Purpose: Create ECC key in TPM and perform ECDSA signing
// Usage: Copy and customize for ECC signing with TPM-backed keys
//
// Run: cargo run --example ecc_key_sign --features=abstraction,rustcrypto
//
// Requires: TPM 2.0 device or simulator, rustcrypto feature

use tss_esapi::abstraction::transient::{TransientKeyContext, KeyParams};
use tss_esapi::structures::{HashScheme, Digest, EccScheme};
use tss_esapi::interface_types::algorithm::{HashingAlgorithm, EccCurve};
use tss_esapi::TctiNameConf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = TransientKeyContext::builder()
        .with_tcti(TctiNameConf::Device(Default::default()))
        .build()?;

    // Define ECC key parameters (NIST P-256 curve with ECDSA)
    let key_params = KeyParams::Ecc {
        curve: EccCurve::NistP256,
        scheme: EccScheme::EcDsa(HashScheme::new(HashingAlgorithm::Sha256)),
    };

    // Create ECC key
    let (key_material, key_auth) = ctx.create_key(key_params, 32)?;
    println!("ECC key created successfully");
    println!("Public key: {:?}", key_material.public());

    // Prepare digest (pre-hash the data)
    let data = b"Message to sign with ECC";
    let mut hash = [0u8; 32];
    sha2::Sha256::digest_to_slice(data, &mut hash)?;
    let digest = Digest::try_from(hash.to_vec())?;

    // Sign the digest
    let signature = ctx.sign(key_material, key_params, key_auth, digest.clone())?;
    println!("ECDSA Signature created: {:?}", signature);

    // Verify signature
    let verified = ctx.verify_signature(key_material, key_params, digest, signature)?;
    println!("Signature verified: {:?}", verified);

    Ok(())
}

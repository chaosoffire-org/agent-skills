// Template: RSA Encryption and Decryption
// Purpose: Encrypt data with RSA public key, decrypt with private key
// Usage: Copy and customize for RSA-OAEP encryption/decryption
//
// Run: cargo run --example rsa_encrypt_decrypt --features=abstraction
//
// Requires: TPM 2.0 device or simulator

use tss_esapi::abstraction::transient::{TransientKeyContext, KeyParams};
use tss_esapi::interface_types::algorithm::{HashingAlgorithm, RsaKeyBits, RsaScheme};
use tss_esapi::structures::{HashScheme, PublicKeyRsa, Data};
use tss_esapi::TctiNameConf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = TransientKeyContext::builder()
        .with_tcti(TctiNameConf::Device(Default::default()))
        .with_root_key_size(2048)
        .build()?;

    // Define RSA key for encryption/decryption (RSA-ES scheme)
    let key_params = KeyParams::Rsa {
        size: RsaKeyBits::Rsa2048,
        scheme: RsaScheme::RsaEs,
        pub_exponent: tss_esapi::structures::RsaExponent::ZERO_EXPONENT,
    };

    // Create RSA key
    let (key_material, key_auth) = ctx.create_key(key_params, 32)?;
    println!("RSA key created for encryption");

    // Message to encrypt (must fit within RSA key size - 11 bytes for PKCS1 padding)
    let message = b"Secret message";
    let public_key_rsa = PublicKeyRsa::try_from(message.to_vec())?;

    // Optional label (must end with 0x00 byte)
    let label = Data::try_from(vec![0u8])?;

    // Encrypt with public key
    let ciphertext = ctx.rsa_encrypt(
        key_material,
        key_params,
        key_auth.clone(),
        public_key_rsa,
        Some(label),
    )?;
    println!("Encrypted: {:?} bytes", ciphertext.len());

    // Decrypt with private key
    let decrypted = ctx.rsa_decrypt(
        key_material,
        key_params,
        key_auth,
        ciphertext,
        Some(label),
    )?;
    println!("Decrypted message: {:?}", decrypted.as_bytes());

    Ok(())
}

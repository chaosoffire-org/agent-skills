# Key Operations Reference

## Key Types

```rust
use tss_esapi::{RsaKeyBits, RsaScheme, EccCurve, EccScheme, HashingAlgorithm};
use tss_esapi::structures::HashScheme;

// RSA key parameters
KeyParams::Rsa {
    size: RsaKeyBits::Rsa2048,  // Rsa1024, Rsa2048, Rsa3072, Rsa4096
    scheme: RsaScheme::RsaEs,    // RsaSsa(HashScheme), RsaEs, RsaPss(HashScheme), Oaep(HashScheme), Null
    pub_exponent: RsaExponent,   // Default: RsaExponent::ZERO_EXPONENT
}

// ECC key parameters
KeyParams::Ecc {
    curve: EccCurve::NistP256,  // NistP192, NistP224, NistP256, NistP384, NistP521, BnP256, BnP638, Sm2P256
    scheme: EccScheme::EcDsa(HashScheme::new(HashingAlgorithm::Sha256)),  // EcDsa, EcDh, Sm2, Null
}

// ECC schemes require a HashScheme
EccScheme::EcDsa(HashScheme::new(HashingAlgorithm::Sha256))
EccScheme::EcDh(HashScheme::new(HashingAlgorithm::Sha256))
```

## KeyMaterial

```rust
pub struct KeyMaterial {
    public: PublicKey,   // Plaintext public key
    private: Vec<u8>,    // Encrypted private key blob (empty for public-only keys)
}

// Get parts
key_material.public();   // &PublicKey
key_material.private();  // &[u8]

// PublicKey variants
PublicKey::Rsa(Vec<u8>)
PublicKey::Ecc { x: Vec<u8>, y: Vec<u8> }
```

## ObjectWrapper

Full key with material, parameters, and optional auth:

```rust
pub struct ObjectWrapper {
    pub material: KeyMaterial,
    pub params: KeyParams,
    pub auth: Option<Auth>,
}
```

## Key Attributes

Always set for TransientKeyContext keys:
- `fixed_tpm` — key cannot be duplicated
- `fixed_parent` — key cannot change parent
- `sensitive_data_origin` — key material generated on TPM
- `user_with_auth` — requires auth for use

```rust
let attrs = ObjectAttributesBuilder::new()
    .with_fixed_tpm(true)
    .with_fixed_parent(true)
    .with_sensitive_data_origin(true)
    .with_user_with_auth(true)
    .with_decrypt(true)   // for RSA-ES/OAEP schemes
    .with_sign_encrypt(true)
    .with_restricted(false)
    .build()?;
```

## Key Operations (TransientKeyContext)

```rust
// Create key
let (material, auth) = ctx.create_key(key_params, auth_size)?;

// Sign (digests must be pre-hashed)
let signature = ctx.sign(material, key_params, auth, digest)?;

// Verify
let verified = ctx.verify_signature(material, key_params, digest, signature)?;

// RSA Encrypt
let ciphertext = ctx.rsa_encrypt(material, key_params, auth, message, label)?;

// RSA Decrypt
let plaintext = ctx.rsa_decrypt(material, key_params, auth, ciphertext, label)?;

// Load external public key (no private part)
let material = ctx.load_external_public_key(public_key, key_params)?;

// Get root key name
let name = ctx.get_root_key_name()?;

// Migrate from old context format
let material = ctx.migrate_key_from_ctx(saved_context, auth)?;
```

## Auth Value

```rust
// Auth is a wrapper around authentication values
let auth = Auth::from_bytes(&[0u8; 32])?;

// Empty auth
let empty_auth = Auth::default();
```

## Digest and Signature Types

```rust
// Digest - typically created from HashingAlgorithm
let digest = Digest::try_from(vec![0u8; 32])?;

// Signature - TPM signature structure
// Contains algorithm and cryptographic value based on key type
```

## HashingAlgorithm Values

```rust
HashingAlgorithm::Sha1
HashingAlgorithm::Sha256
HashingAlgorithm::Sha384
HashingAlgorithm::Sha512
HashingAlgorithm::Sm3_256    // Requires sm3 feature
HashingAlgorithm::Sha3_256   // Requires sha3 feature
```

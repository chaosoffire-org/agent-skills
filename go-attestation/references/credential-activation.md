# Credential Activation

Two-party protocol proving AK is on same TPM as EK.

## Protocol

```
Client → EK + AK params → Server
Client ← encrypted challenge ← Server
Client → decrypted secret → Server
```

## Client

```go
ak, _ := tpm.NewAK(nil)
params := ak.AttestationParameters()
blob, _ := ak.Marshal()

// send params.Public + blob to server, receive encCred back

secret, _ := ak.ActivateCredential(tpm, encCred)
// send secret back to server
```

## Server

```go
params := ActivationParameters{TPMVersion: v2, EK: ekPub, AK: akParams}
secret, encCred, _ := params.Generate()

// send encCred to client, verify returned secret matches
if subtle.ConstantTimeCompare(secret, returnedSecret) != 1 {
    return ErrAuthFailed
}
```

## Types

```go
ActivationParameters{EK, AK, Rand}
EncryptedCredential{Credential, Secret}
```

## Validation

`Generate()` calls `CheckAKParameters()` automatically. Validates:
- Signature valid
- RSA ≥2048-bit, ECC ≥256-bit
- Key is TPM-backed (FlagFixedTPM)
- Key is restricted (FlagRestricted)
- Creation attestation magic = TPM-generated

## EK Certificates

```go
cert, _ := ParseEKCertificate(ekCertDER)  // parse raw DER
```

---
name: go-attestation
description: Use when working with TPM attestation, credential activation, event log verification, Quote/PCR operations, AK/EK handling, or platform state attestation using go-attestation. Triggers on TPM errors, ReplayError, AK.Marshal/LoadAK, ActivateCredential, ParseEventLog.
---

# go-attestation

TPM 2.0/1.2 remote attestation library. Main package: `attest`.

## Quick Reference

| Task | Function |
|------|----------|
| Open TPM | `OpenTPM(config)` → `*TPM` |
| Create AK | `tpm.NewAK(cfg)` → `*AK`, `ak.AttestationParameters()` |
| Quote PCRs | `ak.Quote(tpm, nonce, alg)`, `ak.QuotePCRs(tpm, nonce, alg, pcrs)` |
| Verify | `AKPublic.Verify(q, pcrs, nonce)`, `VerifyAll()` |
| Platform Attest | `tpm.AttestPlatform(ak, nonce, nil)` → `PlatformParameters` |
| Credential Activation | `ActivationParameters{}.Generate()` → secret+encCred; `ak.ActivateCredential(tpm, encCred)` |
| Event Log | `ParseEventLog(bytes)` → `*EventLog`; `el.Verify(pcrs)` |
| Parse EK Cert | `ParseEKCertificate(der)` |

**Key types:** `TPM`, `AK`, `EK`, `Quote`, `PCR`, `EventLog`, `ActivationParameters`, `EncryptedCredential`, `ReplayError`

## Core Concepts

**AK (Attestation Key):** TPM-backed key for quoting PCRs and certifying keys.
- Create: `tpm.NewAK()`
- Persist: `ak.Marshal()` → `tpm.LoadAK(blob)`
- Close: `ak.Close(tpm)`

**Quote:** Signed digest of PCR values. Verify with `AKPublic.Verify()`.

**Event Log:** Boot measurements. **Untrusted until verified** against TPM quotes via `EventLog.Verify()`.

**Credential Activation:** Two-party protocol proving AK/EK are on same TPM.
1. Server: `params.Generate()` → encrypted challenge
2. Client: `ak.ActivateCredential(tpm, encCred)` → secret
3. Server: verify with `subtle.ConstantTimeCompare`

## Error Types

| Error | Meaning |
|-------|---------|
| `ErrTPMNotAvailable` | No TPM or wrong version |
| `ReplayError{InvalidPCRs}` | Event log verification failed |
| `eventSizeErr` | Log truncated/corrupted |

## Common Patterns

**Device Identity (client):**
```go
tpm, _ := OpenTPM(&OpenConfig{})
ak, _ := tpm.NewAK(nil)
params := ak.AttestationParameters()
akBytes, _ := ak.Marshal()
// Send params.Public to server
```

**Device Identity (server):**
```go
params := ActivationParameters{TPMVersion: v2, EK: ekPub, AK: akParams}
secret, encCred, _ := params.Generate()
// Send encCred to client, verify returned secret
```

**Platform Attestation:**
```go
pap, _ := tpm.AttestPlatform(ak, nonce, nil)
pub, _ := ParseAKPublic(pap.Public)
pub.VerifyAll(pap.Quotes, pap.PCRs, nonce)
```

## Platform Notes

- **Linux**: Best support (`/dev/tpm0`, `/dev/tpmrm0`)
- **Windows**: Uses TBS API, less mature
- **TPM 1.2**: Best-effort only, no CI

## Detailed References

- [TPM Operations](references/tpm-operations.md) - AK lifecycle, quotes, EK, platform attestation
- [Event Logs](references/event-logs.md) - Parsing, verification, event types, ReplayError
- [Credential Activation](references/credential-activation.md) - Two-party protocol, CheckAKParameters


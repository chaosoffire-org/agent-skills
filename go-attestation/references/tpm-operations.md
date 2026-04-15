# TPM Operations

## Opening TPM

```go
tpm, _ := OpenTPM(&OpenConfig{})                    // probe system
tpm, _ := OpenTPM(&OpenConfig{CommandChannel: ch}) // custom channel
info, _ := tpm.Info()                              // TPMInfo{Interface, VendorInfo, Manufacturer, FirmwareVersion*}
```

## PCR Operations

```go
pcrs, _ := tpm.PCRs(HashSHA256)    // read all PCRs
banks, _ := tpm.PCRBanks()          // available hash algorithms
log, _ := tpm.MeasurementLog()     // raw event log
```

## AK Lifecycle

```go
// Create
ak, _ := tpm.NewAK(&AKConfig{Name: "name", Parent: &ParentKeyConfig{...}, Algorithm: RSA})

// Persist/Reload
blob, _ := ak.Marshal()
ak, _ = tpm.LoadAK(blob)
ak.Close(tpm)

// Attestation params (send to server)
params := ak.AttestationParameters()
// params.Public, CreateData, CreateAttestation, CreateSignature
```

## Quotes

```go
quote, _ := ak.Quote(tpm, nonce, HashSHA256)       // all 24 PCRs
quote, _ := ak.QuotePCRs(tpm, nonce, HashSHA256, []int{0,1,2})
// Quote.Quote + Quote.Signature
```

## Key Certification

```go
certParams, _ := ak.Certify(tpm, keyHandle)  // prove key is TPM-backed
sig, _ := ak.SignMsg(tpm, msg, opts)         // AK is restricted, signs quotes not arbitrary data
```

## EK Operations

```go
eks, _ := tpm.EKs()              // may lack certificates
eks, _ := tpm.EKCertificates()   // guaranteed to have Certificate field
// EK{Public, Certificate, CertificateURL}
```

## Platform Attestation

High-level: quotes + PCRs + event log combined.

```go
pap, _ := tpm.AttestPlatform(ak, nonce, nil)
// pap.Public, pap.Quotes, pap.PCRs, pap.EventLog

pub, _ := ParseAKPublic(pap.Public)
pub.VerifyAll(pap.Quotes, pap.PCRs, nonce)
```

# Event Logs

Boot measurement logs from firmware. **Untrusted until verified** against PCR values.

## Parsing & Verification

```go
el, _ := ParseEventLog(rawLog)
// el.Algs, el.specIDEvent

// CRITICAL: Verify against TPM quotes
events, err := el.Verify(pcrs)  // returns ReplayError on failure

// Handle verification failure
if rErr, ok := err.(ReplayError); ok {
    fmt.Println("Failed PCRs:", rErr.InvalidPCRs)
}
```

## Accessing Events

```go
// Unverified (debug only!)
events := el.Events(HashSHA256)
for _, e := range events {
    fmt.Printf("PCR %d: %s: %x\n", e.Index, e.Type, e.Digest)
}

// Event: {Index, Type, Data, Digest}
// Type: EV_POST_CODE, EV_EFI_VARIABLE_*, etc.
// e.Type.String() → human-readable name
```

## Common Event Types

| Hex | Name | Description |
|-----|------|-------------|
| 0x00000001 | EV_POST_CODE | Boot code measurement |
| 0x00000005 | EV_ACTION | Boot action |
| 0x80000001 | EV_EFI_VARIABLE_DRIVER_CONFIG | EFI variable config |
| 0x80000002 | EV_EFI_VARIABLE_BOOT | Boot variables |
| 0x800000E0 | EV_EFI_VARIABLE_AUTHORITY | Secure boot |

## Combining Logs

```go
combined, _ := AppendEvents(baseLog, additionalLog)
```

## Caveats

- **Event Type is untrusted** - not verified during replay
- **Unrecognized types** should cause errors
- **Event Data may need validation** against digest

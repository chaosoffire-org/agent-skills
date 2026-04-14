# Race Detector

Detect race conditions in tests and programs.

## Usage

```bash
go test -race ./...
go build -race
go run -race main.go
```

## Visualize

```bash
go test -race -outputdir=/tmp race
# or
go tool trace /tmp/race
```

## Common Race Conditions

```go
// Counter without synchronization
var n int
go func() { n++ }()
go func() { n++ }()
// Use atomic or mutex instead
```

## Race Detector Reports

Shows memory access locations and the conflicting goroutines. Example:

```
WARNING: DATA RACE
Read at 0x00c0000b6008 by goroutine 7:
  ...
Previous write at 0x00c0000b6008 by goroutine 8:
  ...
```

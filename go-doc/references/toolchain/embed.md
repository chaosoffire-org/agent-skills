# Embed (Go 1.16+)

Embed static files into binary.

```go
import "embed"

//go:embed greeting.txt
var greeting string

//go:embed static/*
var staticFS embed.FS

// Multiple files
//go:embed file1.txt file2.txt
var files string
```

## Build

```bash
go build -embedmem   # Use embedding-friendly memory allocator
```

---
name: go-doc
description: Use when writing Go code, answering Go syntax/libraries questions, or debugging. Covers goroutines, channels, select, mutexes, generics, error handling, go mod, go.sum, and toolchain. Triggers on errors like "fatal error: all goroutines are asleep - deadlock!", "runtime error: invalid memory address or nil pointer dereference", "go: go.mod file not found", "go: ambiguous import", goroutine leaks, race conditions, and context cancellation issues.
---

# Go Programming Language

Go is an open-source programming language designed for simplicity, reliability, and efficiency.

## Quick Reference

| Task | Command |
|------|---------|
| Install check | `go version` |
| Format code | `go fmt ./...` |
| Build | `go build` |
| Run | `go run .` |
| Test | `go test ./...` |
| Vet | `go vet ./...` |
| Module init | `go mod init` |
| Tidy deps | `go mod tidy` |
| Doc | `go doc` |

## Language Fundamentals

Core syntax, types, control flow, functions, and generics.

See [references/language-fundamentals/](references/language-fundamentals/)

## Data Structures

Slices, maps, structs, and embedding.

See [references/data-structures/](references/data-structures/)

## Concurrency

Goroutines, channels, select, mutexes, and WaitGroups.

See [references/concurrency/](references/concurrency/)

## Error Handling

Errors as values, wrapping, panics, and recover.

See [references/error-handling/](references/error-handling/)

## Go Modules

Module creation, dependencies, go.mod directives.

See [references/modules/](references/modules/)

## Testing

Test files, table-driven tests, benchmarks.

See [references/testing/](references/testing/)

## Database Access

database/sql patterns, transactions, prepared statements.

See [references/database/](references/database/)

## Toolchain

Build flags, environment, and tool commands.

See [references/toolchain/](references/toolchain/)

## Common Pitfalls

Traps and mistakes to avoid.

See [references/pitfalls/](references/pitfalls/)

## Templates

Ready-to-use code templates for common patterns.

| Template | Purpose |
|---------|---------|
| [templates/hello.go](templates/hello.go) | Basic HTTP server |
| [templates/worker-pool.go](templates/worker-pool.go) | Concurrent job processing |
| [templates/cli.go](templates/cli.go) | CLI with flags and subcommands |
| [templates/database.go](templates/database.go) | Database operations with connection pool |
| [templates/context.go](templates/context.go) | Graceful shutdown pattern |
| [templates/pipeline.go](templates/pipeline.go) | Data pipeline with fan-out |
| [templates/table-test.go](templates/table-test.go) | Table-driven testing |
| [templates/generics.go](templates/generics.go) | Generic functions, types, constraints |

## Best Practices

- Use `gofmt` for formatting (or `go fmt`)
- Check all errors: `if err != nil`
- Getters: name method `Owner()`, not `GetOwner()`
- Interface naming: use `-er` suffix (Reader, Writer, Closer)
- Error strings: no capital letters, no punctuation at end
- Goroutines leak if channels never close - use context or sync
- Slices share underlying memory - append may reallocate
- Nil interface is not nil if it holds typed nil
- Only sender should close channel
- Defer runs at function end, not loop iteration
- Loop variables captured by reference (fix: `v := v` in Go <1.22)
- Maps and slices are reference types
- Struct embedding is not inheritance - it's composition
- Use `go mod tidy` to clean dependencies
- Write table-driven tests for multiple cases
- Use `go vet` and `go test -race`
- Use generics to reduce code duplication (Go 1.18+)
- Document packages with doc comments before package declaration

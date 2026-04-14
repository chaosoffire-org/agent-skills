# Format and Vet

## Format

```bash
go fmt ./...                       # Format code
gofmt -w file.go                  # Write formatted
gofmt -r 'a[b:len(a)] -> a[b:]'  # Rewrite rule
```

## Vet

```bash
go vet ./...                       # Vet code
go vet -atomic                    # Specific checks
go vet -printf                    # Print format analysis
```

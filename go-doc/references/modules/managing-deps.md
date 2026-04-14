# Managing Dependencies

```bash
go get package@version      # Add/update
go get package@latest      # Latest
go get package@upgrade     # Upgrade minor
go get package@patch       # Upgrade patch only
go get -u package          # Upgrade (all)
go mod tidy                # Clean up
go mod download            # Download to cache
go mod verify             # Verify checksums
```

## Best Practices

- Run `go mod tidy` after adding/removing imports
- Commit `go.mod` and `go.sum` together
- Use semantic versions for tags
- Use `@latest` for dependencies, not specific commits
- Pin versions in production (don't use `@upgrade` blindly)
- Use `go get -u` only in dedicated upgrade PRs

# Private Modules

## Environment Variables

```bash
GOPRIVATE=example.com/*      # Skip proxy for private
GONOSUMDB=example.com/*      # Skip checksum verification
```

## Git Configuration

Or in `.gitconfig`:

```ini
[url "git@github:"]
    insteadOf = https://github.com/
```

# Python Version Management

## List and Find Python

```bash
uv python list                  # List available Python versions
uv python list --only-installed # Only installed versions
uv python find                  # Find Python installations
uv python find 3.12              # Find specific version
```

## Install and Manage Python

```bash
uv python install 3.12          # Install Python 3.12
uv python install 3.12.3        # Install specific version
uv python install --preview     # Include preview versions
uv python pin 3.12              # Pin project to version
uv python uninstall 3.11        # Remove Python version
uv python update-shell          # Update shell PATH
```

## Pinning Python Version

Pin your project to a specific Python version using `.python-version`:

```bash
uv python pin 3.12
```

This creates a `.python-version` file that ensures reproducible builds across machines.

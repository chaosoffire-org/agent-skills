# pip-Compatible Interface

For migrating from pip or when you need pip-compatible commands:

## Install Packages

```bash
uv pip install <package>         # Install packages
uv pip install -r requirements.txt
uv pip install -e .             # Editable install
uv pip install --no-deps        # Skip dependencies
```

## Uninstall Packages

```bash
uv pip uninstall <package>      # Remove packages
```

## Query Packages

```bash
uv pip list                     # List installed packages
uv pip freeze                   # Output requirements format
uv pip show <package>           # Show package info
uv pip check                    # Check dependency compatibility
```

## Compile Requirements

```bash
uv pip compile requirements.in  # Compile to requirements.txt
```

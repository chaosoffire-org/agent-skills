---
name: uv-python
description: >
  Use when managing Python virtual environments, installing packages with uv, creating projects,
  running scripts, or managing Python versions. This skill covers uv's full toolkit including
  `uv`, `uvx`, `uv run`, `uv pip`, and `uv python`. Triggers on "uv", "virtual environment",
  "venv", "python package manager", or when working with pyproject.toml/requirements files.
---

# uv Python Management

uv is an extremely fast Python package manager written in Rust. It handles virtual environments,
package installation, Python version management, tool execution, and more.

## Quick Reference

| Task | Command |
|------|---------|
| Create project | `uv init` |
| Create venv | `uv venv .venv` |
| Add dependencies | `uv add <pkg>` |
| Install from lock | `uv sync` |
| Run script | `uv run python script.py` |
| Run without project | `uvx <tool>` |
| Manage Python | `uv python` |
| Install package | `uv pip install <pkg>` |

## Project Management

### Initialize a New Project
```bash
uv init                          # Create new project in current directory
uv init --name my-project        # With specific name
uv init --app                    # Create an application project
uv init --lib                    # Create a library project
uv init --script                 # Create a standalone script
uv init --bare                   # Only pyproject.toml, no README/vcs
```

### Dependency Management
```bash
uv add <package>                 # Add a dependency
uv add <pkg>@<version>          # Add specific version (e.g., uv add requests@2.28.0)
uv add "<pkg>=<version>"        # Add with version constraint
uv add --dev <pkg>              # Add as dev dependency
uv add --optional <extra> <pkg> # Add to optional extra
uv add --git <url>              # Add from git repository
uv add --url <url>              # Add from URL
uv add --path <path>            # Add from local path

uv add -r requirements.txt     # Add from requirements file

uv remove <package>              # Remove a dependency
uv remove --dev <pkg>          # Remove dev dependency

uv sync                          # Sync dependencies (install/update)
uv sync --locked                # Sync using locked versions
uv sync --frozen                # Sync without updating lockfile
uv sync --check                 # Check if sync is needed
```

### Locking
```bash
uv lock                          # Update lockfile
uv lock --check                  # Check if lockfile is up-to-date
uv lock --dry-run               # Preview changes without writing
```

## Virtual Environments

### Create and Activate
```bash
uv venv .venv                           # Create venv in .venv directory
uv venv .venv --python 3.12            # Specific Python version
uv venv .venv --seed                   # Include pip, setuptools, wheel
uv venv .venv --system-site-packages   # Access system packages
uv venv .venv --relocatable            # Make relocatable

# Activate (Unix)
source .venv/bin/activate

# Activate (Windows PowerShell)
.venv\Scripts\Activate.ps1

# Activate (Windows CMD)
.venv\Scripts\activate.bat
```

### Run Commands in Venv
```bash
uv run python script.py        # Run Python script
uv run pytest                  # Run pytest
uv run python -m pip list      # Run pip in venv
uv run --with <pkg> <cmd>      # Run with additional packages
```

## Running Scripts

### Inline Script Dependencies
```bash
uv run python - <<'EOF'
import some_package
print("Hello")
EOF

# Or use script metadata in file
# /// script
# requires-python = ">=3.11"
# dependencies = ["requests", "rich"]
# ///
```

### Run with Temporary Dependencies
```bash
uv run --with rich python -c "from rich import print; print('Hello!')"
uv run --with pytest --with hypothesis tests/
```

## Tool Execution (uvx)

Use `uvx` to run tools without installing them globally. Similar to `npx` in Node.js.

```bash
uvx ruff check .                # Run ruff linter
uvx black .                     # Run black formatter
uvx mypy src/                   # Run mypy type checker
uvx httpx                       # Run httpie-like tool
uvx --from <pkg> <cmd>          # Run command from specific package
uvx --with pandas jupyter lab   # Run with additional packages
```

## Python Version Management

### List and Find Python
```bash
uv python list                  # List available Python versions
uv python list --only-installed # Only installed versions
uv python find                  # Find Python installations
uv python find 3.12              # Find specific version
```

### Install and Manage Python
```bash
uv python install 3.12          # Install Python 3.12
uv python install 3.12.3        # Install specific version
uv python install --preview     # Include preview versions
uv python pin 3.12              # Pin project to version
uv python uninstall 3.11        # Remove Python version
uv python update-shell          # Update shell PATH
```

## pip-Compatible Interface

For migrating from pip or when you need pip-compatible commands:

```bash
uv pip install <package>         # Install packages
uv pip install -r requirements.txt
uv pip install -e .             # Editable install
uv pip install --no-deps        # Skip dependencies
uv pip uninstall <package>      # Remove packages
uv pip list                     # List installed packages
uv pip freeze                   # Output requirements format
uv pip show <package>           # Show package info
uv pip check                    # Check dependency compatibility
uv pip compile requirements.in  # Compile to requirements.txt
```

## Common Workflows

### New Project from Scratch
```bash
uv init --name my-project       # Create project
uv add <core-dep>               # Add main dependencies
uv add --dev <dev-dep>          # Add dev dependencies
uv sync                         # Install everything
uv run python -m my_module      # Run the project
```

### Using with Existing Project
```bash
uv sync                         # Install dependencies from lock
uv add <new-dep>               # Add new dependency
uv sync                         # Update lockfile and install
uv run pytest                  # Run tests
```

### Temporary Tool Usage
```bash
uvx ruff check .                # Lint without installing
uvx mypy src/                  # Type check without installing
uvx --with torch torchvision python train.py
```

### CI/Production
```bash
uv sync --frozen                # Fast, no lockfile updates
uv lock --check                # Verify lockfile is current
uv run --locked pytest         # Run with locked deps
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `UV_PYTHON` | Python version to use |
| `UV_CACHE_DIR` | Cache directory location |
| `UV_NO_CACHE` | Disable caching |
| `UV_OFFLINE` | Work offline |
| `UV_PYTHON_DOWNLOADS` | Auto-download Python (`always`, `never`, `manual`) |
| `UV_INDEX` | Additional package indexes |

## Configuration Files

uv respects project configuration in:
- `pyproject.toml` - Project metadata and dependencies
- `uv.toml` - uv-specific settings
- `.python-version` - Pinned Python version

### Example pyproject.toml
```toml
[project]
name = "my-project"
version = "0.1.0"
requires-python = ">=3.10"
dependencies = ["requests", "rich"]

[project.optional-dependencies]
dev = ["pytest", "ruff", "mypy"]

[tool.uv]
# uv-specific configuration
```

## Best Practices

- **Use `uv run`** instead of activating venv for one-off commands
- **Use `uv sync`** in projects to keep dependencies in sync
- **Use `uvx`** for tools you don't want installed globally
- **Use `--frozen`/`--locked`** in CI for deterministic builds
- **Use `uv lock --check`** in CI to verify lockfile is current
- **Pin Python version** with `.python-version` for reproducible builds
- **Use `--with`** to run scripts with temporary dependencies

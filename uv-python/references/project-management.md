# Project Management

## Initialize a New Project

```bash
uv init                          # Create new project in current directory
uv init --name my-project        # With specific name
uv init --app                    # Create an application project
uv init --lib                    # Create a library project
uv init --script                 # Create a standalone script
uv init --bare                   # Only pyproject.toml, no README/vcs
```

## Dependency Management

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

## Locking

```bash
uv lock                          # Update lockfile
uv lock --check                  # Check if lockfile is up-to-date
uv lock --dry-run               # Preview changes without writing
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

### CI/Production

```bash
uv sync --frozen                # Fast, no lockfile updates
uv lock --check                # Verify lockfile is current
uv run --locked pytest         # Run with locked deps
```

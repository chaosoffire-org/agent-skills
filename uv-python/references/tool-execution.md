# Tool Execution (uvx)

Use `uvx` to run tools without installing them globally. Similar to `npx` in Node.js.

## Basic Usage

```bash
uvx ruff check .                # Run ruff linter
uvx black .                     # Run black formatter
uvx mypy src/                   # Run mypy type checker
uvx httpx                       # Run httpie-like tool
```

## Advanced Options

```bash
uvx --from <pkg> <cmd>          # Run command from specific package
uvx --with pandas jupyter lab   # Run with additional packages
```

## Common Use Cases

### Linting and Formatting

```bash
uvx ruff check .                # Lint without installing
uvx ruff format .              # Format without installing
```

### Type Checking

```bash
uvx mypy src/                  # Type check without installing
```

### Temporary Tool Usage

```bash
uvx ruff check .                # Lint without installing
uvx mypy src/                  # Type check without installing
uvx --with torch torchvision python train.py
```

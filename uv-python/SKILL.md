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

Initialize projects, manage dependencies, and handle locking.

See [references/project-management.md](references/project-management.md) for detailed commands.

## Virtual Environments

Create and manage Python virtual environments.

See [references/virtual-environments.md](references/virtual-environments.md) for detailed commands.

## Python Version Management

List, install, and manage Python versions.

See [references/python-versions.md](references/python-versions.md) for detailed commands.

## Tool Execution (uvx)

Run tools without installing them globally. Similar to `npx` in Node.js.

See [references/tool-execution.md](references/tool-execution.md) for detailed commands.

## pip-Compatible Interface

For migrating from pip or when you need pip-compatible commands.

See [references/pip-interface.md](references/pip-interface.md) for detailed commands.

## Configuration

Environment variables and configuration files.

See [references/configuration.md](references/configuration.md) for details.

## Best Practices

- **Use `uv run`** instead of activating venv for one-off commands
- **Use `uv sync`** in projects to keep dependencies in sync
- **Use `uvx`** for tools you don't want installed globally
- **Use `--frozen`/`--locked`** in CI for deterministic builds
- **Use `uv lock --check`** in CI to verify lockfile is current
- **Pin Python version** with `.python-version` for reproducible builds
- **Use `--with`** to run scripts with temporary dependencies

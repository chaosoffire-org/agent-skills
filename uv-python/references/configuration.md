# Configuration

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

## Example pyproject.toml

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

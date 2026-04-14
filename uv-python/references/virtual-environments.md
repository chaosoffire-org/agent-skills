# Virtual Environments

## Create and Activate

```bash
uv venv .venv                           # Create venv in .venv directory
uv venv .venv --python 3.12            # Specific Python version
uv venv .venv --seed                   # Include pip, setuptools, wheel
uv venv .venv --system-site-packages   # Access system packages
uv venv .venv --relocatable            # Make relocatable
```

### Activate (Unix)
```bash
source .venv/bin/activate
```

### Activate (Windows PowerShell)
```bash
.venv\Scripts\Activate.ps1
```

### Activate (Windows CMD)
```bash
.venv\Scripts\activate.bat
```

## Run Commands in Venv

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
```

### Script Metadata

Add metadata at the top of your Python script:

```python
# /// script
# requires-python = ">=3.11"
# dependencies = ["requests", "rich"]
# ///

import requests
from rich import print

print("Hello!")
```

### Run with Temporary Dependencies

```bash
uv run --with rich python -c "from rich import print; print('Hello!')"
uv run --with pytest --with hypothesis tests/
```

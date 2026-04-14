# Workspaces (multi-module)

## Initialize Workspace

```bash
go work init ./module1 ./module2
# Creates go.work
go work use ./module3
```

## go.work

```go
go 1.21

use (
    ./module1
    ./module2
    ./module3
)
```

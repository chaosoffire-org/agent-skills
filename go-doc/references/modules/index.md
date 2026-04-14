# Go Modules

Dependency management system since Go 1.11.

## Quick Reference

```bash
go mod init module/path        # Initialize
go mod tidy                    # Clean dependencies
go mod download                # Download
go get package@version        # Add dependency
go work init ./a ./b           # Workspace
```

## Sections

- [Creating Modules](creating-modules.md)
- [go.mod Directives](directives.md)
- [Managing Dependencies](managing-deps.md)
- [Module Versions](versions.md)
- [Vendoring](vendoring.md)
- [Workspaces](workspaces.md)
- [Module Queries](queries.md)
- [Private Modules](private-modules.md)
- [go.sum](gosum.md)
- [Proxy](proxy.md)

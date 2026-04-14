# Module Commands

```bash
go mod init module/path           # Initialize
go mod tidy                       # Clean dependencies
go mod download                   # Download
go mod verify                     # Verify checksums
go mod why module                 # Why dependency
go mod graph                      # Dependency graph
go mod list                       # List dependencies

go get package@version           # Add dependency
go get -u package                 # Upgrade
go work init ./a ./b              # Workspace
```

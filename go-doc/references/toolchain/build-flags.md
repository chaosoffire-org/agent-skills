# Build Flags

```bash
go build -ldflags="-s -w"         # Strip symbols
go build -ldflags="-X main.Version=1.0"
go build -tags=tag1,tag2
go build -mod=vendor              # Use vendor
go build -mod=readonly            # Fail on updates
go build -gcflags="-N -l"        # Debug compiler flags (disable optimizations)
```

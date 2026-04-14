# Vendoring

## Create Vendor

```bash
go mod vendor              # Create vendor/
# vendor/modules.txt lists vendored deps
```

## Build with Vendor

```bash
go build -mod=vendor
```

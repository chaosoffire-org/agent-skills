# go.mod Directives

```go
// module declares the module path (unique identifier)
module example.com/mymodule

// go declares minimum Go version
go 1.21

// require declares a dependency
require (
    github.com/pkg/errors v0.9.0
    golang.org/x/text v0.14.0
)

// replace redirects import paths
replace golang.org/x/text => ../text

// exclude removes a version
exclude golang.org/x/text v0.14.0

// retract signals problematic versions
retract v1.0.0 // contains security issue
retract [v1.0.0, v1.0.5] // range of bad versions

// tool declares a tool dependency
tool golang.org/x/tools/gopls

// godebug sets default GODEBUG settings
godebug golang.org/x/text/memory=1
```

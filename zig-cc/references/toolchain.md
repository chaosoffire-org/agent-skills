# Toolchain Discovery

Zig automatically downloads and manages required sysroots:

```bash
zig env                    # Show Zig environment and paths
zig targets                # List all available targets
```

## POSIX Compatibility

When using Zig toolchain commands as drop-ins, set environment variables for transparent use:

```bash
export CC=zig cc
export CXX=zig c++
export AR=zig ar
export RANLIB=zig ranlib
export DLLTOOL=zig dlltool
export RC=zig rc

# Now use standard build commands
./configure
make
```

## Windows-Specific Notes

- `zig lib` is a drop-in for `lib.exe` (Microsoft Library Manager)
- `zig rc` is a drop-in for `rc.exe` (Windows Resource Compiler)
- `zig dlltool` is for MinGW-style DLL builds
- For MSVC targeting, use `-target x86_64-windows-msvc` (requires MSVC installed)

## Important Differences from GNU Tools

- Zig toolchain targets are specified with `-target`, not environment variables
- Zig manages its own sysroots automatically in `~/.zigwrap`
- Static linking with `-static` uses musl libc on Linux targets by default unless glibc is specified
- C++ standard library defaults to LLVM's libc++ for most targets

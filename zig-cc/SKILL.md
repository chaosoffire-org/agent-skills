---
name: zig-cc
description: Use Zig as a drop-in C/C++ cross-compiler toolchain. Use when the user wants to cross-compile C/C++ code with zig cc, zig c++, zig ar, zig ranlib, zig dlltool, zig lib, zig objcopy, or zig rc — without installing separate cross-compilers.
compatibility: Requires Zig compiler (zig.io). Targets are downloaded automatically.
metadata:
  author: ziglang
  version: "1.0"
---

# Zig Cross-Compiler Toolchain

Use Zig as a drop-in replacement for GNU toolchain binaries to cross-compile C/C++ projects without installing cross-compilers.

## Quick Reference

| Tool | Purpose | Drop-in for |
|------|---------|-------------|
| `zig cc` | C compiler | gcc, clang, cl.exe |
| `zig c++` | C++ compiler | g++, clang++, cl.exe |
| `zig ar` | Archiver (static libraries) | ar, lib.exe |
| `zig ranlib` | Index generator for archives | ranlib |
| `zig dlltool` | DLL creation (Windows) | dlltool.exe |
| `zig lib` | Library manager (Windows) | lib.exe |
| `zig objcopy` | Object file copy/convert | objcopy |
| `zig rc` | Resource compiler (Windows) | rc.exe |

## Target Specification

Use `-target <os>-<arch>-<libc>` to specify the cross-compilation target:

```bash
# Linux targets
-target x86_64-linux-gnu     # x86_64 Linux (glibc)
-target aarch64-linux-gnu    # ARM64 Linux (glibc)
-target arm-linux-gnueabihf # ARMv7 Linux (glibc, hard float)
-target riscv64-linux-gnu   # RISC-V64 Linux

# macOS targets
-target x86_64-macos         # x86_64 macOS
-target aarch64-macos        # ARM64 macOS

# Windows targets
-target x86_64-windows-gnu   # x86_64 Windows (MinGW)
-target x86_64-windows-msvc  # x86_64 Windows (MSVC)
-target i386-windows-gnu     # x86 Windows (MinGW)

# Bare metal / no libc
-target thumb-freestanding-none-eabi  # ARM Cortex-M
```

## Common Usage Patterns

### Cross-Compile a C Program

```bash
zig cc -target aarch64-linux-gnu -o myapp main.c
```

### Cross-Compile with sysroot

```bash
zig cc -target x86_64-linux-gnu -sysroot /path/to/sysroot -o myapp main.c
```

### Create a Static Library

```bash
zig ar rcs libfoo.a object1.o object2.o
```

### Create a Shared Library (Linux)

```bash
zig cc -shared -target x86_64-linux-gnu -o libfoo.so foo.c
```

### Windows DLL with .def File

```bash
zig dlltool -d libfoo.def -l libfoo.a -D libfoo.dll
```

### Compile a Windows Resource File

```bash
zig rc -target i386-windows-gnu myresource.rc
zig rc -target x86_64-windows-gnu myresource.rc
```

### Copy/Convert Object Files

```bash
zig objcopy -O binary input.o output.bin
zig objcopy -O elf32-littlearm input.o output.elf
```

### Static Linking with musl libc

```bash
zig cc -target x86_64-linux-musl -static -o myapp main.c
```

## Toolchain Discovery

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

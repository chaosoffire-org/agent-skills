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

Specify cross-compilation targets using `-target <os>-<arch>-<libc>`.

See [references/targets.md](references/targets.md) for all available targets.

## Common Usage Patterns

See [references/usage-patterns.md](references/usage-patterns.md) for detailed examples:
- Cross-compile C programs
- Create static and shared libraries
- Windows DLL and resource files
- Object file conversion

## Toolchain Discovery

Discover Zig's environment and available targets.

See [references/toolchain.md](references/toolchain.md) for:
- Zig environment and paths
- POSIX compatibility (environment variables for drop-in use)
- Windows-specific notes
- Differences from GNU tools

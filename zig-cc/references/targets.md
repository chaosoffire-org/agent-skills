# Target Specification

Use `-target <os>-<arch>-<libc>` to specify the cross-compilation target.

## Format

```
-target <os>-<arch>-<libc>
```

## Linux Targets

```bash
-target x86_64-linux-gnu     # x86_64 Linux (glibc)
-target aarch64-linux-gnu    # ARM64 Linux (glibc)
-target arm-linux-gnueabihf # ARMv7 Linux (glibc, hard float)
-target riscv64-linux-gnu   # RISC-V64 Linux
```

## macOS Targets

```bash
-target x86_64-macos         # x86_64 macOS
-target aarch64-macos        # ARM64 macOS
```

## Windows Targets

```bash
-target x86_64-windows-gnu   # x86_64 Windows (MinGW)
-target x86_64-windows-msvc  # x86_64 Windows (MSVC)
-target i386-windows-gnu     # x86 Windows (MinGW)
```

## Bare Metal / No libc

```bash
-target thumb-freestanding-none-eabi  # ARM Cortex-M
```

## Static Linking with musl libc

```bash
zig cc -target x86_64-linux-musl -static -o myapp main.c
```

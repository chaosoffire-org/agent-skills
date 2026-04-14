# Common Usage Patterns

## Cross-Compile a C Program

```bash
zig cc -target aarch64-linux-gnu -o myapp main.c
```

## Cross-Compile with sysroot

```bash
zig cc -target x86_64-linux-gnu -sysroot /path/to/sysroot -o myapp main.c
```

## Create a Static Library

```bash
zig ar rcs libfoo.a object1.o object2.o
```

## Create a Shared Library (Linux)

```bash
zig cc -shared -target x86_64-linux-gnu -o libfoo.so foo.c
```

## Windows DLL with .def File

```bash
zig dlltool -d libfoo.def -l libfoo.a -D libfoo.dll
```

## Compile a Windows Resource File

```bash
zig rc -target i386-windows-gnu myresource.rc
zig rc -target x86_64-windows-gnu myresource.rc
```

## Copy/Convert Object Files

```bash
zig objcopy -O binary input.o output.bin
zig objcopy -O elf32-littlearm input.o output.elf
```

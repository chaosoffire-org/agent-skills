# Control Flow

## If Statement

No parentheses, mandatory braces on same line.

```go
if x > 0 {
    return y
}

// If with initialization (common for err)
if err := file.Chmod(0664); err != nil {
    return err
}
```

## For Loop

Three forms:

```go
for i := 0; i < 10; i++ { }
for condition { }        // while-style
for { }                  // infinite loop
for k, v := range m { } // range over map/slice
```

## Switch

No automatic fallthrough, cases can be comma-separated.

```go
switch x {
case 1:
    fmt.Println("one")
case 2, 3:               // multiple values
    fmt.Println("two or three")
case getValue():         // function call OK
    fmt.Println("value")
default:
    fmt.Println("other")
}

// Switch with no expression (like if-else chain)
switch {
case x > 0:
    fmt.Println("positive")
case x < 0:
    fmt.Println("negative")
default:
    fmt.Println("zero")
}
```

## Type Switch

```go
var t interface{}
t = something
switch v := t.(type) {
case int:
    fmt.Printf("int: %d\n", v)
case string:
    fmt.Printf("string: %s\n", v)
default:
    fmt.Printf("unknown: %T\n", v)
}
```

## Break and Continue

```go
// Break (explicit not needed, but can use labeled break)
for {
    switch {
    case true:
        break // breaks switch, not for
    }
}

// Continue (with label)
outer:
for i := 0; i < 10; i++ {
    for j := 0; j < 10; j++ {
        if j == 5 {
            continue outer // continues outer loop
        }
    }
}
```

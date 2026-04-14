# Structs

Composite types with named fields.

## Declaration and Initialization

```go
type Person struct {
    Name string
    Age  int
}

p := Person{Name: "Alice", Age: 30}
p := Person{} // zeroed
p := new(Person) // returns *Person

// Field access
p.Name = "Bob"
```

## Embedding

Not inheritance - it's composition.

```go
type Employee struct {
    Person           // anonymous field (promotes methods/fields)
    Company string
}

e := Employee{}
e.Name = "Carol"         // promoted from Person
e.Person.Name = "Carol"  // same, explicit

// Embedding with same field name (shadowing)
type Manager struct {
    Person
    Name string // shadows Person.Name
}

// Struct literals
p := Person{Name: "Dave", Age: 25}
```

## Memory Alignment

Field order matters for size.

```go
type A struct {
    bool  // 1 byte + 7 padding
    int64 // 8 bytes
} // 16 bytes total

type B struct {
    int64 // 8 bytes
    bool  // 1 byte + 7 padding
} // 16 bytes total

type C struct {
    bool // 1 byte
    _    [7]byte // padding
    int64
} // 16 bytes, explicit padding
```

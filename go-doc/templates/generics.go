// Template: Generics Patterns
// Purpose: Generic functions, types, and constraints (Go 1.18+)
// Usage: Copy and customize for type-safe reusable code
//
// Run: go run generics.go

package main

import (
	"fmt"
	"constraints"
)

// Type constraint
type Ordered interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 |
		~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 |
		~float32 | ~float64 |
		~string
}

// Generic function with constraint
func Min[T Ordered](a, b T) T {
	if a < b {
		return a
	}
	return b
}

func Max[T Ordered](a, b T) T {
	if a > b {
		return a
	}
	return b
}

// Generic slice functions
func Contains[T comparable](slice []T, item T) bool {
	for _, v := range slice {
		if v == item {
			return true
		}
	}
	return false
}

func IndexOf[T comparable](slice []T, item T) int {
	for i, v := range slice {
		if v == item {
			return i
		}
	}
	return -1
}

func Filter[T any](slice []T, predicate func(T) bool) []T {
	result := make([]T, 0)
	for _, v := range slice {
		if predicate(v) {
			result = append(result, v)
		}
	}
	return result
}

func Map[T, U any](slice []T, transform func(T) U) []U {
	result := make([]U, len(slice))
	for i, v := range slice {
		result[i] = transform(v)
	}
	return result
}

// Generic Stack type
type Stack[T any] struct {
	items []T
}

func NewStack[T any]() *Stack[T] {
	return &Stack[T]{items: make([]T, 0)}
}

func (s *Stack[T]) Push(item T) {
	s.items = append(s.items, item)
}

func (s *Stack[T]) Pop() (T, bool) {
	if len(s.items) == 0 {
		var zero T
		return zero, false
	}
	item := s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return item, true
}

func (s *Stack[T]) Peek() (T, bool) {
	if len(s.items) == 0 {
		var zero T
		return zero, false
	}
	return s.items[len(s.items)-1], true
}

func (s *Stack[T]) Len() int {
	return len(s.items)
}

// Generic Pair
type Pair[K, V any] struct {
	Key   K
	Value V
}

func NewPair[K, V any](key K, value V) *Pair[K, V] {
	return &Pair[K, V]{Key: key, Value: value}
}

// Use constraints package (Go 1.21+)
func Sum[T constraints.Integer](values []T) T {
	var sum T
	for _, v := range values {
		sum += v
	}
	return sum
}

func main() {
	// Generic functions
	fmt.Println("Min/Max:", Min(3, 5), Max(3, 5))
	fmt.Println("Min/Max strings:", Min("apple", "banana"), Max("apple", "banana"))

	// Slice operations
	nums := []int{1, 2, 3, 4, 5}
	fmt.Println("Contains 3:", Contains(nums, 3))
	fmt.Println("IndexOf 3:", IndexOf(nums, 3))

	// Filter and Map
	evens := Filter(nums, func(n int) bool { return n%2 == 0 })
	doubled := Map(nums, func(n int) int { return n * 2 })
	fmt.Println("Evens:", evens)
	fmt.Println("Doubled:", doubled)

	// Generic Stack
	stack := NewStack[int]()
	stack.Push(1)
	stack.Push(2)
	stack.Push(3)
	fmt.Println("Stack peek:", stack.Peek())
	fmt.Println("Stack pop:", stack.Pop())
	fmt.Println("Stack pop:", stack.Pop())

	// Generic Pair
	pair := NewPair("name", "Alice")
	fmt.Printf("Pair: %s = %s\n", pair.Key, pair.Value)

	// Sum with constraints
	fmt.Println("Sum:", Sum(nums))
}

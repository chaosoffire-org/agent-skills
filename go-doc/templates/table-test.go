// Template: Table-Driven Tests
// Purpose: Comprehensive testing pattern with subtests
// Usage: Copy and customize for testing Go code
//
// Run: go test -v ./...

package main

import (
	"fmt"
	"strings"
	"testing"
)

// Example function to test
func Split(s, sep string) []string {
	return strings.Split(s, sep)
}

func TestSplit(t *testing.T) {
	tests := []struct {
		name     string
		input    string
		sep      string
		expected []string
		wantErr  bool
	}{
		{
			name:     "simple split",
			input:    "a,b,c",
			sep:      ",",
			expected: []string{"a", "b", "c"},
			wantErr:  false,
		},
		{
			name:     "single element",
			input:    "a",
			sep:      ",",
			expected: []string{"a"},
			wantErr:  false,
		},
		{
			name:     "no match",
			input:    "a,b,c",
			sep:      "|",
			expected: []string{"a,b,c"},
			wantErr:  false,
		},
		{
			name:     "empty string",
			input:    "",
			sep:      ",",
			expected: []string{""},
			wantErr:  false,
		},
		{
			name:     "empty sep",
			input:    "abc",
			sep:      "",
			expected: []string{"a", "b", "c"},
			wantErr:  false,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := Split(tt.input, tt.sep)
			if len(got) != len(tt.expected) {
				t.Errorf("Split(%q, %q) len=%d, want %d",
					tt.input, tt.sep, len(got), len(tt.expected))
				return
			}
			for i := range got {
				if got[i] != tt.expected[i] {
					t.Errorf("Split(%q, %q)[%d] = %q, want %q",
						tt.input, tt.sep, i, got[i], tt.expected[i])
				}
			}
		})
	}
}

// Benchmark with table-driven approach
func BenchmarkSplit(b *testing.B) {
	tests := []struct {
		name  string
		input string
		sep   string
	}{
		{"short", "a,b,c", ","},
		{"medium", strings.Repeat("a,b,c,", 100), ","},
		{"long", strings.Repeat("a,b,c,d,e,f,", 1000), ","},
	}

	for _, tt := range tests {
		b.Run(tt.name, func(b *testing.B) {
			for i := 0; i < b.N; i++ {
				Split(tt.input, tt.sep)
			}
		})
	}
}

func main() {
	// Run examples
	fmt.Println("Test examples:")
	result := Split("hello,world,go", ",")
	fmt.Printf("Split result: %v\n", result)
}

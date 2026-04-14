// Template: CLI Application
// Purpose: Basic CLI with flags and subcommands
// Usage: Copy and customize for CLI tools
//
// Run: go run cli.go --help
//      go run cli.go greet --name Alice
//      go run cli.go version

package main

import (
	"flag"
	"fmt"
	"os"
	"strings"
)

var (
	version = "dev"
	commit  = "none"
	date    = "unknown"
)

func main() {
	if len(os.Args) < 2 {
		printUsage()
		os.Exit(1)
	}

	switch os.Args[1] {
	case "greet":
		greetCmd := flag.NewFlagSet("greet", flag.ExitOnError)
		name := greetCmd.String("name", "World", "Name to greet")
		greetCmd.Parse(os.Args[2:])
		fmt.Printf("Hello, %s!\n", *name)

	case "version", "v":
		fmt.Printf("Version: %s\nCommit: %s\nDate: %s\n", version, commit, date)

	case "upper":
		upperCmd := flag.NewFlagSet("upper", flag.ExitOnError)
		upperCmd.Parse(os.Args[2:])
		if upperCmd.Parsed() {
			fmt.Println(strings.ToUpper(strings.Join(upperCmd.Args(), " ")))
		}

	case "help", "-h", "--help":
		printUsage()

	default:
		fmt.Printf("Unknown command: %s\n", os.Args[1])
		printUsage()
		os.Exit(1)
	}
}

func printUsage() {
	fmt.Println(`CLI Tool - Example

Usage:
  cli greet --name <name>    Greet someone
  cli upper <text>           Convert to uppercase
  cli version                Show version
  cli help                   Show this help`)
}

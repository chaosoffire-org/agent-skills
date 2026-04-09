---
name: ddgr
description: |
  Use when needing to search the web from the terminal, query DuckDuckGo, look up quick answers,
  search with site-specific filters, use DuckDuckGo Bangs, or when asked to "search for X online"
  or "look up X on the web". Also use when user asks to learn how to use ddgr or wants a reference
  guide for DuckDuckGo command-line search. Triggered by mentions of "ddgr", "DuckDuckGo from
  terminal", "privacy-respecting search", or "DuckDuckGo Bangs".
---

# ddgr: DuckDuckGo from the Terminal

A cmdline utility to search DuckDuckGo (HTML version) from the terminal. Privacy-aware, fast, and feature-rich.

**IMPORTANT:** Always use `uvx ddgr` to run ddgr. Other installation methods are not supported.

## Quick Reference

### Basic Search
```bash
uvx ddgr "search query"              # Basic search
uvx ddgr hello world                 # Multiple keywords
uvx ddgr --np "query"                # No prompt mode (exit after results)
uvx ddgr -j "query"                  # I'm Feeling Ducky (open first result)
```

### Navigation & Output
```bash
uvx ddgr -n 5 "query"                # Show 5 results per page (default: 10, max: 25)
uvx ddgr -n 0 "query"                # Show all results fetched
uvx ddgr -x "query"                  # Expand URLs (show full URL, not just domain)
uvx ddgr --json "query"              # Output in JSON format
uvx ddgr --rev "query"               # Reverse order (newest last)
```

### Filtering & Search Modifiers
```bash
uvx ddgr -w amazon.com "product"     # Site-specific search
uvx ddgr -t d "query"               # Last day (d=day, w=week, m=month, y=year)
uvx ddgr -r us-en "query"            # Region-specific (default: us-en)
uvx ddgr --unsafe "query"            # Disable safe search
uvx ddgr "filetype:pdf document"     # File type search
```

### Omniprompt Keys (Interactive Mode)
```
n, p, f             Next, previous, first page
index               Open result by index in browser
o 1 2 3             Open indices 1, 2, 3 in browser
o 1-5               Open range 1-5 in browser
o a                 Open all results
O [args]            Same as 'o' but force GUI browser
d keywords          New search (prefix with 'd' to avoid conflict)
x                   Toggle URL expansion
c index             Copy URL to clipboard
q, ^D, double Enter Exit
?                   Show help
*                   Any other input = new search keywords
```

### Advanced Options
```bash
uvx ddgr -p localhost:8118 "query"   # Use HTTPS proxy
uvx ddgr --noua "query"              # Disable user agent
uvx ddgr --colors bjdxxy "query"     # Custom color scheme
uvx ddgr --url-handler urlhandler    # Custom URL handler script
uvx ddgr --gui-browser "query"       # Force GUI browser for bangs
```

## Examples

### 1. Basic Search
```bash
uvx ddgr "hello world"
```

### 2. I'm Feeling Ducky (Open First Result Directly)
```bash
uvx ddgr -j "github ddgr"
```

### 3. DuckDuckGo Bangs
```bash
uvx ddgr !w wikipedia search         # Search Wikipedia
uvx ddgr !w hello world             # Wikipedia search
uvx ddgr !yt python tutorial        # YouTube search
uvx ddgr !gh jarun                  # GitHub search
```
Bang syntax: `!<shortcut> <query>`

### 4. Site-Specific Search
```bash
uvx ddgr -w github.com ddgr          # Search within github.com
uvx ddgr -w amazon.com "laptop"     # Amazon product search
```

### 5. Time-Limited Search
```bash
uvx ddgr -t d "news"                # Last 24 hours
uvx ddgr -t w "topic"               # Last week
uvx ddgr -t m "topic"               # Last month
uvx ddgr -t y "topic"               # Last year
```

### 6. Region-Specific Search
```bash
uvx ddgr -r in-en " cricket"        # India in English
uvx ddgr -r uk-en " brexit"          # UK in English
uvx ddgr -r de-de " politik"          # Germany in German
```

### 7. Quote Search
```bash
uvx ddgr "exact phrase here"
```

### 8. No-Prompt Mode (Scripting)
```bash
uvx ddgr --np "weather Tokyo"        # Returns results and exits
uvx ddgr --np --json "query"         # JSON output for parsing
```

## Common Mistakes

| Mistake | Correction |
|---------|------------|
| Forgetting `--np` in scripts | Add `--np` to exit immediately |
| Bang `!` not escaped in shell | Use quotes: `uvx ddgr '!w query'` |
| Asking for page 0 results | `-n 0` shows actual count fetched, not all results |
| Safe search blocking results | Use `--unsafe` to disable |

## Environment Variables

```bash
BROWSER=w3m uvx ddgr "query"         # Set text-based browser
DDGR_COLORS=bjdxxy uvx ddgr "query" # Custom colors
https_proxy=localhost:8118 uvx ddgr  # Use proxy
```

## Installation

```bash
uvx ddgr "query"                     # Run using uvx (only supported method)
```

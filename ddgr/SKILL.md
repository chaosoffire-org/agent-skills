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

### Advanced Options
```bash
uvx ddgr -p localhost:8118 "query"   # Use HTTPS proxy
uvx ddgr --noua "query"              # Disable user agent
uvx ddgr --colors bjdxxy "query"     # Custom color scheme
uvx ddgr --url-handler urlhandler    # Custom URL handler script
uvx ddgr --gui-browser "query"       # Force GUI browser for bangs
```

### Environment Variables
```bash
BROWSER=w3m uvx ddgr "query"         # Set text-based browser
DDGR_COLORS=bjdxxy uvx ddgr "query" # Custom colors
https_proxy=localhost:8118 uvx ddgr  # Use proxy
```

## DuckDuckGo Bangs

Bang syntax: `!<shortcut> <query>`

```bash
uvx ddgr !w wikipedia search         # Search Wikipedia
uvx ddgr !yt python tutorial        # YouTube search
uvx ddgr !gh jarun                  # GitHub search
```

## Interactive Mode (Omniprompt)

See [references/omniprompt.md](references/omniprompt.md) for full key reference:
- `n/p/f` - Navigate pages
- `o <index>` - Open result in browser
- `c <index>` - Copy URL to clipboard
- `q` or `^D` - Exit

## Examples

See [references/examples.md](references/examples.md) for detailed examples:
- Basic and time-limited searches
- Site-specific and region-specific searches
- No-prompt mode for scripting

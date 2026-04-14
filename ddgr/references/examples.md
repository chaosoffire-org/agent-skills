# Examples

## Basic Search

```bash
uvx ddgr "hello world"
```

## I'm Feeling Ducky (Open First Result Directly)

```bash
uvx ddgr -j "github ddgr"
```

## DuckDuckGo Bangs

```bash
uvx ddgr !w wikipedia search         # Search Wikipedia
uvx ddgr !w hello world             # Wikipedia search
uvx ddgr !yt python tutorial        # YouTube search
uvx ddgr !gh jarun                  # GitHub search
```

Bang syntax: `!<shortcut> <query>`

## Site-Specific Search

```bash
uvx ddgr -w github.com ddgr          # Search within github.com
uvx ddgr -w amazon.com "laptop"     # Amazon product search
```

## Time-Limited Search

```bash
uvx ddgr -t d "news"                # Last 24 hours
uvx ddgr -t w "topic"               # Last week
uvx ddgr -t m "topic"               # Last month
uvx ddgr -t y "topic"               # Last year
```

## Region-Specific Search

```bash
uvx ddgr -r in-en " cricket"        # India in English
uvx ddgr -r uk-en " brexit"          # UK in English
uvx ddgr -r de-de " politik"          # Germany in German
```

## Quote Search

```bash
uvx ddgr "exact phrase here"
```

## No-Prompt Mode (Scripting)

```bash
uvx ddgr --np "weather Tokyo"        # Returns results and exits
uvx ddgr --np --json "query"         # JSON output for parsing
```

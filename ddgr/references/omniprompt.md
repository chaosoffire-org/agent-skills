# Omniprompt Keys (Interactive Mode)

Keys available when ddgr shows results:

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

## Common Mistakes

| Mistake | Correction |
|---------|------------|
| Forgetting `--np` in scripts | Add `--np` to exit immediately |
| Bang `!` not escaped in shell | Use quotes: `uvx ddgr '!w query'` |
| Asking for page 0 results | `-n 0` shows actual count fetched, not all results |
| Safe search blocking results | Use `--unsafe` to disable |

# tomd — To Markdown

Convert HTML to Markdown — from a URL, local file, or stdin. Powered by [kreuzberg-dev/html-to-markdown](https://github.com/kreuzberg-dev/html-to-markdown).

## Usage

```bash
# Fetch URL, auto-name output from <title>
tomd https://en.wikipedia.org/wiki/Rust_(programming_language) -p aggressive -m

# Explicit output file
tomd https://example.com/article -o article.md

# Local file
tomd page.html -o page.md

# Stdin
curl -s https://example.com | tomd -

# Exclude elements by tag name
tomd https://example.com --exclude "nav,footer,script"

# Dry-run with verbose logging
tomd https://example.com --dry-run -v

# Plain text output (no markdown formatting)
tomd https://example.com -f plain -o page.txt
```

### Options

| Flag | Description |
|------|-------------|
| `-o, --output <path>` | Output file path (auto-derived if omitted) |
| `-f, --format <fmt>` | Output format: `markdown`, `djot`, `plain` |
| `-p, --preprocess [preset]` | Clean web HTML (`minimal`, `standard`, `aggressive`) |
| `-m, --metadata` | Include YAML frontmatter with title, OG tags, etc. |
| `--exclude <tags>` | Remove HTML elements entirely by tag name (comma-separated) |
| `-w, --wrap` | Enable text wrapping at 80 chars |
| `--stdout` | Write to stdout instead of file |
| `--timeout <sec>` | HTTP fetch timeout (default: 30) |
| `--user-agent <ua>` | Custom User-Agent string |
| `--type <type>` | Force resource type: `url`, `file`, or `stdin` |
| `-v, --verbose` | Show warnings and timing |
| `--dry-run` | Report what would happen, don't write |

## Resource Auto-Detection

The single `<resource>` argument is auto-detected:

| Input | Detected as |
|-------|-------------|
| `https://...` or `http://...` | URL (fetched via HTTP) |
| `path/to/file.html` | Local file (read from disk) |
| `-` | Stdin (pipe mode) |

Use `--type url|file|stdin` to override when auto-detection is ambiguous.

## Build

```bash
cargo build --release
```

Binary at `target/release/tomd` (~10 MB, statically linked).

## Dependencies

- **kreuzberg** `html-to-markdown-rs` — HTML to Markdown conversion engine
- **reqwest** — HTTP client (rustls TLS, no OpenSSL)
- **clap** — CLI argument parsing
- **serde_yaml** — YAML frontmatter output
- **regex** — element exclusion preprocessing

## Future

The single-arg design extends naturally to new input types:

```bash
tomd report.pdf      # → PDF text extraction
tomd scan.jpg        # → OCR → Markdown
tomd document.docx   # → Office doc → Markdown
```

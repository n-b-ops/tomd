use clap::Parser;
use std::path::PathBuf;

/// Convert HTML to Markdown — from a URL, local file, or stdin.
#[derive(Parser, Debug)]
#[command(name = "tomd", version, about)]
pub struct Args {
    /// Resource to convert: URL (http://...), file path, or "-" for stdin
    pub resource: String,

    /// Output file path (default: auto-derived from <title> or filename)
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,

    /// Output format (markdown, djot, plain)
    #[arg(short = 'f', long, default_value = "markdown")]
    pub format: String,

    /// Preprocess HTML before conversion (preset: minimal, standard, aggressive)
    #[arg(short = 'p', long, default_missing_value = "standard", num_args = 0..=1)]
    pub preprocess: Option<String>,

    /// Include YAML frontmatter with extracted metadata
    #[arg(short = 'm', long)]
    pub metadata: bool,

    /// HTML tag names to remove completely (comma-separated, e.g. "nav,script,footer")
    #[arg(long)]
    pub exclude: Vec<String>,

    /// Enable text wrapping at 80 chars
    #[arg(short = 'w', long)]
    pub wrap: bool,

    /// Write to stdout instead of file
    #[arg(long)]
    pub stdout: bool,

    /// HTTP fetch timeout in seconds
    #[arg(long, default_value = "30")]
    pub timeout: u64,

    /// Custom User-Agent string
    #[arg(long)]
    pub user_agent: Option<String>,

    /// Show warnings and timing
    #[arg(short = 'v', long)]
    pub verbose: bool,

    /// Report what would happen, don't write
    #[arg(long)]
    pub dry_run: bool,

    /// Force resource type (url, file, stdin)
    #[arg(long)]
    pub r#type: Option<String>,
}

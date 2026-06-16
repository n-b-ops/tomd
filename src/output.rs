use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::config::Args;
use crate::convert::ConversionResult;
use crate::resolve::HtmlSource;

/// Write the conversion result to its destination (file or stdout).
pub fn write_output(result: &ConversionResult, source: &HtmlSource, args: &Args) -> Result<()> {
    let content = format_content(result);

    if args.stdout || args.dry_run {
        if args.dry_run {
            println!("[dry-run] Would write {} bytes", content.len());
            if let Some(ref path) = derive_output_path(source, args) {
                println!("[dry-run] Output: {}", path.display());
            } else {
                println!("[dry-run] Output: stdout");
            }
        } else {
            print!("{content}");
        }
        return Ok(());
    }

    let output_path = resolve_output_path(source, args)?;

    // Create parent directories if needed
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {}", parent.display()))?;
    }

    std::fs::write(&output_path, &content)
        .with_context(|| format!("Failed to write to {}", output_path.display()))?;

    println!("Wrote {} bytes to {}", content.len(), output_path.display());

    Ok(())
}

/// Build the final content string, optionally with YAML frontmatter.
fn format_content(result: &ConversionResult) -> String {
    let mut output = String::new();

    if let Some(ref frontmatter) = result.frontmatter {
        if let Ok(yaml) = serde_yaml::to_string(frontmatter) {
            output.push_str("---\n");
            output.push_str(&yaml);
            output.push_str("---\n\n");
        }
    }

    output.push_str(result.markdown.trim());
    output.push('\n');

    output
}

/// Resolve the output path: use explicit -o, or auto-derive from source.
fn resolve_output_path(source: &HtmlSource, args: &Args) -> Result<PathBuf> {
    if let Some(ref explicit) = args.output {
        return Ok(explicit.clone());
    }

    derive_output_path(source, args).ok_or_else(|| {
        anyhow::anyhow!(
            "Cannot auto-derive output filename. Specify -o <path> or use --stdout."
        )
    })
}

/// Try to derive an output filename from the source.
fn derive_output_path(source: &HtmlSource, args: &Args) -> Option<PathBuf> {
    // If metadata was extracted, try using the title
    if let Some(ref path) = args.output {
        return Some(path.clone());
    }

    // Derive from source type
    let stem = match source {
        HtmlSource::Url { url, .. } => {
            // Extract the last path segment from URL
            let parsed = url::Url::parse(url).ok()?;
            let path_segments: Vec<&str> = parsed.path_segments()?.collect();
            let last = path_segments.last().filter(|s| !s.is_empty())?;

            // Remove .html, .htm extension if present
            let stem = Path::new(last).file_stem()?.to_str()?;
            stem.to_string()
        }
        HtmlSource::File { path, .. } => {
            let stem = Path::new(path).file_stem()?.to_str()?;
            stem.to_string()
        }
        HtmlSource::Stdin { .. } => {
            // Can't derive from stdin; user must provide -o
            return None;
        }
    };

    let format_ext = match args.format.as_str() {
        "djot" => "djot",
        _ => "md",
    };

    Some(PathBuf::from(format!("{stem}.{format_ext}")))
}

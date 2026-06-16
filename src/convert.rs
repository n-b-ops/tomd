use anyhow::{Context, Result};
use html_to_markdown_rs::{
    convert, ConversionOptions, HeadingStyle, HtmlMetadata, OutputFormat,
    PreprocessingOptions, PreprocessingPreset,
};
use regex::Regex;

use crate::config::Args;

/// Conversion result with optional metadata for frontmatter.
pub struct ConversionResult {
    pub markdown: String,
    pub frontmatter: Option<serde_yaml::Value>,
}

/// Convert HTML to Markdown using kreuzberg, applying CLI options.
///
/// Pre-processes the HTML to remove excluded elements (by tag name),
/// then passes the result to kreuzberg for conversion.
pub fn convert_html(html: &str, args: &Args) -> Result<ConversionResult> {
    let html = remove_excluded_elements(html, &args.exclude);
    let options = build_options(args);

    let result = convert(&html, Some(options))
        .context("HTML to Markdown conversion failed")?;

    let frontmatter = if args.metadata {
        Some(build_frontmatter(&result.metadata))
    } else {
        None
    };

    Ok(ConversionResult {
        markdown: result.content.unwrap_or_default(),
        frontmatter,
    })
}

/// Build kreuzberg ConversionOptions from CLI args.
fn build_options(args: &Args) -> ConversionOptions {
    let heading_style = match args.format.as_str() {
        "atx" | "markdown" => HeadingStyle::Atx,
        "atxclosed" => HeadingStyle::AtxClosed,
        _ => HeadingStyle::Underlined,
    };

    let output_format = match args.format.as_str() {
        "djot" => OutputFormat::Djot,
        "plain" => OutputFormat::Plain,
        _ => OutputFormat::Markdown,
    };

    let preprocessing = if let Some(ref preset) = args.preprocess {
        PreprocessingOptions {
            enabled: true,
            preset: match preset.as_str() {
                "minimal" => PreprocessingPreset::Minimal,
                "aggressive" => PreprocessingPreset::Aggressive,
                _ => PreprocessingPreset::Standard,
            },
            ..PreprocessingOptions::default()
        }
    } else {
        PreprocessingOptions::default()
    };

    ConversionOptions {
        heading_style,
        output_format,
        wrap: args.wrap,
        preprocessing,
        extract_metadata: args.metadata,
        ..ConversionOptions::default()
    }
}

/// Remove entire HTML elements (tag + content) by tag name using regex.
/// Applied before kreuzberg conversion for elements that should be excluded entirely.
fn remove_excluded_elements(html: &str, exclude_tags: &[String]) -> String {
    let tags: Vec<String> = exclude_tags
        .iter()
        .flat_map(|s| s.split(','))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if tags.is_empty() {
        return html.to_string();
    }

    // Build a single regex matching any of the excluded tags
    let pattern = tags
        .iter()
        .map(|tag| regex::escape(tag))
        .collect::<Vec<_>>()
        .join("|");

    // Match <tag ...> ... </tag> (non-greedy, handles simple nesting poorly but
    // works well for common cases like nav, footer, script, form, etc.)
    let re_str = format!(r"<\s*(?:{pattern})(?:\s[^>]*)?>.*?<\s*/\s*(?:{pattern})\s*>", pattern = pattern);
    let re = match Regex::new(&re_str) {
        Ok(r) => r,
        Err(_) => return html.to_string(),
    };

    re.replace_all(html, "").to_string()
}

/// Build a YAML frontmatter value from HtmlMetadata.
fn build_frontmatter(metadata: &HtmlMetadata) -> serde_yaml::Value {
    let mut map = serde_yaml::Mapping::new();

    if let Some(ref title) = metadata.document.title {
        map.insert(
            serde_yaml::Value::String("title".to_string()),
            serde_yaml::Value::String(title.clone()),
        );
    }

    if let Some(ref description) = metadata.document.description {
        map.insert(
            serde_yaml::Value::String("description".to_string()),
            serde_yaml::Value::String(description.clone()),
        );
    }

    if let Some(ref author) = metadata.document.author {
        map.insert(
            serde_yaml::Value::String("author".to_string()),
            serde_yaml::Value::String(author.clone()),
        );
    }

    if let Some(ref language) = metadata.document.language {
        map.insert(
            serde_yaml::Value::String("language".to_string()),
            serde_yaml::Value::String(language.clone()),
        );
    }

    // Add Open Graph metadata
    if !metadata.document.open_graph.is_empty() {
        let og_map: serde_yaml::Mapping = metadata
            .document
            .open_graph
            .iter()
            .map(|(k, v)| {
                (
                    serde_yaml::Value::String(k.clone()),
                    serde_yaml::Value::String(v.clone()),
                )
            })
            .collect();
        map.insert(
            serde_yaml::Value::String("og".to_string()),
            serde_yaml::Value::Mapping(og_map),
        );
    }

    // Add link count
    if !metadata.links.is_empty() {
        map.insert(
            serde_yaml::Value::String("links".to_string()),
            serde_yaml::Value::Number(metadata.links.len().into()),
        );
    }

    serde_yaml::Value::Mapping(map)
}

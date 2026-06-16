use anyhow::{Context, Result};
use std::io::Read;
use std::path::Path;

/// Resolved HTML source: where the raw HTML came from and how to name the output.
pub enum HtmlSource {
    /// HTML content was fetched from this URL.
    Url {
        content: String,
        url: String,
    },
    /// HTML content was read from a local file at this path.
    File {
        content: String,
        path: String,
    },
    /// HTML content was read from stdin.
    Stdin {
        content: String,
    },
}

impl HtmlSource {
    /// Get the raw HTML content regardless of source.
    pub fn content(&self) -> &str {
        match self {
            Self::Url { content, .. } => content,
            Self::File { content, .. } => content,
            Self::Stdin { content } => content,
        }
    }
}

/// Resolve a resource string into HTML content by auto-detecting its type.
///
/// Detection priority:
/// 1. `-` → stdin
/// 2. `http://...` or `https://...` → URL fetch
/// 3. Existing file path → local file read
/// 4. Fallback: error with hint; use `--type` to override
pub fn resolve(resource: &str, timeout_secs: u64, user_agent: Option<&str>, type_override: Option<&str>) -> Result<HtmlSource> {
    // Type override takes precedence
    if let Some(forced) = type_override {
        return match forced {
            "stdin" => read_stdin(),
            "url" => fetch_url(resource, timeout_secs, user_agent),
            "file" => read_file(resource),
            other => Err(anyhow::anyhow!("Unknown --type '{other}'. Valid values: url, file, stdin")),
        };
    }

    // Auto-detection
    if resource == "-" {
        return read_stdin();
    }

    if resource.starts_with("http://") || resource.starts_with("https://") {
        return fetch_url(resource, timeout_secs, user_agent);
    }

    if Path::new(resource).exists() {
        return read_file(resource);
    }

    Err(anyhow::anyhow!(
        "Cannot determine resource type for '{resource}'. \
         Make sure it starts with http:// or https://, is an existing file path, or is '-' for stdin. \
         Use --type url|file|stdin to override."
    ))
}

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

fn fetch_url(url: &str, timeout_secs: u64, user_agent: Option<&str>) -> Result<HtmlSource> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::ACCEPT,
        "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"
            .parse()
            .unwrap(),
    );
    headers.insert(
        reqwest::header::ACCEPT_LANGUAGE,
        "en-US,en;q=0.9".parse().unwrap(),
    );

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .connect_timeout(std::time::Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::limited(10))
        .user_agent(user_agent.unwrap_or(DEFAULT_USER_AGENT))
        .default_headers(headers)
        .build()
        .context("Failed to build HTTP client")?;

    let response = client
        .get(url)
        .send()
        .with_context(|| format!("Failed to fetch {url}"))?;

    let status = response.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {status} when fetching {url}");
    }

    let content = response
        .text()
        .context("Failed to read response body")?;

    Ok(HtmlSource::Url {
        content,
        url: url.to_string(),
    })
}

fn read_file(path: &str) -> Result<HtmlSource> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read file '{path}'"))?;

    Ok(HtmlSource::File {
        content,
        path: path.to_string(),
    })
}

fn read_stdin() -> Result<HtmlSource> {
    let mut content = String::new();
    std::io::stdin()
        .read_to_string(&mut content)
        .context("Failed to read from stdin")?;

    Ok(HtmlSource::Stdin { content })
}

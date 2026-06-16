mod config;
mod convert;
mod output;
mod resolve;

use anyhow::Result;
use clap::Parser;
use std::time::Instant;

use crate::config::Args;
use crate::output::write_output;

fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging if verbose
    if args.verbose {
        tracing_subscriber::fmt()
            .with_env_filter("tomd=debug")
            .init();
    }

    let start = Instant::now();

    // 1. Resolve the resource (URL fetch, file read, or stdin)
    let source = resolve::resolve(
        &args.resource,
        args.timeout,
        args.user_agent.as_deref(),
        args.r#type.as_deref(),
    )?;

    if args.verbose {
        let elapsed = start.elapsed();
        let content_len = source.content().len();
        match &source {
            resolve::HtmlSource::Url { url, .. } => {
                tracing::info!("Fetched {content_len} bytes from {url} in {elapsed:?}");
            }
            resolve::HtmlSource::File { path, .. } => {
                tracing::info!("Read {content_len} bytes from {path} in {elapsed:?}");
            }
            resolve::HtmlSource::Stdin { .. } => {
                tracing::info!("Read {content_len} bytes from stdin in {elapsed:?}");
            }
        }
    }

    // 2. Convert HTML to Markdown
    let convert_start = Instant::now();
    let result = convert::convert_html(source.content(), &args)?;
    if args.verbose {
        let elapsed = convert_start.elapsed();
        let md_len = result.markdown.len();
        tracing::info!("Conversion produced {md_len} bytes of markdown in {elapsed:?}");
        if let Some(ref fm) = result.frontmatter {
            tracing::info!("Metadata extracted: {fm:#?}");
        }
    }

    // 3. Write output (file or stdout)
    write_output(&result, &source, &args)?;

    if args.verbose {
        let total = start.elapsed();
        tracing::info!("Total: {total:?}");
    }

    Ok(())
}

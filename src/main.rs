mod api;
mod cache;
mod cli;
mod config;
mod error;
mod model;
mod output;

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cli, Commands};
use config::AppConfig;
use std::time::SystemTime;

use crate::api::NcbiClient;
use crate::cache::Cache;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("pubmed_cli=warn")),
        )
        .with_target(false)
        .init();

    let config = AppConfig::load(cli.email, cli.api_key, cli.no_cache, cli.json);

    ctrlc::set_handler(|| {
        eprintln!("\nInterrupted.");
        std::process::exit(130);
    })
    .context("Failed to set Ctrl+C handler")?;

    let client = NcbiClient::new(config.email.clone(), config.api_key.clone());

    match cli.command {
        Commands::Search {
            query,
            limit,
            sort,
            human_only,
            reviews_only,
            rct_only,
            since,
            include_abstract,
        } => {
            cmd_search(
                &config,
                &client,
                &query,
                limit,
                sort,
                human_only,
                reviews_only,
                rct_only,
                since,
                include_abstract,
            )
            .await?;
        }
        Commands::Article {
            pmid,
            section,
            cite,
        } => {
            cmd_article(&config, &client, &pmid, section, cite).await?;
        }
        Commands::Cite {
            query,
            limit,
            format,
            human_only,
            rct_only,
        } => {
            cmd_cite(
                &config, &client, &query, limit, format, human_only, rct_only,
            )
            .await?;
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn cmd_search(
    config: &AppConfig,
    client: &NcbiClient,
    query: &str,
    limit: usize,
    sort: cli::SortOrder,
    human_only: bool,
    reviews_only: bool,
    rct_only: bool,
    since: Option<u16>,
    include_abstract: bool,
) -> Result<()> {
    if query.trim().is_empty() {
        anyhow::bail!("Search query cannot be empty");
    }
    if limit == 0 || limit > 100 {
        anyhow::bail!("Limit must be between 1 and 100");
    }

    if sort == cli::SortOrder::Cited {
        eprintln!("Note: NCBI does not support citation-count sorting. Using relevance.");
    }

    let search_params = api::esearch::SearchParams {
        query: query.to_string(),
        max_results: limit,
        sort: sort.as_api_param().to_string(),
        human_only,
        reviews_only,
        rct_only,
        since,
    };

    let cache = Cache::new(config.cache_dir.clone(), config.no_cache);
    let cache_key = Cache::search_cache_key(query, &search_params.filters_key());

    // Check cache
    if !include_abstract {
        if let Some(hit) = cache.get_search::<model::SearchResult>(&cache_key) {
            let result = hit.data;
            if config.json_output {
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else {
                print!("{}", output::format_search_results(&result, false));
                println!("*Data from: {}*", output::format_cached_at(hit.cached_at));
            }
            return Ok(());
        }
    }

    eprintln!("Searching PubMed...");
    let (pmids, total_count) = client.esearch(&search_params).await?;

    if pmids.is_empty() {
        println!("No results found for: {}", query);
        return Ok(());
    }

    if include_abstract {
        // Use efetch for full details with abstracts
        eprintln!("Fetching {} articles...", pmids.len());
        let details = client.efetch(&pmids).await?;

        let search_result = model::SearchResult {
            query: query.to_string(),
            total_count,
            pmids: pmids.clone(),
            articles: details
                .iter()
                .map(|d| model::ArticleSummary {
                    pmid: d.pmid.clone(),
                    title: d.title.clone(),
                    authors: d.authors.clone(),
                    journal: d.journal.clone(),
                    year: d.year.clone(),
                    doi: d.doi.clone(),
                    article_types: d.article_types.clone(),
                })
                .collect(),
        };

        if config.json_output {
            println!("{}", serde_json::to_string_pretty(&details)?);
        } else {
            print!(
                "{}",
                output::format_search_with_abstracts(&search_result, &details)
            );
            println!(
                "*Data from: {}*",
                output::format_cached_at(SystemTime::now())
            );
        }
    } else {
        // Use esummary for lightweight listing
        eprintln!("Fetching {} summaries...", pmids.len());
        let articles = client.esummary(&pmids).await?;

        let search_result = model::SearchResult {
            query: query.to_string(),
            total_count,
            pmids: pmids.clone(),
            articles,
        };

        if let Err(e) = cache.set_search(&cache_key, &search_result) {
            tracing::debug!("Failed to cache search results: {}", e);
        }

        if config.json_output {
            println!("{}", serde_json::to_string_pretty(&search_result)?);
        } else {
            print!("{}", output::format_search_results(&search_result, false));
            println!(
                "*Data from: {}*",
                output::format_cached_at(SystemTime::now())
            );
        }
    }

    Ok(())
}

async fn cmd_article(
    config: &AppConfig,
    client: &NcbiClient,
    pmids: &[String],
    section: Option<cli::ArticleSection>,
    cite: Option<cli::CiteFormat>,
) -> Result<()> {
    if pmids.is_empty() {
        anyhow::bail!("At least one PMID is required");
    }

    // Validate PMIDs
    for pmid in pmids {
        if !pmid.chars().all(|c| c.is_ascii_digit()) {
            anyhow::bail!("Invalid PMID: {}. PMIDs must be numeric.", pmid);
        }
    }

    let cache = Cache::new(config.cache_dir.clone(), config.no_cache);

    // Try to get all articles from cache
    let mut articles: Vec<model::ArticleDetail> = Vec::new();
    let mut missing_pmids: Vec<String> = Vec::new();

    for pmid in pmids {
        if let Some(hit) = cache.get_article::<model::ArticleDetail>(pmid) {
            articles.push(hit.data);
        } else {
            missing_pmids.push(pmid.clone());
        }
    }

    // Fetch missing articles
    if !missing_pmids.is_empty() {
        eprintln!("Fetching {} article(s)...", missing_pmids.len());
        let fetched = client.efetch(&missing_pmids).await?;

        // Check for PMIDs not found
        for pmid in &missing_pmids {
            if !fetched.iter().any(|a| a.pmid == *pmid) {
                anyhow::bail!("PMID {} not found", pmid);
            }
        }

        for article in &fetched {
            if let Err(e) = cache.set_article(&article.pmid, article) {
                tracing::debug!("Failed to cache article {}: {}", article.pmid, e);
            }
        }

        articles.extend(fetched);
    }

    // Sort articles to match input order
    let ordered: Vec<&model::ArticleDetail> = pmids
        .iter()
        .filter_map(|p| articles.iter().find(|a| a.pmid == *p))
        .collect();

    if config.json_output {
        println!("{}", serde_json::to_string_pretty(&ordered)?);
        return Ok(());
    }

    // Citation mode
    if let Some(format) = cite {
        for article in &ordered {
            print!("{}", output::format_citation(article, format));
        }
        return Ok(());
    }

    // Full detail mode
    for (i, article) in ordered.iter().enumerate() {
        print!("{}", output::format_article_detail(article, section));
        if i < ordered.len() - 1 {
            println!("---\n");
        }
    }

    println!(
        "*Data from: {}*",
        output::format_cached_at(SystemTime::now())
    );

    Ok(())
}

async fn cmd_cite(
    config: &AppConfig,
    client: &NcbiClient,
    query: &str,
    limit: usize,
    format: cli::CiteFormat,
    human_only: bool,
    rct_only: bool,
) -> Result<()> {
    if query.trim().is_empty() {
        anyhow::bail!("Search query cannot be empty");
    }

    let search_params = api::esearch::SearchParams {
        query: query.to_string(),
        max_results: limit,
        sort: "relevance".to_string(),
        human_only,
        reviews_only: false,
        rct_only,
        since: None,
    };

    eprintln!("Searching PubMed...");
    let (pmids, _total) = client.esearch(&search_params).await?;

    if pmids.is_empty() {
        println!("No results found for: {}", query);
        return Ok(());
    }

    eprintln!("Fetching {} article(s)...", pmids.len());
    let articles = client.efetch(&pmids).await?;

    if config.json_output {
        println!("{}", serde_json::to_string_pretty(&articles)?);
    } else {
        print!("{}", output::format_cite_list(&articles, format));
    }

    Ok(())
}

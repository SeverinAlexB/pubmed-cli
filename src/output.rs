use crate::cli::{ArticleSection, CiteFormat};
use crate::model::{ArticleDetail, ArticleSummary, Author, SearchResult};
use std::time::SystemTime;

pub fn format_search_results(result: &SearchResult, include_abstract: bool) -> String {
    let mut out = String::new();

    out.push_str(&format!(
        "## PubMed: \"{}\" ({} results, showing {})\n\n",
        result.query,
        format_number(result.total_count),
        result.articles.len()
    ));

    for (i, article) in result.articles.iter().enumerate() {
        out.push_str(&format!("{}. **{}**\n", i + 1, article.title));

        let author_str = format_author_list(&article.authors, 3);
        let journal = &article.journal;
        let year = article.year.as_deref().unwrap_or("n.d.");
        out.push_str(&format!("   {} — *{}* ({})\n", author_str, journal, year));

        let pmid_link = format_pmid_link(&article.pmid);
        out.push_str(&format!("   PMID: {}", pmid_link));
        if let Some(ref doi) = article.doi {
            out.push_str(&format!(" | DOI: {}", format_doi_link(doi)));
        }
        out.push('\n');

        if !article.article_types.is_empty() {
            let primary_type = simplify_article_type(&article.article_types);
            out.push_str(&format!("   Type: {}\n", primary_type));
        }

        // If we have abstract data from efetch
        if include_abstract {
            if let Some(detail) = as_detail_stub(article) {
                if let Some(ref abs) = detail.abstract_text {
                    out.push_str(&format!("\n   {}\n", abs));
                }
            }
        }

        out.push('\n');
    }

    out
}

/// Format search results with abstracts (from efetch data).
pub fn format_search_with_abstracts(result: &SearchResult, details: &[ArticleDetail]) -> String {
    let mut out = String::new();

    out.push_str(&format!(
        "## PubMed: \"{}\" ({} results, showing {})\n\n",
        result.query,
        format_number(result.total_count),
        details.len()
    ));

    for (i, article) in details.iter().enumerate() {
        out.push_str(&format!("{}. **{}**\n", i + 1, article.title));

        let author_str = format_author_list(&article.authors, 3);
        let journal = &article.journal;
        let year = article.year.as_deref().unwrap_or("n.d.");
        out.push_str(&format!("   {} — *{}* ({})\n", author_str, journal, year));

        let pmid_link = format_pmid_link(&article.pmid);
        out.push_str(&format!("   PMID: {}", pmid_link));
        if let Some(ref doi) = article.doi {
            out.push_str(&format!(" | DOI: {}", format_doi_link(doi)));
        }
        out.push('\n');

        if !article.article_types.is_empty() {
            let primary_type = simplify_article_type(&article.article_types);
            out.push_str(&format!("   Type: {}\n", primary_type));
        }

        if let Some(ref abs) = article.abstract_text {
            out.push('\n');
            // Indent abstract lines
            for line in abs.lines() {
                out.push_str(&format!("   {}\n", line));
            }
        }

        out.push('\n');
    }

    out
}

pub fn format_article_detail(article: &ArticleDetail, section: Option<ArticleSection>) -> String {
    let mut out = String::new();

    let sections: &[ArticleSection] = match section {
        Some(s) => &[s],
        None => ArticleSection::ALL,
    };

    if section.is_none() {
        out.push_str(&format!("# {}\n\n", article.title));
    }

    for sec in sections {
        match sec {
            ArticleSection::Overview => format_overview(article, &mut out),
            ArticleSection::Abstract => format_abstract(article, &mut out),
            ArticleSection::Authors => format_authors(article, &mut out),
            ArticleSection::Mesh => format_mesh(article, &mut out),
            ArticleSection::Refs => {} // Not available from efetch
        }
    }

    if out.is_empty() {
        if let Some(sec) = section {
            out.push_str(&format!(
                "No {} data available for this article.\n",
                sec.label()
            ));
        }
    }

    out
}

fn format_overview(article: &ArticleDetail, out: &mut String) {
    out.push_str(&format!("**PMID:** {}\n", format_pmid_link(&article.pmid)));
    if let Some(ref doi) = article.doi {
        out.push_str(&format!("**DOI:** {}\n", format_doi_link(doi)));
    }
    out.push_str(&format!("**Journal:** {}\n", article.journal));
    if let Some(ref date) = article.pub_date {
        out.push_str(&format!("**Published:** {}\n", date));
    } else if let Some(ref year) = article.year {
        out.push_str(&format!("**Published:** {}\n", year));
    }
    if !article.article_types.is_empty() {
        let primary_type = simplify_article_type(&article.article_types);
        out.push_str(&format!("**Type:** {}\n", primary_type));
    }
    out.push('\n');
}

fn format_abstract(article: &ArticleDetail, out: &mut String) {
    if let Some(ref abs) = article.abstract_text {
        out.push_str("## Abstract\n");
        out.push_str(abs);
        out.push_str("\n\n");
    }
}

fn format_authors(article: &ArticleDetail, out: &mut String) {
    if article.authors.is_empty() {
        return;
    }
    out.push_str("## Authors\n");
    let author_str = format_author_list(&article.authors, usize::MAX);
    out.push_str(&author_str);
    out.push('\n');

    // Show affiliations
    let mut seen_affiliations = Vec::new();
    for author in &article.authors {
        if let Some(ref aff) = author.affiliation {
            if !seen_affiliations.contains(aff) {
                seen_affiliations.push(aff.clone());
            }
        }
    }
    if !seen_affiliations.is_empty() {
        for aff in &seen_affiliations {
            out.push_str(&format!("- {}\n", aff));
        }
    }
    out.push('\n');
}

fn format_mesh(article: &ArticleDetail, out: &mut String) {
    if article.mesh_terms.is_empty() {
        return;
    }
    out.push_str("## MeSH Terms\n");
    out.push_str(&article.mesh_terms.join(", "));
    out.push_str("\n\n");
}

pub fn format_citation(article: &ArticleDetail, format: CiteFormat) -> String {
    match format {
        CiteFormat::Markdown => format_citation_markdown(article),
        CiteFormat::Apa => format_citation_apa(article),
        CiteFormat::Bibtex => format_citation_bibtex(article),
    }
}

fn format_citation_markdown(article: &ArticleDetail) -> String {
    let authors = format_author_list_cite(&article.authors);
    let year = article.year.as_deref().unwrap_or("n.d.");
    let pmid_link = format_pmid_link(&article.pmid);
    let title = strip_trailing_period(&article.title);
    let sep = if authors.ends_with('.') { " " } else { ". " };

    format!(
        "{}{}{}. *{}*. {}. PMID: {}\n",
        authors, sep, title, article.journal, year, pmid_link
    )
}

fn format_citation_apa(article: &ArticleDetail) -> String {
    let authors = format_author_list_apa(&article.authors);
    let year = article.year.as_deref().unwrap_or("n.d.");
    let title = strip_trailing_period(&article.title);
    let doi_str = article
        .doi
        .as_ref()
        .map(|d| format!(" https://doi.org/{}", d))
        .unwrap_or_default();

    format!(
        "{} ({}). {}. *{}*.{}\n",
        authors, year, title, article.journal, doi_str
    )
}

fn format_citation_bibtex(article: &ArticleDetail) -> String {
    let first_author = article
        .authors
        .first()
        .map(|a| a.last_name.to_lowercase())
        .unwrap_or_else(|| "unknown".to_string());
    let year = article.year.as_deref().unwrap_or("0000");
    let key = format!("{}{}", first_author, year);

    let authors_bibtex: Vec<String> = article
        .authors
        .iter()
        .map(|a| match &a.fore_name {
            Some(f) => format!("{}, {}", a.last_name, f),
            None => a.last_name.clone(),
        })
        .collect();

    let title = strip_trailing_period(&article.title);

    let mut bib = format!("@article{{{},\n", key);
    bib.push_str(&format!(
        "  author = {{{}}},\n",
        authors_bibtex.join(" and ")
    ));
    bib.push_str(&format!("  title = {{{}}},\n", title));
    bib.push_str(&format!("  journal = {{{}}},\n", article.journal));
    bib.push_str(&format!("  year = {{{}}},\n", year));
    bib.push_str(&format!("  pmid = {{{}}},\n", article.pmid));
    if let Some(ref doi) = article.doi {
        bib.push_str(&format!("  doi = {{{}}},\n", doi));
    }
    bib.push_str("}\n");
    bib
}

pub fn format_cite_list(articles: &[ArticleDetail], format: CiteFormat) -> String {
    let mut out = String::new();
    for (i, article) in articles.iter().enumerate() {
        match format {
            CiteFormat::Markdown => {
                let authors = format_author_list_cite(&article.authors);
                let year = article.year.as_deref().unwrap_or("n.d.");
                let pmid_link = format_pmid_link(&article.pmid);
                let title = strip_trailing_period(&article.title);
                let sep = if authors.ends_with('.') { " " } else { ". " };
                out.push_str(&format!(
                    "{}. {}{}{}. *{}*. {}. PMID: {}\n",
                    i + 1,
                    authors,
                    sep,
                    title,
                    article.journal,
                    year,
                    pmid_link
                ));
            }
            CiteFormat::Apa => {
                out.push_str(&format_citation_apa(article));
            }
            CiteFormat::Bibtex => {
                out.push_str(&format_citation_bibtex(article));
                out.push('\n');
            }
        }
    }
    out
}

// Helper functions

fn format_author_list(authors: &[Author], max: usize) -> String {
    if authors.is_empty() {
        return String::new();
    }
    let display: Vec<String> = authors.iter().take(max).map(|a| a.display_name()).collect();
    if authors.len() > max {
        format!("{} et al.", display.join(", "))
    } else {
        display.join(", ")
    }
}

fn format_author_list_cite(authors: &[Author]) -> String {
    if authors.is_empty() {
        return String::new();
    }
    if authors.len() == 1 {
        return authors[0].display_name();
    }
    if authors.len() <= 3 {
        let names: Vec<String> = authors.iter().map(|a| a.display_name()).collect();
        return names.join(", ");
    }
    format!("{} et al.", authors[0].display_name())
}

fn format_author_list_apa(authors: &[Author]) -> String {
    if authors.is_empty() {
        return String::new();
    }
    let names: Vec<String> = authors
        .iter()
        .take(20)
        .map(|a| {
            let initials = a
                .fore_name
                .as_ref()
                .map(|f| {
                    f.split_whitespace()
                        .filter_map(|w| w.chars().next())
                        .map(|c| format!("{}.", c))
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            format!("{}, {}", a.last_name, initials)
        })
        .collect();

    if authors.len() > 20 {
        let mut s = names[..19].join(", ");
        s.push_str(", ... ");
        s.push_str(names.last().unwrap());
        s
    } else if names.len() > 1 {
        let (init, last) = names.split_at(names.len() - 1);
        format!("{}, & {}", init.join(", "), last[0])
    } else {
        names[0].clone()
    }
}

fn strip_trailing_period(s: &str) -> &str {
    s.strip_suffix('.').unwrap_or(s)
}

fn format_pmid_link(pmid: &str) -> String {
    format!("[{}](https://pubmed.ncbi.nlm.nih.gov/{}/)", pmid, pmid)
}

fn format_doi_link(doi: &str) -> String {
    format!("[{}](https://doi.org/{})", doi, doi)
}

fn simplify_article_type(types: &[String]) -> String {
    // Return the most informative type
    let priority = [
        "Randomized Controlled Trial",
        "Clinical Trial",
        "Meta-Analysis",
        "Systematic Review",
        "Review",
        "Case Reports",
        "Comparative Study",
        "Observational Study",
    ];
    for p in &priority {
        if types.iter().any(|t| t == p) {
            return p.to_string();
        }
    }
    types
        .iter()
        .find(|t| *t != "Journal Article")
        .cloned()
        .unwrap_or_else(|| {
            types
                .first()
                .cloned()
                .unwrap_or_else(|| "Journal Article".to_string())
        })
}

pub fn format_cached_at(cached_at: SystemTime) -> String {
    let duration = cached_at
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs() as i64;

    let days = secs / 86400;
    let remaining = secs % 86400;
    let hours = remaining / 3600;
    let minutes = (remaining % 3600) / 60;

    let mut y = 1970i64;
    let mut d = days;
    loop {
        let days_in_year = if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
            366
        } else {
            365
        };
        if d < days_in_year {
            break;
        }
        d -= days_in_year;
        y += 1;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let month_days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut m = 0usize;
    for (i, &md) in month_days.iter().enumerate() {
        if d < md {
            m = i;
            break;
        }
        d -= md;
    }

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02} UTC",
        y,
        m + 1,
        d + 1,
        hours,
        minutes
    )
}

fn format_number(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(ch);
    }
    result.chars().rev().collect()
}

/// Stub to check if we have abstract data in a summary context.
/// In practice, abstracts come from efetch, not esummary.
fn as_detail_stub(_article: &ArticleSummary) -> Option<ArticleDetail> {
    None
}

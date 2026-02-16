use crate::api::{NcbiClient, BASE_URL};
use crate::error::PubmedError;
use crate::model::{ArticleSummary, Author};

impl NcbiClient {
    /// Fetch lightweight summaries for the given PMIDs (no abstract).
    pub async fn esummary(&self, pmids: &[String]) -> Result<Vec<ArticleSummary>, PubmedError> {
        if pmids.is_empty() {
            return Ok(Vec::new());
        }

        let url = format!("{}/esummary.fcgi", BASE_URL);
        let ids = pmids.join(",");

        let mut params = self.base_params();
        params.push(("db", "pubmed".to_string()));
        params.push(("id", ids));
        params.push(("retmode", "json".to_string()));
        params.push(("version", "2.0".to_string()));

        let body = self.get_with_retry(&url, &params).await?;
        parse_esummary_json(&body, pmids)
    }
}

fn parse_esummary_json(
    json_str: &str,
    pmids: &[String],
) -> Result<Vec<ArticleSummary>, PubmedError> {
    let root: serde_json::Value = serde_json::from_str(json_str)
        .map_err(|e| PubmedError::Api(format!("Failed to parse esummary JSON: {}", e)))?;

    let result = root
        .get("result")
        .ok_or_else(|| PubmedError::Api("Missing 'result' in esummary response".into()))?;

    let mut articles = Vec::new();

    for pmid in pmids {
        let doc = match result.get(pmid) {
            Some(d) => d,
            None => continue,
        };

        // Check for error
        if doc.get("error").is_some() {
            continue;
        }

        let title = doc["title"].as_str().unwrap_or("").to_string();

        let journal = doc["fulljournalname"]
            .as_str()
            .or_else(|| doc["source"].as_str())
            .unwrap_or("")
            .to_string();

        // Parse authors
        let authors = match doc["authors"].as_array() {
            Some(arr) => arr
                .iter()
                .filter_map(|a| {
                    let name = a["name"].as_str()?;
                    let parts: Vec<&str> = name.splitn(2, ' ').collect();
                    Some(Author {
                        last_name: parts.first().unwrap_or(&"").to_string(),
                        fore_name: parts.get(1).map(|s| s.to_string()),
                        affiliation: None,
                    })
                })
                .collect(),
            None => Vec::new(),
        };

        // Parse year from pubdate or sortpubdate
        let pub_date_str = doc["pubdate"]
            .as_str()
            .or_else(|| doc["sortpubdate"].as_str())
            .unwrap_or("");
        let year = pub_date_str
            .split_whitespace()
            .next()
            .and_then(|s| s.split('/').next())
            .map(|s| s.to_string());

        // DOI from articleids
        let doi = doc["elocationid"]
            .as_str()
            .and_then(|s| s.strip_prefix("doi: "))
            .map(|s| s.to_string())
            .or_else(|| {
                doc["articleids"].as_array().and_then(|ids| {
                    ids.iter().find_map(|id| {
                        if id["idtype"].as_str() == Some("doi") {
                            id["value"].as_str().map(|s| s.to_string())
                        } else {
                            None
                        }
                    })
                })
            });

        // Article types from pubtype
        let article_types = match doc["pubtype"].as_array() {
            Some(arr) => arr
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect(),
            None => Vec::new(),
        };

        articles.push(ArticleSummary {
            pmid: pmid.clone(),
            title,
            authors,
            journal,
            year,
            doi,
            article_types,
        });
    }

    Ok(articles)
}

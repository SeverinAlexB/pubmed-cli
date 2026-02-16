use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Author {
    pub last_name: String,
    pub fore_name: Option<String>,
    pub affiliation: Option<String>,
}

impl Author {
    pub fn display_name(&self) -> String {
        match &self.fore_name {
            Some(fore) => {
                let initials: String = fore
                    .split_whitespace()
                    .filter_map(|w| w.chars().next())
                    .map(|c| format!("{}", c))
                    .collect();
                format!("{} {}", self.last_name, initials)
            }
            None => self.last_name.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleSummary {
    pub pmid: String,
    pub title: String,
    pub authors: Vec<Author>,
    pub journal: String,
    pub year: Option<String>,
    pub doi: Option<String>,
    pub article_types: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleDetail {
    pub pmid: String,
    pub title: String,
    pub authors: Vec<Author>,
    pub journal: String,
    pub year: Option<String>,
    pub pub_date: Option<String>,
    pub doi: Option<String>,
    pub article_types: Vec<String>,
    pub abstract_text: Option<String>,
    pub mesh_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub query: String,
    pub total_count: u64,
    pub pmids: Vec<String>,
    pub articles: Vec<ArticleSummary>,
}

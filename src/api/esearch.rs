use crate::api::{NcbiClient, BASE_URL};
use crate::error::PubmedError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ESearchResponse {
    esearchresult: ESearchResult,
}

#[derive(Debug, Deserialize)]
struct ESearchResult {
    count: String,
    #[serde(default)]
    idlist: Vec<String>,
}

pub struct SearchParams {
    pub query: String,
    pub max_results: usize,
    pub sort: String,
    pub human_only: bool,
    pub reviews_only: bool,
    pub rct_only: bool,
    pub since: Option<u16>,
}

impl SearchParams {
    /// Build the full PubMed query with filters appended.
    pub fn build_query(&self) -> String {
        let mut q = self.query.clone();

        if self.human_only {
            q.push_str(" AND \"humans\"[MeSH]");
        }
        if self.reviews_only {
            q.push_str(" AND \"review\"[pt]");
        }
        if self.rct_only {
            q.push_str(" AND \"randomized controlled trial\"[pt]");
        }
        if let Some(year) = self.since {
            q.push_str(&format!(" AND {}:3000[dp]", year));
        }

        q
    }

    /// A string representing the active filters, for cache keying.
    pub fn filters_key(&self) -> String {
        let mut key = format!("n{}+{}", self.max_results, self.sort);
        if self.human_only {
            key.push_str("+human");
        }
        if self.reviews_only {
            key.push_str("+review");
        }
        if self.rct_only {
            key.push_str("+rct");
        }
        if let Some(year) = self.since {
            key.push_str(&format!("+since{}", year));
        }
        key
    }
}

impl NcbiClient {
    /// Search PubMed and return a list of PMIDs plus total result count.
    pub async fn esearch(&self, params: &SearchParams) -> Result<(Vec<String>, u64), PubmedError> {
        let url = format!("{}/esearch.fcgi", BASE_URL);
        let query = params.build_query();

        let mut req_params = self.base_params();
        req_params.push(("db", "pubmed".to_string()));
        req_params.push(("term", query));
        req_params.push(("retmax", params.max_results.to_string()));
        req_params.push(("sort", params.sort.clone()));
        req_params.push(("retmode", "json".to_string()));

        let body = self.get_with_retry(&url, &req_params).await?;

        let response: ESearchResponse = serde_json::from_str(&body)
            .map_err(|e| PubmedError::Api(format!("Failed to parse esearch response: {}", e)))?;

        let count = response.esearchresult.count.parse::<u64>().unwrap_or(0);

        Ok((response.esearchresult.idlist, count))
    }
}

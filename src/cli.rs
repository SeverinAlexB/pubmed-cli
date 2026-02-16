use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "pubmed-cli",
    version,
    about = "Query PubMed/NCBI biomedical literature from the command line"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// NCBI API key (increases rate limit to 10 req/sec)
    #[arg(long, global = true)]
    pub api_key: Option<String>,

    /// Contact email (required by NCBI policy)
    #[arg(long, global = true)]
    pub email: Option<String>,

    /// Bypass the local cache and fetch fresh data
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// Output raw JSON instead of Markdown
    #[arg(long, global = true)]
    pub json: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Search PubMed and return matching articles
    Search {
        /// Search query (e.g., "berberine antimicrobial e.coli")
        query: String,

        /// Max number of results (1-100)
        #[arg(long, default_value = "10")]
        limit: usize,

        /// Sort order
        #[arg(long, value_enum, default_value_t = SortOrder::Relevance)]
        sort: SortOrder,

        /// Filter to human studies only
        #[arg(long)]
        human_only: bool,

        /// Filter to review articles only
        #[arg(long)]
        reviews_only: bool,

        /// Filter to randomized controlled trials only
        #[arg(long)]
        rct_only: bool,

        /// Only articles from this year onward
        #[arg(long)]
        since: Option<u16>,

        /// Include abstracts in output (slower, uses efetch)
        #[arg(long = "abstract", alias = "include-abstract")]
        include_abstract: bool,
    },

    /// Fetch full details for one or more PMIDs
    Article {
        /// One or more PubMed IDs
        pmid: Vec<String>,

        /// Only show a specific section
        #[arg(long, value_enum)]
        section: Option<ArticleSection>,

        /// Output a formatted citation
        #[arg(long, value_enum)]
        cite: Option<CiteFormat>,
    },

    /// Search and return formatted citations for top results
    Cite {
        /// Search query
        query: String,

        /// Number of citations to return
        #[arg(long, default_value = "3")]
        limit: usize,

        /// Citation format
        #[arg(long, value_enum, default_value_t = CiteFormat::Markdown)]
        format: CiteFormat,

        /// Filter to human studies only
        #[arg(long)]
        human_only: bool,

        /// Filter to randomized controlled trials only
        #[arg(long)]
        rct_only: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortOrder {
    Relevance,
    Date,
    Cited,
}

impl SortOrder {
    pub fn as_api_param(self) -> &'static str {
        match self {
            SortOrder::Relevance => "relevance",
            SortOrder::Date => "pub_date",
            SortOrder::Cited => "relevance", // NCBI doesn't have a cited sort; we use relevance
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ArticleSection {
    Overview,
    Abstract,
    Authors,
    Mesh,
    Refs,
}

impl ArticleSection {
    pub const ALL: &[ArticleSection] = &[
        ArticleSection::Overview,
        ArticleSection::Abstract,
        ArticleSection::Authors,
        ArticleSection::Mesh,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ArticleSection::Overview => "overview",
            ArticleSection::Abstract => "abstract",
            ArticleSection::Authors => "authors",
            ArticleSection::Mesh => "MeSH terms",
            ArticleSection::Refs => "references",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CiteFormat {
    Markdown,
    Apa,
    Bibtex,
}

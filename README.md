# pubmed-cli

A Rust command-line tool for querying [PubMed/NCBI](https://pubmed.ncbi.nlm.nih.gov/) biomedical literature. Designed for both AI agents and humans — clean commands, Markdown output, free API with no signup required.

Uses the [NCBI E-utilities](https://www.ncbi.nlm.nih.gov/books/NBK25501/) API directly (no browser needed). Results are cached locally for fast repeat queries.

## Installation

```bash
curl -fsSL https://raw.githubusercontent.com/SeverinAlexB/pubmed-cli/master/install.sh | bash
```

This downloads the latest release binary for your platform and installs it to `/usr/local/bin`. Run the same command again to update.

### Build from source

Requires [Rust](https://www.rust-lang.org/tools/install) (1.70+).

```bash
git clone https://github.com/SeverinAlexB/pubmed-cli.git
cd pubmed-cli
cargo build --release
```

The binary will be at `target/release/pubmed-cli`.

## Usage

```
pubmed-cli <command> [options] [arguments]
```

### Search for articles

```bash
pubmed-cli search "berberine antimicrobial e.coli"
pubmed-cli search "magnesium glycinate bioavailability" --limit 20 --sort date
pubmed-cli search "cold exposure dopamine" --human-only --since 2020
pubmed-cli search "vitamin D immune function" --reviews-only --abstract
```

**Options:**

| Flag | Description | Default |
|---|---|---|
| `--limit <n>` | Max results (1-100) | `10` |
| `--sort <method>` | `relevance`, `date`, `cited` | `relevance` |
| `--human-only` | Filter to human studies only | — |
| `--reviews-only` | Filter to review articles | — |
| `--rct-only` | Filter to randomized controlled trials | — |
| `--since <year>` | Only articles from this year onward | — |
| `--abstract` | Include abstracts in output (slower) | — |

**Example output:**

```markdown
## PubMed: "berberine antimicrobial e.coli" (47,231 results, showing 10)

1. **Berberine: a potential antimicrobial agent**
   Li M, Zhang Y, Wang J — *Front Microbiol* (2024)
   PMID: [38901234](https://pubmed.ncbi.nlm.nih.gov/38901234/) | DOI: [10.3389/fmicb.2024.1234567](https://doi.org/10.3389/fmicb.2024.1234567)
   Type: Review

2. **Antimicrobial activity of berberine against E. coli biofilms**
   Chen X, Liu H — *J Antimicrob Chemother* (2023)
   PMID: [37654321](https://pubmed.ncbi.nlm.nih.gov/37654321/) | DOI: [10.1093/jac/dkad123](https://doi.org/10.1093/jac/dkad123)
   Type: Research Article
```

### Get article details

```bash
pubmed-cli article 29099763
pubmed-cli article 29099763 31520405 38901234
pubmed-cli article 29099763 --section abstract
pubmed-cli article 29099763 --cite apa
```

Accepts one or more numeric PMIDs.

**Options:**

| Flag | Description |
|---|---|
| `--section <name>` | Show only one section: `overview`, `abstract`, `authors`, `mesh` |
| `--cite <format>` | Output a formatted citation: `markdown`, `apa`, `bibtex` |

**Example output:**

```markdown
# Berberine: a potential antimicrobial agent

**PMID:** [38901234](https://pubmed.ncbi.nlm.nih.gov/38901234/)
**DOI:** [10.3389/fmicb.2024.1234567](https://doi.org/10.3389/fmicb.2024.1234567)
**Journal:** Frontiers in Microbiology
**Published:** 2024-03-15
**Type:** Review

## Abstract
Berberine, an isoquinoline alkaloid derived from various plants...

## Authors
Li M, Zhang Y, Wang J
- Department of Microbiology, Peking University, Beijing, China

## MeSH Terms
Anti-Bacterial Agents/pharmacology, Berberine/pharmacology, Escherichia coli/drug effects
```

### Generate citations

```bash
pubmed-cli cite "berberine e.coli" --limit 3
pubmed-cli cite "boron SHBG testosterone" --format apa --human-only
pubmed-cli cite "omega 3 cardiovascular" --format bibtex --rct-only
```

Search and return formatted citations ready to paste into documents.

**Options:**

| Flag | Description | Default |
|---|---|---|
| `--limit <n>` | Number of citations to return | `3` |
| `--format <fmt>` | `markdown`, `apa`, `bibtex` | `markdown` |
| `--human-only` | Filter to human studies only | — |
| `--rct-only` | Filter to RCTs only | — |

**Example output:**

```markdown
1. Li M et al. Berberine: a potential antimicrobial agent. *Front Microbiol*. 2024. PMID: [38901234](https://pubmed.ncbi.nlm.nih.gov/38901234/)
2. Chen X, Liu H. Antimicrobial activity of berberine against E. coli biofilms. *J Antimicrob Chemother*. 2023. PMID: [37654321](https://pubmed.ncbi.nlm.nih.gov/37654321/)
```

### Global flags

| Flag | Description | Default |
|---|---|---|
| `--api-key <key>` | NCBI API key (increases rate limit to 10 req/sec) | env `NCBI_API_KEY` |
| `--email <addr>` | Contact email (required by NCBI policy) | env `NCBI_EMAIL` |
| `--no-cache` | Bypass local cache and fetch fresh data | — |
| `--json` | Output raw JSON instead of Markdown | — |

## Configuration

Settings are resolved in order of priority:

1. CLI flags (highest)
2. Environment variables (`NCBI_API_KEY`, `NCBI_EMAIL`)
3. Config file
4. Defaults

### Config file

Location: `~/.config/pubmed-cli/config.toml`

```toml
email = "user@example.com"
api_key = "abc123"  # optional
```

An API key is optional but recommended. Without one, you're limited to 3 requests/sec. [Get a free key here.](https://www.ncbi.nlm.nih.gov/account/settings/)

## Caching

Results are cached locally to speed up repeated queries:

- **Location:** `~/.cache/pubmed-cli/`
- **TTL:** 1 year (PubMed articles rarely change)

Every result includes a `Data from:` timestamp so you know how fresh the data is. Use `--no-cache` to bypass the cache and fetch fresh data.

## Claude Code skill

This repo includes a [Claude Code skill](https://code.claude.com/docs/en/skills) that teaches AI agents how to use `pubmed-cli` for biomedical literature research. With the skill installed, Claude can autonomously search for studies, verify health claims, and generate citations.

### Install the skill

```bash
/install-plugin pubmed-agent@SeverinAlexB/pubmed-cli
```

### What the agent can do

Once installed, Claude can handle requests like:

- *"Find evidence for cold exposure increasing dopamine"*
- *"Is there RCT evidence for boron reducing SHBG?"*
- *"Cite 3 studies on berberine and E. coli biofilms"*
- *"Get the abstract for PMID 29099763"*
- *"Generate a references section for this health claim"*

The skill guides Claude through multi-step workflows — searching, fetching details, verifying claims, and generating citations with proper formatting.

### Requirements

The `pubmed-cli` binary must be available on `PATH`. Build it first:

```bash
cargo build --release
export PATH="$PATH:$(pwd)/target/release"
```

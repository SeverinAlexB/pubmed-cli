# pubmed-cli — Requirements

A command-line tool for querying PubMed/NCBI to find and cite
biomedical research. Designed for integration with Claude Code as a
skill (like the existing `iherb-cli`).

---

## Why This Tool Exists

The `patient_file/` repository contains clinical assessments and
intervention protocols with hundreds of health claims. Examples:

- "Cold exposure produces 250-300% dopamine spike lasting 2-3 hours"
- "Berberine disrupts E. coli biofilms"
- "Boron 6-9mg/day reduces SHBG"
- "Copper deficiency causes iron transport failure via ceruloplasmin"

**None of these claims have primary literature citations.** This tool
enables an AI agent (or human) to quickly find, verify, and cite the
supporting evidence for any biomedical claim.

---

## Target Users

1. **Claude Code via skill** (primary) — AI agent calls the CLI to
   find citations when writing or reviewing health documents
2. **Human on terminal** (secondary) — quick PubMed lookups without
   opening a browser

---

## API: NCBI E-utilities

**Base URL:** `https://eutils.ncbi.nlm.nih.gov/entrez/eutils/`

### Key Characteristics

| Property | Value |
|----------|-------|
| Auth | Free. Optional API key for higher rate limits |
| Rate limit | 3 req/sec without key, 10 req/sec with key |
| Response format | XML and JSON (`retmode=json`) |
| Cost | Free, no signup required |
| API key signup | https://www.ncbi.nlm.nih.gov/account/settings/ |

### Required Endpoints

1. **ESearch** (`esearch.fcgi`) — text query → list of PMIDs
   - Params: `db=pubmed`, `term=<query>`, `retmax=<n>`,
     `sort=<method>`, `retmode=json`
   - Sort options: `relevance` (default), `pub_date`, `most_recent`
   - Returns: JSON with PMID list + total result count
   - Example:
     ```
     esearch.fcgi?db=pubmed&term=berberine+antimicrobial+e.coli
       &retmax=10&sort=relevance&retmode=json
     ```

2. **EFetch** (`efetch.fcgi`) — PMIDs → full article metadata
   - Params: `db=pubmed`, `id=<pmid,pmid,...>`,
     `rettype=abstract`, `retmode=xml`
   - Returns: XML with title, authors, journal, year, abstract,
     MeSH terms, DOI, article type
   - Note: JSON not supported for efetch on PubMed — use XML
   - Example:
     ```
     efetch.fcgi?db=pubmed&id=29099763,31520405&rettype=abstract
       &retmode=xml
     ```

3. **ESummary** (`esummary.fcgi`) — PMIDs → lightweight summaries
   - Params: `db=pubmed`, `id=<pmid,pmid,...>`, `retmode=json`,
     `version=2.0`
   - Returns: JSON with title, authors, journal, date, DOI,
     article type — no abstract
   - Faster than efetch, use for listings/tables
   - Example:
     ```
     esummary.fcgi?db=pubmed&id=29099763&retmode=json&version=2.0
     ```

### Required Global Params (all requests)

Per NCBI policy, every request MUST include:

- `tool=pubmed-cli` (application name)
- `email=<configured-email>` (contact email)
- `api_key=<key>` (optional, enables 10 req/sec)

---

## Commands

### `search`

Search PubMed and return matching articles.

```
pubmed-cli search "<query>" [options]
```

**Options:**

| Flag | Default | Description |
|------|---------|-------------|
| `--limit <n>` | 10 | Max results (1-100) |
| `--sort <method>` | `relevance` | `relevance`, `date`, `cited` |
| `--human-only` | off | Filter to human studies only (appends `AND "humans"[MeSH]`) |
| `--reviews-only` | off | Filter to review articles (appends `AND "review"[pt]`) |
| `--rct-only` | off | Filter to RCTs (appends `AND "randomized controlled trial"[pt]`) |
| `--since <year>` | none | Only articles from this year onward (appends `AND <year>:<current>[dp]`) |
| `--abstract` | off | Include abstracts in output (slower, uses efetch) |

**Output (default — no `--abstract`):**

```markdown
## PubMed: "berberine antimicrobial e.coli" (47,231 results, showing 10)

1. **Berberine: a potential antimicrobial agent**
   Li M, Zhang Y, Wang J — *Front Microbiol* (2024)
   PMID: 38901234 | DOI: 10.3389/fmicb.2024.1234567
   Cited by: 45 | Type: Review

2. **Antimicrobial activity of berberine against E. coli biofilms**
   Chen X, Liu H — *J Antimicrob Chemother* (2023)
   PMID: 37654321 | DOI: 10.1093/jac/dkad123
   Cited by: 23 | Type: Research Article
```

**Output (with `--abstract`):**

Same as above, plus the full abstract text below each entry.

### `article`

Fetch full details for one or more PMIDs.

```
pubmed-cli article <pmid> [pmid...] [options]
```

**Options:**

| Flag | Default | Description |
|------|---------|-------------|
| `--section <name>` | all | `overview`, `abstract`, `authors`, `mesh`, `refs` |
| `--cite <format>` | none | Output a formatted citation: `markdown`, `apa`, `bibtex` |

**Output (default — all sections):**

```markdown
# Berberine: a potential antimicrobial agent

**PMID:** 38901234
**DOI:** 10.3389/fmicb.2024.1234567
**Journal:** Frontiers in Microbiology
**Published:** 2024-03-15
**Type:** Review
**Cited by:** 45

## Authors
Li M, Zhang Y, Wang J
Department of Microbiology, Peking University, Beijing, China

## Abstract
Berberine, an isoquinoline alkaloid derived from various plants...

## MeSH Terms
Anti-Bacterial Agents/pharmacology, Berberine/pharmacology,
Escherichia coli/drug effects, Biofilms/drug effects
```

**Output (with `--cite markdown`):**

```
Li M, Zhang Y, Wang J. Berberine: a potential antimicrobial agent.
*Front Microbiol*. 2024. PMID: [38901234](https://pubmed.ncbi.nlm.nih.gov/38901234/)
```

### `cite`

Convenience command — search + return formatted citations for the
top results. Designed for direct insertion into documents.

```
pubmed-cli cite "<query>" [options]
```

**Options:**

| Flag | Default | Description |
|------|---------|-------------|
| `--limit <n>` | 3 | Number of citations to return |
| `--format <fmt>` | `markdown` | `markdown`, `apa`, `bibtex` |
| `--human-only` | off | Same as search |
| `--rct-only` | off | Same as search |

**Output:**

```markdown
1. Li M et al. Berberine: a potential antimicrobial agent.
   *Front Microbiol*. 2024. PMID: [38901234](https://pubmed.ncbi.nlm.nih.gov/38901234/)
2. Chen X et al. Antimicrobial activity of berberine against
   E. coli biofilms. *J Antimicrob Chemother*. 2023.
   PMID: [37654321](https://pubmed.ncbi.nlm.nih.gov/37654321/)
```

This format is ready to paste into a markdown document as a
references section.

### Global Flags

| Flag | Default | Description |
|------|---------|-------------|
| `--api-key <key>` | env `NCBI_API_KEY` | NCBI API key |
| `--email <addr>` | env `NCBI_EMAIL` | Required by NCBI policy |
| `--no-cache` | off | Bypass local cache |
| `--json` | off | Raw JSON output (for piping) |

---

## Caching

- Cache location: `~/.cache/pubmed-cli/`
- Default TTL: **1 year** (PubMed articles rarely change)
- Cache key: full request URL (hashed)
- `--no-cache` bypasses read but still writes to cache
- Every cached result includes a `Data from: <timestamp>` line in
  output (matching iherb-cli behavior)

---

## Configuration

Config file: `~/.config/pubmed-cli/config.toml` (or equivalent)

```toml
email = "user@example.com"
api_key = "abc123"  # optional
```

Also support env vars (higher priority):
- `NCBI_EMAIL`
- `NCBI_API_KEY`

The tool MUST warn (not error) if no email is configured. NCBI
requires it but does not enforce it technically.

---

## Error Handling

| Scenario | Behavior |
|----------|----------|
| No results | Print "No results found for: <query>" and exit 0 |
| NCBI rate limit (429) | Retry after 1 second, max 3 retries |
| NCBI server error (5xx) | Retry once after 2 seconds, then fail |
| Network error | Print error message, exit 1 |
| Invalid PMID | Print "PMID <id> not found", exit 1 |
| Missing email config | Warn once, continue (NCBI doesn't enforce) |

---

## Output Principles

1. **All output is Markdown** — consistent with iherb-cli and the
   patient_file documents that will consume it
2. **PMIDs are always linked** — format:
   `[38901234](https://pubmed.ncbi.nlm.nih.gov/38901234/)`
3. **DOIs are always linked** when available — format:
   `[10.3389/fmicb.2024.1234567](https://doi.org/10.3389/fmicb.2024.1234567)`
4. **`--json` flag** outputs raw structured JSON for programmatic use
5. **Stderr for status messages** — "Searching PubMed...",
   "Fetching 10 articles..." go to stderr so stdout stays clean for
   piping

---

## Claude Code Skill Integration

After the CLI is built, create a Claude Code skill at:
`~/.claude/skills/pubmed-agent/SKILL.md`

The skill file should follow the same structure as the iherb-agent
skill. It should document:

- All commands with examples
- Common workflows (see below)
- Tips for effective queries

### Skill Workflows to Document

**1. Find evidence for a specific claim**
```bash
pubmed-cli search "cold exposure dopamine receptor upregulation" \
  --human-only --limit 5
pubmed-cli article 38901234 --section abstract
```

**2. Generate a references section for a document**
```bash
pubmed-cli cite "berberine antimicrobial gram-negative" --limit 3
pubmed-cli cite "boron SHBG testosterone" --limit 3 --human-only
```

**3. Verify a supplement dosage claim**
```bash
pubmed-cli search "boron 6mg SHBG reduction" --rct-only --human-only
pubmed-cli search "lithium orotate 5mg neuroprotection" --limit 5
```

**4. Check safety / contraindications**
```bash
pubmed-cli search "berberine CYP3A4 inhibition drug interaction" \
  --reviews-only --limit 5
```

**5. Find the latest research on a topic**
```bash
pubmed-cli search "gut microbiome E.coli overgrowth treatment" \
  --since 2023 --limit 10
```

---

## Implementation Notes

### Technology

- **Language:** Rust preferred (matches iherb-cli, compiles to single
  binary). Python or Go acceptable alternatives.
- **HTTP client:** No browser needed — standard HTTP GET requests.
  Use reqwest (Rust), httpx (Python), or net/http (Go).
- **XML parsing:** Required for efetch responses. Use quick-xml
  (Rust), lxml (Python), or encoding/xml (Go).
- **JSON parsing:** Required for esearch/esummary responses.

### PubMed Query Syntax Tips

The tool should document (and the skill should reference) useful
PubMed search modifiers:

- `"term"[ti]` — search title only
- `"term"[tiab]` — search title + abstract
- `"term"[MeSH]` — search MeSH terms
- `AND "humans"[MeSH]` — human studies only
- `AND "review"[pt]` — review articles
- `AND "randomized controlled trial"[pt]` — RCTs
- `AND 2020:2026[dp]` — date range
- `"journal name"[journal]` — specific journal

The `--human-only`, `--reviews-only`, `--rct-only`, and `--since`
flags should append these modifiers to the user's query
automatically.

### Complexity Assessment

| Component | Difficulty | Notes |
|-----------|-----------|-------|
| HTTP requests | Trivial | Standard GET, no auth flow |
| JSON parsing (esearch, esummary) | Easy | Well-structured |
| XML parsing (efetch) | Medium | PubMed XML schema is verbose but documented |
| Markdown formatting | Easy | String templates |
| Caching | Easy | File-based, URL hash as key |
| Citation formatting | Medium | Multiple formats (APA, BibTeX, markdown) |
| Query builder (filters) | Easy | String concatenation |
| Skill file (SKILL.md) | Easy | Follow iherb-agent pattern |

**Estimated effort:** 1-2 days for a working v1 with all commands.

### PubMed XML Schema Reference

The efetch PubMed XML uses the `PubmedArticleSet` schema. Key paths:

```
PubmedArticle/
  MedlineCitation/
    PMID
    Article/
      Journal/JournalIssue/PubDate/Year
      Journal/Title
      ArticleTitle
      Abstract/AbstractText
      AuthorList/Author (LastName, ForeName, AffiliationInfo)
      PublicationTypeList/PublicationType
    MeshHeadingList/MeshHeading
  PubmedData/
    ArticleIdList/ArticleId[@IdType="doi"]
```

Full DTD: https://dtd.nlm.nih.gov/ncbi/pubmed/out/pubmed_230101.dtd

---

## Acceptance Criteria

The CLI is done when:

1. `pubmed-cli search "magnesium glycinate bioavailability"` returns
   a formatted markdown list of articles with PMIDs, titles, authors,
   journal, year, and citation counts
2. `pubmed-cli article 29099763` returns full article metadata
   including abstract
3. `pubmed-cli cite "berberine e.coli" --limit 3` returns
   copy-pasteable markdown citations
4. `--human-only`, `--rct-only`, `--reviews-only`, `--since` filters
   work correctly
5. Results are cached locally (repeat queries are instant)
6. `--json` outputs structured JSON to stdout
7. A working `SKILL.md` exists and Claude Code can use the tool via
   the pubmed-agent skill
8. The binary runs on macOS arm64 (Apple Silicon)

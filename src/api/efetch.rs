use crate::api::{NcbiClient, BASE_URL};
use crate::error::PubmedError;
use crate::model::{ArticleDetail, Author};
use quick_xml::events::Event;
use quick_xml::reader::Reader;

impl NcbiClient {
    /// Fetch full article details for the given PMIDs via efetch (XML).
    pub async fn efetch(&self, pmids: &[String]) -> Result<Vec<ArticleDetail>, PubmedError> {
        if pmids.is_empty() {
            return Ok(Vec::new());
        }

        let url = format!("{}/efetch.fcgi", BASE_URL);
        let ids = pmids.join(",");

        let mut params = self.base_params();
        params.push(("db", "pubmed".to_string()));
        params.push(("id", ids));
        params.push(("rettype", "abstract".to_string()));
        params.push(("retmode", "xml".to_string()));

        let body = self.get_with_retry(&url, &params).await?;
        parse_pubmed_xml(&body)
    }
}

fn parse_pubmed_xml(xml: &str) -> Result<Vec<ArticleDetail>, PubmedError> {
    let mut reader = Reader::from_str(xml);
    let mut articles = Vec::new();

    // Current article state
    let mut pmid = String::new();
    let mut title = String::new();
    let mut journal = String::new();
    let mut year = None;
    let mut pub_date_parts: Vec<String> = Vec::new();
    let mut doi = None;
    let mut abstract_parts: Vec<String> = Vec::new();
    let mut mesh_terms: Vec<String> = Vec::new();
    let mut article_types: Vec<String> = Vec::new();
    let mut authors: Vec<Author> = Vec::new();

    // Current author state
    let mut cur_last_name = String::new();
    let mut cur_fore_name = None;
    let mut cur_affiliation = None;
    let mut cur_collective_name: Option<String> = None;

    // Tag path tracking
    let mut path: Vec<String> = Vec::new();
    let mut in_article = false;
    let mut in_author = false;
    let mut in_pub_date = false;
    let mut in_mesh_heading = false;
    let mut abstract_label: Option<String> = None;

    // Track whether we're inside elements that can contain inline markup
    // (e.g. <i>E. coli</i>, <sup>2+</sup>) so we capture all text
    let mut in_article_title = false;
    let mut in_abstract_text = false;
    let mut cur_abstract_text = String::new();

    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();

                if tag == "PubmedArticle" {
                    in_article = true;
                    pmid.clear();
                    title.clear();
                    journal.clear();
                    year = None;
                    pub_date_parts.clear();
                    doi = None;
                    abstract_parts.clear();
                    mesh_terms.clear();
                    article_types.clear();
                    authors.clear();
                }

                if tag == "Author" {
                    in_author = true;
                    cur_last_name.clear();
                    cur_fore_name = None;
                    cur_affiliation = None;
                    cur_collective_name = None;
                }

                if tag == "PubDate" {
                    in_pub_date = true;
                    pub_date_parts.clear();
                }

                if tag == "MeshHeading" {
                    in_mesh_heading = true;
                }

                if tag == "ArticleTitle" {
                    in_article_title = true;
                    title.clear();
                }

                // Check for AbstractText Label attribute
                if tag == "AbstractText" {
                    in_abstract_text = true;
                    cur_abstract_text.clear();
                    abstract_label = None;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"Label" {
                            abstract_label = Some(String::from_utf8_lossy(&attr.value).to_string());
                        }
                    }
                }

                // Check for ArticleId IdType attribute
                if tag == "ArticleId" {
                    let mut is_doi = false;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"IdType" && attr.value.as_ref() == b"doi" {
                            is_doi = true;
                        }
                    }
                    if is_doi {
                        path.push("ArticleId_doi".to_string());
                    } else {
                        path.push(tag);
                    }
                } else {
                    path.push(tag);
                }
            }
            Ok(Event::End(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();

                if tag == "PubmedArticle" && in_article {
                    // Build pub_date string
                    let pub_date = if pub_date_parts.is_empty() {
                        None
                    } else {
                        Some(pub_date_parts.join(" "))
                    };

                    // Build abstract
                    let abstract_text = if abstract_parts.is_empty() {
                        None
                    } else {
                        Some(abstract_parts.join("\n\n"))
                    };

                    articles.push(ArticleDetail {
                        pmid: pmid.clone(),
                        title: title.clone(),
                        authors: authors.clone(),
                        journal: journal.clone(),
                        year: year.clone(),
                        pub_date,
                        doi: doi.clone(),
                        article_types: article_types.clone(),
                        abstract_text,
                        mesh_terms: mesh_terms.clone(),
                    });

                    in_article = false;
                }

                if tag == "Author" && in_author {
                    if !cur_last_name.is_empty() {
                        authors.push(Author {
                            last_name: cur_last_name.clone(),
                            fore_name: cur_fore_name.clone(),
                            affiliation: cur_affiliation.clone(),
                        });
                    } else if let Some(ref collective) = cur_collective_name {
                        // Handle organizational/collective authors (e.g. "WHO Writing Group")
                        authors.push(Author {
                            last_name: collective.clone(),
                            fore_name: None,
                            affiliation: cur_affiliation.clone(),
                        });
                    }
                    in_author = false;
                }

                if tag == "ArticleTitle" {
                    in_article_title = false;
                }

                if tag == "AbstractText" {
                    in_abstract_text = false;
                    let text = cur_abstract_text.trim().to_string();
                    if !text.is_empty() {
                        if let Some(ref label) = abstract_label {
                            abstract_parts.push(format!("**{}:** {}", label, text));
                        } else {
                            abstract_parts.push(text);
                        }
                    }
                    cur_abstract_text.clear();
                }

                if tag == "PubDate" {
                    in_pub_date = false;
                }

                if tag == "MeshHeading" {
                    in_mesh_heading = false;
                }

                // Pop the path
                if let Some(top) = path.last() {
                    if *top == tag || *top == "ArticleId_doi" {
                        path.pop();
                    }
                }
            }
            Ok(Event::Text(ref e)) => {
                let text = e.unescape().unwrap_or_default().to_string();
                let text = text.trim().to_string();

                if text.is_empty() || !in_article {
                    buf.clear();
                    continue;
                }

                // Capture all text inside ArticleTitle and AbstractText regardless
                // of nested inline markup tags (<i>, <sup>, <sub>, <b>, etc.)
                if in_article_title {
                    title.push_str(&text);
                }
                if in_abstract_text {
                    if !cur_abstract_text.is_empty() {
                        cur_abstract_text.push(' ');
                    }
                    cur_abstract_text.push_str(&text);
                }

                if let Some(current_tag) = path.last() {
                    match current_tag.as_str() {
                        "PMID" => {
                            // Only capture the first PMID (under MedlineCitation)
                            if pmid.is_empty() {
                                pmid = text;
                            }
                        }
                        "Title" => {
                            // Journal title (under Journal/Title)
                            if journal.is_empty() {
                                journal = text;
                            }
                        }
                        "Year" => {
                            if in_pub_date && year.is_none() {
                                year = Some(text.clone());
                                pub_date_parts.push(text);
                            }
                        }
                        "Month" => {
                            if in_pub_date {
                                pub_date_parts.push(text);
                            }
                        }
                        "Day" => {
                            if in_pub_date {
                                pub_date_parts.push(text);
                            }
                        }
                        "MedlineDate" => {
                            if in_pub_date {
                                if year.is_none() {
                                    if let Some(y) = text.split_whitespace().next() {
                                        year = Some(y.to_string());
                                    }
                                }
                                pub_date_parts.push(text);
                            }
                        }
                        "ArticleId_doi" => {
                            if doi.is_none() {
                                doi = Some(text);
                            }
                        }
                        "DescriptorName" => {
                            if in_mesh_heading {
                                mesh_terms.push(text);
                            }
                        }
                        "QualifierName" => {
                            if in_mesh_heading {
                                if let Some(last) = mesh_terms.last_mut() {
                                    last.push('/');
                                    last.push_str(&text);
                                }
                            }
                        }
                        "PublicationType" => {
                            article_types.push(text);
                        }
                        "LastName" => {
                            if in_author {
                                cur_last_name = text;
                            }
                        }
                        "ForeName" => {
                            if in_author {
                                cur_fore_name = Some(text);
                            }
                        }
                        "CollectiveName" => {
                            if in_author {
                                cur_collective_name = Some(text);
                            }
                        }
                        "Affiliation" => {
                            if in_author && cur_affiliation.is_none() {
                                cur_affiliation = Some(text);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(PubmedError::XmlParse(format!(
                    "XML parse error at position {}: {}",
                    reader.error_position(),
                    e
                )));
            }
            _ => {}
        }
        buf.clear();
    }

    Ok(articles)
}

use anyhow::Result;
use std::path::Path;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::*;
use tantivy::{doc, Index, IndexReader, IndexWriter, ReloadPolicy};

use crate::query::SearchQuery;
use crate::result::SearchResult;

/// Full-text search index using Tantivy
pub struct SearchIndex {
    index: Index,
    reader: IndexReader,
    schema: Schema,
    title_field: Field,
    content_field: Field,
    path_field: Field,
    tags_field: Field,
}

impl SearchIndex {
    /// Create a new search index
    pub fn new(index_path: &Path) -> Result<Self> {
        let mut schema_builder = Schema::builder();

        let title_field = schema_builder.add_text_field("title", TEXT | STORED);
        let content_field = schema_builder.add_text_field("content", TEXT | STORED);
        let path_field = schema_builder.add_text_field("path", STRING | STORED);
        let tags_field = schema_builder.add_text_field("tags", STRING | STORED);

        let schema = schema_builder.build();
        let index = Index::open_or_create(
            tantivy::directory::MmapDirectory::open(index_path)?,
            schema.clone(),
        )?;

        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()?;

        Ok(Self {
            index,
            reader,
            schema,
            title_field,
            content_field,
            path_field,
            tags_field,
        })
    }

    /// Index a document
    pub fn index_document(
        &self,
        title: &str,
        content: &str,
        path: &str,
        tags: &[String],
    ) -> Result<()> {
        let mut writer: IndexWriter = self.index.writer(50_000_000)?;

        let tags_str = tags.join(" ");

        writer.add_document(doc!(
            self.title_field => title,
            self.content_field => content,
            self.path_field => path,
            self.tags_field => tags_str,
        ))?;

        writer.commit()?;
        Ok(())
    }

    /// Search the index
    pub fn search(&self, query: &SearchQuery, max_results: usize) -> Result<Vec<SearchResult>> {
        let searcher = self.reader.searcher();

        let query_parser = QueryParser::for_index(
            &self.index,
            vec![self.title_field, self.content_field],
        );

        let tantivy_query = query_parser.parse_query(&query.text)?;

        let top_docs = searcher.search(&tantivy_query, &TopDocs::with_limit(max_results))?;

        let mut results = Vec::new();

        for (_score, doc_address) in top_docs {
            let doc = searcher.doc::<tantivy::TantivyDocument>(doc_address)?;

            let title = doc
                .get_first(self.title_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let content = doc
                .get_first(self.content_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let path = doc
                .get_first(self.path_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            results.push(SearchResult {
                title,
                path,
                content,
                line_number: 0,
                score: 0.0,
            });
        }

        Ok(results)
    }

    /// Clear the index
    pub fn clear(&self) -> Result<()> {
        let mut writer: IndexWriter = self.index.writer(50_000_000)?;
        writer.delete_all_documents()?;
        writer.commit()?;
        Ok(())
    }
}

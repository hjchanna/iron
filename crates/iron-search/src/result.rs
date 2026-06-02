/// Search result
#[derive(Debug, Clone)]
pub struct SearchResult {
    /// Note title
    pub title: String,
    /// File path
    pub path: String,
    /// Matching content snippet
    pub content: String,
    /// Line number of match
    pub line_number: usize,
    /// Relevance score
    pub score: f64,
}

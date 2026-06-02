/// Search query
#[derive(Debug, Clone)]
pub struct SearchQuery {
    /// Search text
    pub text: String,
    /// Search in tags only
    pub tags_only: bool,
    /// Search in path only
    pub path_only: bool,
    /// Use regex
    pub regex: bool,
}

impl SearchQuery {
    /// Create a new search query
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            tags_only: false,
            path_only: false,
            regex: false,
        }
    }

    /// Search in tags only
    pub fn tags_only(mut self) -> Self {
        self.tags_only = true;
        self
    }

    /// Search in path only
    pub fn path_only(mut self) -> Self {
        self.path_only = true;
        self
    }

    /// Use regex
    pub fn regex(mut self) -> Self {
        self.regex = true;
        self
    }
}

use serde::{Deserialize, Serialize};

/// Represents a wiki-style link [[target]] or [[target|alias]]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiLink {
    /// The target note name
    pub target: String,
    /// Optional display alias
    pub alias: Option<String>,
    /// Position in the source text
    pub position: LinkPosition,
    /// Whether the link is broken (target not found)
    pub broken: bool,
}

/// Position of a link in the source text
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkPosition {
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

impl WikiLink {
    /// Parse all wiki links from text
    pub fn parse_all(text: &str) -> Vec<Self> {
        let mut links = Vec::new();

        for (line_num, line) in text.lines().enumerate() {
            let mut chars = line.char_indices().peekable();
            let mut in_link = false;
            let mut start = 0;

            while let Some((i, c)) = chars.next() {
                if c == '[' {
                    if let Some((_, next)) = chars.peek() {
                        if *next == '[' {
                            chars.next();
                            in_link = true;
                            start = i;
                        }
                    }
                } else if c == ']' && in_link {
                    if let Some((_, next)) = chars.peek() {
                        if *next == ']' {
                            chars.next();
                            let link_text = &line[start + 2..i];
                            let link = Self::parse_link_text(link_text, line_num, start);
                            links.push(link);
                            in_link = false;
                        }
                    }
                }
            }
        }

        links
    }

    /// Parse a single link text (target or target|alias)
    fn parse_link_text(text: &str, line: usize, column: usize) -> Self {
        let parts: Vec<&str> = text.splitn(2, '|').collect();
        let target = parts[0].trim().to_string();
        let alias = parts.get(1).map(|s| s.trim().to_string());

        Self {
            target,
            alias,
            position: LinkPosition {
                line,
                column,
                length: text.len() + 4, // [[ + content + ]]
            },
            broken: false, // Will be resolved later
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_link() {
        let text = "See [[My Note]] for details.";
        let links = WikiLink::parse_all(text);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].target, "My Note");
        assert_eq!(links[0].alias, None);
    }

    #[test]
    fn test_parse_link_with_alias() {
        let text = "See [[My Note|this note]] for details.";
        let links = WikiLink::parse_all(text);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].target, "My Note");
        assert_eq!(links[0].alias, Some("this note".to_string()));
    }

    #[test]
    fn test_parse_multiple_links() {
        let text = "Links: [[Note 1]] and [[Note 2|alias]]";
        let links = WikiLink::parse_all(text);
        assert_eq!(links.len(), 2);
    }
}

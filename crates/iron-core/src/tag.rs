use serde::{Deserialize, Serialize};

/// Represents a tag in a note
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    /// Tag name (without #)
    pub name: String,
    /// Full tag path (e.g., "project/iron")
    pub path: String,
    /// Position in the source text
    pub line: usize,
    pub column: usize,
}

impl Tag {
    /// Parse all tags from text
    pub fn parse_all(text: &str) -> Vec<Self> {
        let mut tags = Vec::new();

        for (line_num, line) in text.lines().enumerate() {
            // Parse inline tags #tag
            for (col, word) in line.split_whitespace().enumerate() {
                if word.starts_with('#') && word.len() > 1 {
                    let tag_name = &word[1..];
                    // Skip common false positives
                    if !tag_name.starts_with(|c: char| c.is_ascii_digit())
                        && !tag_name.contains(|c: char| c.is_ascii_punctuation() && c != '/')
                    {
                        tags.push(Self {
                            name: tag_name.to_string(),
                            path: tag_name.to_string(),
                            line: line_num,
                            column: col,
                        });
                    }
                }
            }
        }

        tags
    }

    /// Parse tags from YAML frontmatter
    pub fn parse_frontmatter(frontmatter_tags: &[String]) -> Vec<Self> {
        frontmatter_tags
            .iter()
            .map(|tag| Self {
                name: tag.clone(),
                path: tag.clone(),
                line: 0,
                column: 0,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_tag() {
        let text = "This is #rust code";
        let tags = Tag::parse_all(text);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "rust");
    }

    #[test]
    fn test_parse_nested_tag() {
        let text = "This is #project/iron code";
        let tags = Tag::parse_all(text);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "project/iron");
    }

    #[test]
    fn test_parse_multiple_tags() {
        let text = "#rust #programming #project/iron";
        let tags = Tag::parse_all(text);
        assert_eq!(tags.len(), 3);
    }
}

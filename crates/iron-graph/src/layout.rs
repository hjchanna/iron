use iron_core::Vault;

/// Graph node representing a note
#[derive(Debug, Clone)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub color: String,
}

/// Graph edge representing a link between notes
#[derive(Debug, Clone)]
pub struct GraphEdge {
    pub source: usize,
    pub target: usize,
    pub weight: f64,
}

/// Graph data structure
#[derive(Debug, Clone)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

impl GraphData {
    /// Build graph from vault
    pub fn from_vault(vault: &Vault) -> Self {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        // Create nodes for each note
        for (i, note) in vault.notes.iter().enumerate() {
            nodes.push(GraphNode {
                id: note.title.clone(),
                label: note.title.clone(),
                x: 0.0,
                y: 0.0,
                size: 1.0,
                color: String::new(),
            });

            // Create edges for each link
            for link in &note.links {
                if let Some(target_index) = vault.notes.iter().position(|n| n.title == link.target) {
                    edges.push(GraphEdge {
                        source: i,
                        target: target_index,
                        weight: 1.0,
                    });
                }
            }
        }

        Self { nodes, edges }
    }
}

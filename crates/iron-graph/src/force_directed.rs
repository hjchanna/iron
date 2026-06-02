use crate::layout::GraphData;

/// Force-directed graph layout algorithm
pub struct ForceDirectedLayout {
    /// Repulsion force strength
    pub repulsion: f64,
    /// Attraction force strength
    pub attraction: f64,
    /// Damping factor
    pub damping: f64,
    /// Minimum distance between nodes
    pub min_distance: f64,
    /// Number of iterations
    pub iterations: usize,
}

impl ForceDirectedLayout {
    /// Create a new force-directed layout
    pub fn new() -> Self {
        Self {
            repulsion: 100.0,
            attraction: 0.1,
            damping: 0.9,
            min_distance: 50.0,
            iterations: 100,
        }
    }

    /// Apply layout to graph data
    pub fn apply(&self, graph: &mut GraphData) {
        let n = graph.nodes.len();
        if n == 0 {
            return;
        }

        // Initialize positions in a circle
        let radius = 200.0;
        for (i, node) in graph.nodes.iter_mut().enumerate() {
            let angle = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            node.x = radius * angle.cos();
            node.y = radius * angle.sin();
        }

        // Run force-directed algorithm
        for _ in 0..self.iterations {
            self.step(graph);
        }
    }

    /// Perform one iteration of the force-directed algorithm
    fn step(&self, graph: &mut GraphData) {
        let n = graph.nodes.len();
        let mut forces = vec![(0.0, 0.0); n];

        // Calculate repulsion forces between all pairs of nodes
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = graph.nodes[j].x - graph.nodes[i].x;
                let dy = graph.nodes[j].y - graph.nodes[i].y;
                let dist = (dx * dx + dy * dy).sqrt().max(self.min_distance);

                let force = self.repulsion / (dist * dist);
                let fx = force * dx / dist;
                let fy = force * dy / dist;

                forces[i].0 -= fx;
                forces[i].1 -= fy;
                forces[j].0 += fx;
                forces[j].1 += fy;
            }
        }

        // Calculate attraction forces along edges
        for edge in &graph.edges {
            let dx = graph.nodes[edge.target].x - graph.nodes[edge.source].x;
            let dy = graph.nodes[edge.target].y - graph.nodes[edge.source].y;
            let dist = (dx * dx + dy * dy).sqrt().max(self.min_distance);

            let force = self.attraction * dist;
            let fx = force * dx / dist;
            let fy = force * dy / dist;

            forces[edge.source].0 += fx;
            forces[edge.source].1 += fy;
            forces[edge.target].0 -= fx;
            forces[edge.target].1 -= fy;
        }

        // Apply forces with damping
        for (i, node) in graph.nodes.iter_mut().enumerate() {
            node.x += forces[i].0 * self.damping;
            node.y += forces[i].1 * self.damping;
        }
    }
}

impl Default for ForceDirectedLayout {
    fn default() -> Self {
        Self::new()
    }
}

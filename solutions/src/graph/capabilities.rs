pub trait Graph {
    type Vertex;
    type Edge;
}

pub trait OutEdges: Graph {
    fn out_edges(&self, source: &Self::Vertex) -> impl IntoIterator<Item = Self::Edge>;
    fn source(&self, edge: &Self::Edge) -> Self::Vertex;
    fn target(&self, edge: &Self::Edge) -> Self::Vertex;
    fn adjacent_vertices(&self, source: &Self::Vertex) -> impl IntoIterator<Item = Self::Vertex> {
        self.out_edges(source)
            .into_iter()
            .map(|edge| self.target(&edge))
    }
}

pub trait Vertices: Graph {
    fn vertices(&self) -> impl IntoIterator<Item = Self::Vertex>;
}

pub trait Edges: Graph {
    fn edges(&self) -> impl IntoIterator<Item = Self::Edge>;
}

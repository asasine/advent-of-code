/// A graph is primarily a marker for a type that has vertices and edges.
///
/// Use this type in combination with other capability traits like [`Vertices`],
/// [`Edges`], and [`OutEdges`] to implement algorithms depending on what data is
/// needed.
pub trait Graph {
    /// The graph's vertex type.
    type Vertex;

    /// The graph's edge type.
    ///
    /// This can be as simple as `(V, V)`, but can also carry additional data such
    /// as edge weights, an ID to differentiate parallel edges, references to
    /// external data structures for lazily expanding edges, and more.
    type Edge;
}

/// A [`Graph`] that can enumerate outbound [`Edge`](Graph::Edge)s from a source
/// [`Vertex`](Graph::Vertex) with [`out_edges`](Self::out_edges).
///
/// This does not require the graph to be finite! Using a particular algorithm's
/// visitor, a search can be terminated early while only partially iterating the
/// graph's edges and vertices.
pub trait OutEdges: Graph {
    /// Return an iterator over the outbound edges of `source`.
    ///
    /// [`Self::adjacent_vertices`] uses this and [`Self::target`] by default.
    fn out_edges(&self, source: &Self::Vertex) -> impl IntoIterator<Item = Self::Edge>;

    /// Return the source vertex for the given `edge`.
    fn source(&self, edge: &Self::Edge) -> Self::Vertex;

    /// Return the target vertex for the given `edge`.
    fn target(&self, edge: &Self::Edge) -> Self::Vertex;

    /// Return the target vertices of all adjacent vertices of `source`.
    ///
    /// By default, this uses [`Self::out_edges`], calling [`Self::target`] for each item in the
    /// returned iterator. Overriding this default permits more efficient implementations.
    fn adjacent_vertices(&self, source: &Self::Vertex) -> impl IntoIterator<Item = Self::Vertex> {
        self.out_edges(source)
            .into_iter()
            .map(|edge| self.target(&edge))
    }
}

/// A [`Graph`] that can enumerate its [`vertices`](Self::vertices).
///
/// This does not require the graph's vertices to be finite! Using a particular
/// algorithm's visitor, a search can be terminated early while only partially
/// iterating the vertices of the graph.
pub trait Vertices: Graph {
    /// Return an iterator over the vertices of the graph.
    fn vertices(&self) -> impl IntoIterator<Item = Self::Vertex>;
}

/// A [`Graph`] that can enumerate its [`edges`](Self::edges).
///
/// This does not require the graph's edges to be finite! Using a particular
/// algorithm's visitor, a search can be terminated early while only partially
/// iterating the edges of the graph.
pub trait Edges: Graph {
    /// Return an iterator over the edges of the graph.
    fn edges(&self) -> impl IntoIterator<Item = Self::Edge>;
}

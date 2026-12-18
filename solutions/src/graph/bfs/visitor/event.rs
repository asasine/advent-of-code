/// Borrowed events corresponding one-to-one with the methods of [`super::Visitor`].
///
/// Edge events borrow the graph's original edge descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event<'a, V, E> {
    /// An enumerated vertex was initialized by [`super::super::search_all`].
    ///
    /// Not emitted by [`super::super::search`].
    VertexInitialized(&'a V),

    /// Shortest-path properties were stored and the vertex became pending.
    ///
    /// Emitted before enqueueing. For non-start vertices, follows [`Self::TreeEdge`].
    VertexDiscovered(&'a V),

    /// A vertex was removed from the FIFO queue for expansion.
    ExamineVertex(&'a V),

    /// An outgoing edge is about to be classified.
    ExamineEdge(&'a E),

    /// The target is undiscovered, and this edge will discover it.
    ///
    /// Emitted before recording properties or changing the target's state.
    TreeEdge(&'a E),

    /// The target has already been discovered.
    ///
    /// Followed by [`Self::PendingTarget`] or [`Self::ExpandedTarget`].
    NonTreeEdge(&'a E),

    /// A non-tree edge targets a vertex whose expansion is not finished.
    ///
    /// This includes a self-loop on the vertex currently being examined.
    PendingTarget(&'a E),

    /// A non-tree edge targets a fully expanded vertex.
    ExpandedTarget(&'a E),

    /// All outgoing edges were examined and the vertex became expanded.
    VertexFinished(&'a V),
}

impl<'a, V, E> Event<'a, V, E> {
    /// Maps the vertex or edge reference while preserving the event variant.
    ///
    /// The result may have different descriptor types and a different reference lifetime.
    ///
    /// ```rust
    /// # use solutions::graph::bfs::Event;
    /// let vertices = ['A', 'B'];
    /// let edges = [('A', 'B')];
    /// let mapped = {
    ///     let index = 0usize;
    ///     Event::ExamineEdge(&index)
    ///         .map(|&vertex: &usize| &vertices[vertex], |&edge| &edges[edge])
    /// };
    /// assert_eq!(mapped, Event::ExamineEdge(&('A', 'B')));
    /// ```
    pub fn map<'b, U, E2>(
        self,
        mut vertex: impl FnMut(&'a V) -> &'b U,
        mut edge: impl FnMut(&'a E) -> &'b E2,
    ) -> Event<'b, U, E2> {
        use Event::*;
        match self {
            VertexInitialized(v) => VertexInitialized(vertex(v)),
            VertexDiscovered(v) => VertexDiscovered(vertex(v)),
            ExamineVertex(v) => ExamineVertex(vertex(v)),
            ExamineEdge(e) => ExamineEdge(edge(e)),
            TreeEdge(e) => TreeEdge(edge(e)),
            NonTreeEdge(e) => NonTreeEdge(edge(e)),
            PendingTarget(e) => PendingTarget(edge(e)),
            ExpandedTarget(e) => ExpandedTarget(edge(e)),
            VertexFinished(v) => VertexFinished(vertex(v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mapping uses only the appropriate mapper and preserves each variant
    /// when replacing descriptors with references to independent storage.
    #[test]
    fn map_preserves_variants_and_maps_descriptors_to_independent_storage() {
        use Event::*;

        struct Index(usize);
        #[derive(Debug, PartialEq, Eq)]
        struct Label(&'static str);

        let labels = [Label("source")];
        let edges = [('A', 'B')];
        let mut vertex_calls = Vec::new();
        let mut edge_calls = Vec::new();
        let mapped = {
            let vertex = Index(0);
            let edge = 0usize;
            [
                VertexInitialized(&vertex),
                VertexDiscovered(&vertex),
                ExamineVertex(&vertex),
                ExamineEdge(&edge),
                TreeEdge(&edge),
                NonTreeEdge(&edge),
                PendingTarget(&edge),
                ExpandedTarget(&edge),
                VertexFinished(&vertex),
            ]
            .into_iter()
            .map(|event| {
                event.map(
                    |index| {
                        vertex_calls.push(index.0);
                        &labels[index.0]
                    },
                    |&index| {
                        edge_calls.push(index);
                        &edges[index]
                    },
                )
            })
            .collect::<Vec<_>>()
        };
        let source = &labels[0];
        let edge = &edges[0];
        assert_eq!(
            mapped,
            [
                VertexInitialized(source),
                VertexDiscovered(source),
                ExamineVertex(source),
                ExamineEdge(edge),
                TreeEdge(edge),
                NonTreeEdge(edge),
                PendingTarget(edge),
                ExpandedTarget(edge),
                VertexFinished(source),
            ],
        );
        assert_eq!(vertex_calls, [0; 4]);
        assert_eq!(edge_calls, [0; 5]);
    }
}

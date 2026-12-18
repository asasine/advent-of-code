/// Events that occur during an A* search.
///
/// These are 1-to-1 with the methods of [`super::Visitor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event<'g, V, E> {
    /// A vertex was first initialized.
    VertexInitialized(&'g V),

    /// A vertex was first discovered and added to the open list.
    ///
    /// Note that this is called *after* [`Self::EdgeRelaxed`].
    VertexDiscovered(&'g V),

    /// A vertex was popped from the queue (it has the lowest cost in the open list).
    ///
    /// This happens immediately before [`Self::ExamineEdge`] is invoked on each of its outbound edges.
    ExamineVertex(&'g V),

    /// An outbound edge of a vertex was examined.
    ExamineEdge(&'g E),

    /// An edge led to a reduced distance to its target.
    ///
    /// Note that this may be called *before* [`Self::VertexDiscovered`].
    EdgeRelaxed(&'g E),

    /// An edge was examined but did not lead to a reduced distance to its target.
    ///
    /// This is the opposite of [`Self::EdgeRelaxed`].
    EdgeNotRelaxed(&'g E),

    /// The edge's target was on the closed list but was "rediscovered" by a lower-distance path and
    /// has been re-added to the open list.
    TargetRediscovered(&'g E),

    /// A vertex has been added to the closed list after all of its outbound edges have been examined.
    VertexFinished(&'g V),
}

impl<'g, V, E> Event<'g, V, E> {
    /// Maps the vertex or edge reference while preserving the event variant.
    ///
    /// The result may have different descriptor types and a different reference lifetime.
    ///
    /// ```rust
    /// # use solutions::graph::astar::Event;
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
        mut vertex: impl FnMut(&'g V) -> &'b U,
        mut edge: impl FnMut(&'g E) -> &'b E2,
    ) -> Event<'b, U, E2> {
        use Event::*;
        match self {
            VertexInitialized(v) => VertexInitialized(vertex(v)),
            VertexDiscovered(v) => VertexDiscovered(vertex(v)),
            ExamineVertex(v) => ExamineVertex(vertex(v)),
            VertexFinished(v) => VertexFinished(vertex(v)),
            ExamineEdge(e) => ExamineEdge(edge(e)),
            EdgeRelaxed(e) => EdgeRelaxed(edge(e)),
            EdgeNotRelaxed(e) => EdgeNotRelaxed(edge(e)),
            TargetRediscovered(e) => TargetRediscovered(edge(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mapping an event preserves its variant, calls only the appropriate mapper,
    /// and allows the returned reference to outlive the input descriptor.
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
                EdgeRelaxed(&edge),
                EdgeNotRelaxed(&edge),
                TargetRediscovered(&edge),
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
                EdgeRelaxed(edge),
                EdgeNotRelaxed(edge),
                TargetRediscovered(edge),
                VertexFinished(source),
            ],
        );
        assert_eq!(vertex_calls, [0; 4]);
        assert_eq!(edge_calls, [0; 4]);
    }
}

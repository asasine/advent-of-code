/// Borrowed events corresponding one-to-one with the methods of [`super::Visitor`].
///
/// Edge events use endpoint references regardless of the graph's edge descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event<'v, V> {
    /// An enumerated vertex was initialized by [`super::super::search_all`].
    ///
    /// Not emitted by [`super::super::search`].
    VertexInitialized(&'v V),

    /// Shortest-path properties were stored and the vertex became pending.
    ///
    /// Emitted before enqueueing. For non-start vertices, follows [`Self::TreeEdge`].
    VertexDiscovered(&'v V),

    /// A vertex was removed from the FIFO queue for expansion.
    ExamineVertex(&'v V),

    /// An outgoing source/target pair is about to be classified.
    ExamineEdge((&'v V, &'v V)),

    /// The target is undiscovered, and this edge will discover it.
    ///
    /// Emitted before recording properties or changing the target's state.
    TreeEdge((&'v V, &'v V)),

    /// The target has already been discovered.
    ///
    /// Followed by [`Self::PendingTarget`] or [`Self::ExpandedTarget`].
    NonTreeEdge((&'v V, &'v V)),

    /// A non-tree edge targets a vertex whose expansion is not finished.
    ///
    /// This includes a self-loop on the vertex currently being examined.
    PendingTarget((&'v V, &'v V)),

    /// A non-tree edge targets a fully expanded vertex.
    ExpandedTarget((&'v V, &'v V)),

    /// All outgoing adjacency entries were examined and the vertex became expanded.
    VertexFinished(&'v V),
}

impl<'a, V> Event<'a, V> {
    /// Maps each vertex reference while preserving the event variant.
    ///
    /// The result may have a different vertex type and reference lifetime;
    /// returned references need not borrow from the original vertices.
    ///
    /// For edge events, the mapper is called for the source, then the target.
    ///
    /// ```rust
    /// # use solutions::graph::bfs::Event;
    /// let labels = [String::from("A"), String::from("B")];
    /// let mapped = {
    ///     let indices = [0usize, 1];
    ///     Event::ExamineEdge((&indices[0], &indices[1])).map(|&index| &labels[index])
    /// };
    /// ```
    pub fn map<'b, U>(self, mut vertex: impl FnMut(&'a V) -> &'b U) -> Event<'b, U> {
        use Event::*;
        match self {
            VertexInitialized(v) => VertexInitialized(vertex(v)),
            VertexDiscovered(v) => VertexDiscovered(vertex(v)),
            ExamineVertex(v) => ExamineVertex(vertex(v)),
            ExamineEdge((s, t)) => ExamineEdge((vertex(s), vertex(t))),
            TreeEdge((s, t)) => TreeEdge((vertex(s), vertex(t))),
            NonTreeEdge((s, t)) => NonTreeEdge((vertex(s), vertex(t))),
            PendingTarget((s, t)) => PendingTarget((vertex(s), vertex(t))),
            ExpandedTarget((s, t)) => ExpandedTarget((vertex(s), vertex(t))),
            VertexFinished(v) => VertexFinished(vertex(v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_preserves_variants_and_maps_endpoints_in_order_to_independent_storage() {
        use Event::*;

        struct Index(usize);
        #[derive(Debug, PartialEq, Eq)]
        struct Label(&'static str);

        let labels = [Label("source"), Label("target")];
        let mut calls = Vec::new();
        let mapped = {
            let indices = [Index(0), Index(1)];
            let source = &indices[0];
            let target = &indices[1];
            [
                VertexInitialized(source),
                VertexDiscovered(source),
                ExamineVertex(source),
                ExamineEdge((source, target)),
                TreeEdge((source, target)),
                NonTreeEdge((source, target)),
                PendingTarget((source, target)),
                ExpandedTarget((source, target)),
                VertexFinished(source),
            ]
            .into_iter()
            .map(|event| {
                event.map(|index| {
                    calls.push(index.0);
                    &labels[index.0]
                })
            })
            .collect::<Vec<_>>()
        };
        let source = &labels[0];
        let target = &labels[1];
        assert_eq!(
            mapped,
            [
                VertexInitialized(source),
                VertexDiscovered(source),
                ExamineVertex(source),
                ExamineEdge((source, target)),
                TreeEdge((source, target)),
                NonTreeEdge((source, target)),
                PendingTarget((source, target)),
                ExpandedTarget((source, target)),
                VertexFinished(source),
            ],
        );
        assert_eq!(calls, [0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0]);
    }
}

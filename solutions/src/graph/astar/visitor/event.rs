/// Events that occur during an A* search.
///
/// These are 1-to-1 with the methods of [`super::Visitor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event<'v, V> {
    /// A vertex was first initialized.
    VertexInitialized(&'v V),

    /// A vertex was first discovered and added to the open list.
    ///
    /// Note that this is called *after* [`Self::EdgeRelaxed`].
    VertexDiscovered(&'v V),

    /// A vertex was popped from the queue (it has the lowest cost in the open list).
    ///
    /// This happens immediately before [`Self::ExamineEdge`] is invoked on each of its outbound edges.
    ExamineVertex(&'v V),

    /// An outbound edge of a vertex was examined.
    ExamineEdge((&'v V, &'v V)),

    /// An edge led to a reduced distance to its target.
    ///
    /// Note that this may be called *before* [`Self::VertexDiscovered`].
    EdgeRelaxed((&'v V, &'v V)),

    /// An edge was examined but did not lead to a reduced distance to its target.
    ///
    /// This is the opposite of [`Self::EdgeRelaxed`].
    EdgeNotRelaxed((&'v V, &'v V)),

    /// The edge's target was on the closed list but was "rediscovered" by a lower-distance path and
    /// has been re-added to the open list.
    TargetRediscovered((&'v V, &'v V)),

    /// A vertex has been added to the closed list after all of its outbound edges have been examined.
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
    /// # use solutions::graph::astar::Event;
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
            EdgeRelaxed((s, t)) => EdgeRelaxed((vertex(s), vertex(t))),
            EdgeNotRelaxed((s, t)) => EdgeNotRelaxed((vertex(s), vertex(t))),
            TargetRediscovered((s, t)) => TargetRediscovered((vertex(s), vertex(t))),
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
                EdgeRelaxed((source, target)),
                EdgeNotRelaxed((source, target)),
                TargetRediscovered((source, target)),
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
                EdgeRelaxed((source, target)),
                EdgeNotRelaxed((source, target)),
                TargetRediscovered((source, target)),
                VertexFinished(source),
            ],
        );
        assert_eq!(calls, [0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0]);
    }
}

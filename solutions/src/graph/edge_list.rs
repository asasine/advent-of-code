use core::hash::Hash;
use std::collections::HashSet;

use super::{Edges, Graph, OutEdges, Vertices};

/// A directed graph backed by an ordered list of edge descriptors.
///
/// Parallel edges and self-loops are preserved. Outgoing edges and adjacent
/// vertices follow input order. Each adjacency query scans the edge list.
/// Use [`Self::from_vertex_pairs`] for endpoint pairs or [`Self::from_edges`]
/// to supply other descriptors and a function that borrows their endpoints.
///
/// ```rust
/// # use solutions::graph::{EdgeList, OutEdges};
/// let graph = EdgeList::from_vertex_pairs([('A', 'B'), ('A', 'C'), ('B', 'C')]);
/// let neighbors = graph.adjacent_vertices(&'A');
/// ```
#[derive(Clone, Debug)]
pub struct EdgeList<V, E = (V, V), P = fn(&E) -> (&V, &V)> {
    vertices: Vec<V>,
    edges: Vec<E>,
    endpoints: P,
}

impl<V: Clone + Eq + Hash> EdgeList<V> {
    /// Builds a graph from source/target pairs.
    pub fn from_vertex_pairs(edges: impl IntoIterator<Item = (V, V)>) -> Self {
        Self::from_edges(edges, |(source, target)| (source, target))
    }
}

impl<V, E, P> EdgeList<V, E, P>
where
    V: Clone + Eq + Hash,
    P: Fn(&E) -> (&V, &V),
{
    /// Stores the supplied edge descriptors and enumerates unique vertices
    /// in first-appearance order using the given `(source, target)` `projection`.
    ///
    /// ```
    /// # use solutions::graph::{EdgeList, OutEdges};
    /// let graph = EdgeList::from_edges([('A', 'B', 3), ('A', 'B', 8)], |(from, to, _)| (from, to));
    /// assert_eq!(
    ///     graph.out_edges(&'A').into_iter().collect::<Vec<_>>(),
    ///     [('A', 'B', 3), ('A', 'B', 8)]
    /// );
    /// ```
    pub fn from_edges(edges: impl IntoIterator<Item = E>, projection: P) -> Self {
        let edges: Vec<_> = edges.into_iter().collect();
        let vertices = {
            let mut seen = HashSet::new();
            edges
                .iter()
                .flat_map(|edge| {
                    let (source, target) = projection(edge);
                    [source, target]
                })
                .filter(|vertex| seen.insert(*vertex))
                .cloned()
                .collect()
        };

        Self {
            vertices,
            edges,
            endpoints: projection,
        }
    }
}

impl<V, E, P> EdgeList<V, E, P> {
    /// Replaces the vertex enumeration, preserving the supplied order.
    ///
    /// Use this to include isolated vertices or specify initialization order.
    /// Edges are unchanged: endpoints omitted here remain traversable.
    ///
    /// ```rust
    /// # use solutions::graph::EdgeList;
    /// let graph = EdgeList::from_vertex_pairs([('A', 'B')]).with_vertices(['A', 'B', 'U']);
    /// ```
    pub fn with_vertices(mut self, vertices: impl IntoIterator<Item = V>) -> Self {
        self.vertices = vertices.into_iter().collect();
        self
    }
}

impl<V, E, P> Graph for EdgeList<V, E, P> {
    type Vertex = V;
    type Edge = E;
}

impl<V: Clone, E, P> Vertices for EdgeList<V, E, P> {
    fn vertices(&self) -> impl IntoIterator<Item = V> {
        self.vertices.iter().cloned()
    }
}

impl<V, E: Clone, P> Edges for EdgeList<V, E, P> {
    fn edges(&self) -> impl IntoIterator<Item = E> {
        self.edges.iter().cloned()
    }
}

impl<V, E, P> OutEdges for EdgeList<V, E, P>
where
    V: Clone + PartialEq,
    E: Clone,
    P: Fn(&E) -> (&V, &V),
{
    fn out_edges(&self, source: &V) -> impl IntoIterator<Item = E> {
        self.edges
            .iter()
            .filter(move |edge| (self.endpoints)(edge).0 == source)
            .cloned()
    }

    fn source(&self, edge: &E) -> V {
        (self.endpoints)(edge).0.clone()
    }

    fn target(&self, edge: &E) -> V {
        (self.endpoints)(edge).1.clone()
    }

    fn adjacent_vertices(&self, source: &V) -> impl IntoIterator<Item = V> {
        self.edges
            .iter()
            .filter_map(move |edge| {
                let (from, to) = (self.endpoints)(edge);
                (from == source).then_some(to)
            })
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Custom descriptors retain their payload and define vertex order
    /// and adjacency through the supplied endpoints.
    #[test]
    fn custom_descriptors_keep_payload_and_resolve_endpoints() {
        #[derive(Debug, PartialEq, Eq)]
        struct Record(char, char, usize);

        let records = [
            Record('B', 'A', 8),
            Record('A', 'C', 2),
            Record('B', 'A', 3),
        ];
        let graph = EdgeList::from_edges(&records, |record| (&record.0, &record.1));

        assert_eq!(
            graph.vertices().into_iter().collect::<Vec<_>>(),
            ['B', 'A', 'C']
        );
        assert_eq!(
            graph.edges().into_iter().collect::<Vec<_>>(),
            [&records[0], &records[1], &records[2]]
        );
        assert_eq!(
            graph.out_edges(&'B').into_iter().collect::<Vec<_>>(),
            [&records[0], &records[2]]
        );
        assert_eq!(graph.source(&&records[1]), 'A');
        assert_eq!(graph.target(&&records[1]), 'C');
        assert_eq!(
            graph
                .adjacent_vertices(&'B')
                .into_iter()
                .collect::<Vec<_>>(),
            ['A', 'A']
        );
    }

    #[test]
    fn preserves_directed_parallel_edges_self_loops_and_input_order() {
        let edges = [('A', 'B'), ('A', 'A'), ('A', 'B'), ('B', 'C')];
        let graph = EdgeList::from_vertex_pairs(edges);

        assert_eq!(graph.edges().into_iter().collect::<Vec<_>>(), edges);
        assert_eq!(
            graph.out_edges(&'A').into_iter().collect::<Vec<_>>(),
            [('A', 'B'), ('A', 'A'), ('A', 'B')],
        );
        assert_eq!(
            graph
                .adjacent_vertices(&'A')
                .into_iter()
                .collect::<Vec<_>>(),
            ['B', 'A', 'B'],
        );
        assert_eq!(
            graph
                .adjacent_vertices(&'B')
                .into_iter()
                .collect::<Vec<_>>(),
            ['C'],
        );
        assert!(graph.out_edges(&'C').into_iter().next().is_none());
    }

    #[test]
    fn infers_unique_vertices_in_first_appearance_order_with_owned_descriptors() {
        let graph = EdgeList::from_vertex_pairs([
            (String::from("B"), String::from("A")),
            (String::from("A"), String::from("C")),
            (String::from("B"), String::from("A")),
        ]);

        assert_eq!(
            graph.vertices().into_iter().collect::<Vec<_>>(),
            ["B", "A", "C"],
        );
        assert_eq!(
            graph
                .adjacent_vertices(&String::from("B"))
                .into_iter()
                .collect::<Vec<_>>(),
            ["A", "A"],
        );
    }

    #[test]
    fn explicit_vertex_enumeration_does_not_change_traversable_edges() {
        let graph = EdgeList::from_vertex_pairs([('S', 'A'), ('A', 'B')]).with_vertices(['U', 'A']);

        assert_eq!(graph.vertices().into_iter().collect::<Vec<_>>(), ['U', 'A']);
        assert_eq!(
            graph
                .adjacent_vertices(&'S')
                .into_iter()
                .collect::<Vec<_>>(),
            ['A'],
        );
        assert_eq!(
            graph
                .adjacent_vertices(&'A')
                .into_iter()
                .collect::<Vec<_>>(),
            ['B'],
        );
    }

    #[test]
    fn empty_edge_lists_can_still_enumerate_isolated_vertices() {
        let graph = EdgeList::<char>::from_vertex_pairs([]);
        assert!(graph.vertices().into_iter().next().is_none());

        let graph = graph.with_vertices(['S', 'U']);
        assert_eq!(graph.vertices().into_iter().collect::<Vec<_>>(), ['S', 'U']);
        assert!(graph.out_edges(&'S').into_iter().next().is_none());
    }
}

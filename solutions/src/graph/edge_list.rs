use core::hash::Hash;
use std::collections::HashSet;

use super::{Edges, Graph, OutEdges, Vertices};

/// A directed graph backed by an ordered list of source/target pairs.
///
/// Parallel edges and self-loops are preserved. Outgoing edges and adjacent
/// vertices follow input order. Each adjacency query scans the edge list.
///
/// ```rust
/// # use solutions::graph::{EdgeList, OutEdges};
/// let graph = EdgeList::new([('A', 'B'), ('A', 'C'), ('B', 'C')]);
/// let neighbors = graph.adjacent_vertices(&'A');
/// ```
#[derive(Clone, Debug)]
pub struct EdgeList<V> {
    vertices: Vec<V>,
    edges: Vec<(V, V)>,
}

impl<V: Clone + Eq + Hash> EdgeList<V> {
    /// Builds a graph, enumerating unique endpoints in first-appearance order.
    pub fn new(edges: impl IntoIterator<Item = (V, V)>) -> Self {
        let edges: Vec<_> = edges.into_iter().collect();
        let vertices = {
            let mut seen = HashSet::new();
            edges
                .iter()
                .flat_map(|(source, target)| [source, target])
                .filter(|vertex| seen.insert(*vertex))
                .cloned()
                .collect()
        };

        Self { vertices, edges }
    }
}

impl<V> EdgeList<V> {
    /// Replaces the vertex enumeration, preserving the supplied order.
    ///
    /// Use this to include isolated vertices or specify initialization order.
    /// Edges are unchanged: endpoints omitted here remain traversable.
    ///
    /// ```rust
    /// # use solutions::graph::EdgeList;
    /// let graph = EdgeList::new([('A', 'B')]).with_vertices(['A', 'B', 'U']);
    /// ```
    pub fn with_vertices(mut self, vertices: impl IntoIterator<Item = V>) -> Self {
        self.vertices = vertices.into_iter().collect();
        self
    }
}

impl<V> Graph for EdgeList<V> {
    type Vertex = V;
    type Edge = (V, V);
}

impl<V: Clone> Vertices for EdgeList<V> {
    fn vertices(&self) -> impl IntoIterator<Item = V> {
        self.vertices.iter().cloned()
    }
}

impl<V: Clone> Edges for EdgeList<V> {
    fn edges(&self) -> impl IntoIterator<Item = (V, V)> {
        self.edges.iter().cloned()
    }
}

impl<V: Clone + PartialEq> OutEdges for EdgeList<V> {
    fn out_edges(&self, source: &V) -> impl IntoIterator<Item = (V, V)> {
        self.edges
            .iter()
            .filter(move |(from, _)| from == source)
            .cloned()
    }

    fn source(&self, edge: &(V, V)) -> V {
        edge.0.clone()
    }

    fn target(&self, edge: &(V, V)) -> V {
        edge.1.clone()
    }

    fn adjacent_vertices(&self, source: &V) -> impl IntoIterator<Item = V> {
        self.edges
            .iter()
            .filter(move |(from, _)| from == source)
            .map(|(_, target)| target.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_directed_parallel_edges_self_loops_and_input_order() {
        let edges = [('A', 'B'), ('A', 'A'), ('A', 'B'), ('B', 'C')];
        let graph = EdgeList::new(edges);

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
        let graph = EdgeList::new([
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
        let graph = EdgeList::new([('S', 'A'), ('A', 'B')]).with_vertices(['U', 'A']);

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
        let graph = EdgeList::<char>::new([]);
        assert!(graph.vertices().into_iter().next().is_none());

        let graph = graph.with_vertices(['S', 'U']);
        assert_eq!(graph.vertices().into_iter().collect::<Vec<_>>(), ['S', 'U']);
        assert!(graph.out_edges(&'S').into_iter().next().is_none());
    }
}

//! Shared documentation fixtures, public only for external doctests.
//!
//! This module is not covered under SemVer compatibility.

use crate::graph::{EdgeList, Graph, OutEdges, Vertices};

/// A graph with edges A -> B, A -> C, B -> C, and an isolated vertex D.
pub fn get_graph() -> impl Graph<Vertex = char> + OutEdges + Vertices {
    EdgeList::new([('A', 'B'), ('A', 'C'), ('B', 'C')]).with_vertices(['A', 'B', 'C', 'D'])
}

pub fn h(_: &char) -> usize {
    0
}

pub fn w(_: (&char, &char)) -> usize {
    0
}

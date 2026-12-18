//! Shared documentation fixtures, public only for external doctests.
//!
//! This module is not covered under SemVer compatibility.

use crate::graph::{EdgeList, Edges, Graph, OutEdges, Vertices};

/// ```text
/// A---->B
/// |     |
/// |     v
/// +---->C
///
/// D (isolated)
/// ```
pub fn get_graph() -> impl Graph<Vertex = char, Edge = (char, char)> + Vertices + Edges + OutEdges {
    EdgeList::from_vertex_pairs([('A', 'B'), ('A', 'C'), ('B', 'C')])
        .with_vertices(['A', 'B', 'C', 'D'])
}

pub fn h(_: &char) -> usize {
    0
}

pub fn w(_: &(char, char)) -> usize {
    0
}

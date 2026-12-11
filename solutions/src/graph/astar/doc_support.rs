//! This module holds utilities for writing documentation tests.
//!
//! It is public out of necessity but is not covered under SemVer compatibility.

use crate::graph::{Graph, OutEdges, Vertices};

/// An implicit graph of three vertices:
///
/// ```text
/// A --1--> B
/// |        ^
/// 2        |
/// |        3
/// v        |
/// C -------+
/// ```
struct TestGraph;

impl Graph for TestGraph {
    type Vertex = char;
    type Edge = (char, char);
}

impl Vertices for TestGraph {
    fn vertices(&self) -> impl IntoIterator<Item = Self::Vertex> {
        ['A', 'B', 'C']
    }
}

impl OutEdges for TestGraph {
    fn out_edges(&self, vertex: &Self::Vertex) -> impl IntoIterator<Item = Self::Edge> {
        match vertex {
            'A' => [('A', 'B'), ('A', 'C')].as_slice().iter().copied(),
            'B' => [('B', 'C')].as_slice().iter().copied(),
            'C' => [].as_slice().iter().copied(),
            _ => unreachable!(),
        }
    }

    fn source(&self, edge: &Self::Edge) -> Self::Vertex {
        edge.0
    }

    fn target(&self, edge: &Self::Edge) -> Self::Vertex {
        edge.1
    }
}

pub fn get_graph() -> impl Graph<Vertex = char, Edge = (char, char)> + Vertices + OutEdges {
    TestGraph
}

pub fn h(_: &char) -> usize {
    0
}

pub fn w(_: (&char, &char)) -> usize {
    0
}

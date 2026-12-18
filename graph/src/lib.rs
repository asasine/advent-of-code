//! Maximally generic graphs.

pub mod astar;
pub mod bfs;
mod capabilities;
mod edge_list;
mod into_control_flow;

#[cfg(test)]
mod test_support;

#[doc(hidden)]
pub mod doc_support;

pub use capabilities::{Edges, Graph, OutEdges, Vertices};
pub use edge_list::EdgeList;
pub use into_control_flow::IntoControlFlow;

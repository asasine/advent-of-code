//! Single-source breadth-first search over explicit or implicit graphs.
//!
//! Every edge counts as one hop, regardless of any weight stored in its descriptor.
//! Vertices are discovered in FIFO layers, so their distances and predecessors are
//! final at first discovery. Adjacency order breaks ties between shortest paths.

use core::{hash::Hash, ops::ControlFlow};
use std::collections::{HashMap, VecDeque};

use crate::{Graph, OutEdges, Vertices};

mod visitor;
pub use visitor::{
    Event, Visitor, on_examine_edge, on_examine_vertex, on_expanded_target, on_non_tree_edge,
    on_pending_target, on_tree_edge, on_vertex_discovered, on_vertex_finished,
    on_vertex_initialized,
};

/// Finds shortest hop distances from `start` using a FIFO queue.
///
/// Only [`OutEdges`] is required: edges are generated lazily through
/// [`OutEdges::out_edges`], and edge callbacks borrow the original descriptors.
/// The output contains only discovered vertices, with directly accessible properties.
/// No [`Visitor::vertex_initialized`] notifications are emitted.
/// Pass `&graph` instead of `graph` to reuse it after the search.
///
/// Every visitor callback can stop the search immediately, returning partial output.
/// No later callbacks or additional neighbors are evaluated. An infinite graph may
/// require visitor-based termination. Stopping at discovery is sufficient to obtain
/// a shortest path to that vertex.
///
/// ```rust
/// # use graph::doc_support::get_graph;
/// # use graph::bfs::{search, on_vertex_discovered};
/// let output = search('A', get_graph(), on_vertex_discovered(|&v| v == 'C'));
/// let distance = output.vertices[&'C'].distance;
/// let predecessor = output.vertices[&'C'].predecessor;
/// ```
pub fn search<G>(
    start: G::Vertex,
    graph: G,
    visitor: impl Visitor<G::Vertex, G::Edge>,
) -> Output<G::Vertex>
where
    G: OutEdges,
    G::Vertex: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(&graph, visitor);
    let _ = searcher.run(start);
    Output {
        vertices: searcher
            .output
            .vertices
            .into_iter()
            .map(|(vertex, state)| {
                let VertexState::Discovered(properties) = state else {
                    unreachable!("search must not contain undiscovered vertices");
                };

                (vertex, properties)
            })
            .collect(),
    }
}

/// Initializes every enumerated vertex, then searches from `start`.
///
/// This emits [`Visitor::vertex_initialized`] for each vertex from
/// [`Vertices::vertices`] and retains unreachable vertices as
/// [`VertexState::Undiscovered`]. It does not start additional traversals in
/// disconnected components. Newly encountered vertices need not have been enumerated.
///
/// Early termination preserves all preceding state changes. Stopping during
/// initialization returns only the initialized prefix without discovering `start`.
///
/// ```rust
/// # use graph::doc_support::get_graph;
/// # use graph::bfs::{search_all, VertexState};
/// let output = search_all('A', get_graph(), ());
/// for (vertex, state) in output.vertices {
///     match state {
///         VertexState::Undiscovered => println!("{vertex} is undiscovered"),
///         VertexState::Discovered(properties) => {
///             println!("{vertex}: {} hops", properties.distance);
///         }
///     }
/// }
/// ```
pub fn search_all<G>(
    start: G::Vertex,
    graph: G,
    visitor: impl Visitor<G::Vertex, G::Edge>,
) -> AllOutput<G::Vertex>
where
    G: OutEdges + Vertices,
    G::Vertex: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(&graph, visitor);
    let _ = searcher.run_all(start);
    searcher.output
}

struct Searcher<'g, G: Graph, Vis> {
    graph: &'g G,
    output: AllOutput<G::Vertex>,
    queue: VecDeque<G::Vertex>,
    visitor: Vis,
}

impl<'g, G, Vis> Searcher<'g, G, Vis>
where
    G: OutEdges,
    G::Vertex: Clone + Eq + Hash,
    Vis: Visitor<G::Vertex, G::Edge>,
{
    fn new(graph: &'g G, visitor: Vis) -> Self {
        Self {
            graph,
            output: Output {
                vertices: HashMap::new(),
            },
            queue: VecDeque::new(),
            visitor,
        }
    }

    fn run_all(&mut self, start: G::Vertex) -> ControlFlow<()>
    where
        G: Vertices,
    {
        for vertex in self.graph.vertices() {
            self.output
                .vertices
                .entry(vertex.clone())
                .or_insert(VertexState::Undiscovered);

            self.visitor.vertex_initialized(&vertex)?;
        }

        self.run(start)
    }

    fn run(&mut self, start: G::Vertex) -> ControlFlow<()> {
        let predecessor = start.clone();
        self.discover(start, predecessor, 0)?;
        while let Some(source) = self.queue.pop_front() {
            self.visitor.examine_vertex(&source)?;
            let VertexState::Discovered(properties) = &self.output.vertices[&source] else {
                unreachable!("An examined source must have been discovered");
            };

            let distance = properties.distance;
            for edge in self.graph.out_edges(&source) {
                self.examine_edge(&source, &edge, distance)?;
            }

            self.finish(&source)?;
        }
        ControlFlow::Continue(())
    }

    fn discover(
        &mut self,
        vertex: G::Vertex,
        predecessor: G::Vertex,
        distance: usize,
    ) -> ControlFlow<()> {
        self.output.vertices.insert(
            vertex.clone(),
            VertexState::Discovered(VertexProperties {
                predecessor,
                distance,
                status: SearchStatus::Pending,
            }),
        );

        self.visitor.vertex_discovered(&vertex)?;
        self.queue.push_back(vertex);
        ControlFlow::Continue(())
    }

    fn examine_edge(
        &mut self,
        source: &G::Vertex,
        edge: &G::Edge,
        distance: usize,
    ) -> ControlFlow<()> {
        self.visitor.examine_edge(edge)?;
        let target = self.graph.target(edge);
        if let Some(VertexState::Discovered(properties)) = self.output.vertices.get(&target) {
            let status = properties.status;
            self.visitor.non_tree_edge(edge)?;
            return match status {
                SearchStatus::Pending => self.visitor.pending_target(edge),
                SearchStatus::Expanded => self.visitor.expanded_target(edge),
            };
        }

        self.visitor.tree_edge(edge)?;
        let distance = distance.checked_add(1).expect("BFS path distance overflow");
        self.discover(target, source.clone(), distance)
    }

    fn finish(&mut self, vertex: &G::Vertex) -> ControlFlow<()> {
        let Some(VertexState::Discovered(properties)) = self.output.vertices.get_mut(vertex) else {
            unreachable!("A finished vertex must have been discovered");
        };

        properties.status = SearchStatus::Expanded;
        self.visitor.vertex_finished(vertex)
    }
}

/// Complete or partial discovered properties returned by [`search`].
///
/// [`AllOutput`] uses the same container with [`VertexState`] values so that
/// enumerated but undiscovered vertices can also be represented.
pub struct Output<V, P = VertexProperties<V>> {
    pub vertices: HashMap<V, P>,
}

/// The output of [`search_all`], including enumerated, undiscovered vertices.
pub type AllOutput<V> = Output<V, VertexState<V>>;

/// Whether a vertex has a known path from the start.
#[derive(Debug, PartialEq, Eq)]
pub enum VertexState<V> {
    /// Enumerated, but not discovered from the start.
    Undiscovered,
    /// A shortest path has been found.
    Discovered(VertexProperties<V>),
}

/// A shortest path to a discovered vertex.
#[derive(Debug, PartialEq, Eq)]
pub struct VertexProperties<V> {
    /// The preceding vertex on a shortest path; the start is its own predecessor.
    pub predecessor: V,
    /// The number of edges in a shortest path from the start.
    pub distance: usize,
    pub status: SearchStatus,
}

/// Whether expansion of a discovered vertex has finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStatus {
    /// Discovered but not fully expanded, including a vertex currently being examined.
    Pending,

    /// All outgoing edges have been examined.
    Expanded,
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use super::*;
    use crate::{EdgeList, test_support::TrackedGraph};

    /// Rejecting an already discovered neighbor does not clone its descriptor
    /// or enqueue it again.
    #[test]
    fn owned_non_copy_descriptors_are_not_cloned_for_rejected_neighbors() {
        let clones = Cell::new(0);
        let hashes = Cell::new(0);
        let graph = TrackedGraph::new(&clones, &hashes);
        let vertex = |id| graph.vertex(id);
        let mut searcher = Searcher::new(&graph, ());
        assert!(searcher.discover(vertex(0), vertex(0), 0).is_continue());
        clones.set(0);
        assert!(searcher.examine_edge(&vertex(0), &0, 0).is_continue());
        assert_eq!(clones.get(), 0);

        assert!(searcher.examine_edge(&vertex(0), &1, 0).is_continue());
        assert_eq!(clones.get(), 2, "Retain only the map key and predecessor");
        clones.set(0);
        assert!(searcher.examine_edge(&vertex(0), &1, 0).is_continue());
        assert_eq!(clones.get(), 0);
        assert_eq!(searcher.queue.len(), 2, "Do not enqueue duplicate targets");
    }

    /// A new target must check for hop-count overflow, but an already
    /// discovered target does not need its distance recomputed.
    #[test]
    #[should_panic(expected = "BFS path distance overflow")]
    fn hop_distance_overflow_is_checked_only_when_discovering_a_new_target() {
        let graph = EdgeList::from_vertex_pairs([('S', 'S'), ('S', 'A')]);
        let mut searcher = Searcher::new(&graph, ());
        assert!(searcher.discover('S', 'S', usize::MAX).is_continue());
        assert!(
            searcher
                .examine_edge(&'S', &('S', 'S'), usize::MAX)
                .is_continue()
        );
        let _ = searcher.examine_edge(&'S', &('S', 'A'), usize::MAX);
    }
}

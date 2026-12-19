use crate::{Graph, OutEdges, Vertices};
use core::{cmp::Reverse, hash::Hash, ops::ControlFlow};
use std::collections::{HashMap, HashSet, binary_heap::BinaryHeap, hash_map::Entry};

mod visitor;

pub use visitor::{
    Event, Visitor, on_edge_not_relaxed, on_edge_relaxed, on_examine_edge, on_examine_vertex,
    on_target_rediscovered, on_vertex_discovered, on_vertex_finished, on_vertex_initialized,
};

/// The [A* Algorithm](https://en.wikipedia.org/wiki/A%2A_search_algorithm) is a search guided by a
/// heuristic function.
///
/// A* is particularly useful for searching implicit graphs. These are graphs that are not completely
/// known at the beginning of the search. When a vertex is visited, its edges are generated with
/// [`OutEdges::out_edges`]. The weight function and edge visitor callbacks receive those edge
/// descriptors, so parallel edges can have different weights. Vertex state is initialized lazily
/// without invoking [`Visitor::vertex_initialized`]. The output contains only discovered vertices,
/// with directly accessible [`VertexProperties`].
/// The discovered-state map is returned directly, without rebuilding it at completion.
/// Use [`search_all`] to initialize all enumerated vertices before traversal, ensuring
/// all vertices are encountered.
/// Pass `&graph` instead of `graph` to reuse it after the search.
///
/// Any visitor callback can stop the search immediately and return the
/// partial output. Updates preceding that callback are preserved and vertices may remain open.
/// No further callbacks are invoked. An infinite graph may require visitor-based termination.
pub fn search<G>(
    start: G::Vertex,
    graph: G,
    h: impl FnMut(&G::Vertex) -> usize,
    w: impl FnMut(&G::Edge) -> usize,
    visitor: impl Visitor<G::Vertex, G::Edge>,
) -> Output<G::Vertex>
where
    G: OutEdges,
    G::Vertex: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(&graph, h, w, visitor);
    let _ = searcher.run(start);
    searcher.output
}

/// Runs A* after initializing every vertex returned by [`Vertices::vertices`].
///
/// Unlike [`search`], this invokes [`Visitor::vertex_initialized`] during enumeration and includes
/// undiscovered enumerated vertices in the output as [`VertexState::Undiscovered`].
/// Both functions share the same traversal and lazily initialize newly encountered vertices.
///
/// Any visitor callback can stop the search immediately. In particular, stopping during
/// initialization returns partially initialized output without starting traversal.
pub fn search_all<G>(
    start: G::Vertex,
    graph: G,
    h: impl FnMut(&G::Vertex) -> usize,
    w: impl FnMut(&G::Edge) -> usize,
    visitor: impl Visitor<G::Vertex, G::Edge>,
) -> AllOutput<G::Vertex>
where
    G: Vertices + OutEdges,
    G::Vertex: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(&graph, h, w, visitor);
    let _ = searcher.run_all(start);
    Output {
        vertices: searcher
            .output
            .vertices
            .into_iter()
            .map(|(vertex, properties)| (vertex, VertexState::Discovered(properties)))
            .chain(
                searcher
                    .undiscovered
                    .into_iter()
                    .map(|vertex| (vertex, VertexState::Undiscovered)),
            )
            .collect(),
    }
}

struct Searcher<'g, G: Graph, H, W, Vis> {
    graph: &'g G,
    output: Output<G::Vertex>,
    /// Enumerated vertices not yet discovered; stays empty for implicit search.
    undiscovered: HashSet<G::Vertex>,
    queue: BinaryHeap<Reverse<QueueEntry<G::Vertex, usize>>>,
    h: H,
    w: W,
    visitor: Vis,
}

impl<'g, G, H, W, Vis> Searcher<'g, G, H, W, Vis>
where
    G: OutEdges,
    G::Vertex: Clone + Eq + Hash,
    H: FnMut(&G::Vertex) -> usize,
    W: FnMut(&G::Edge) -> usize,
    Vis: Visitor<G::Vertex, G::Edge>,
{
    fn new(graph: &'g G, h: H, w: W, visitor: Vis) -> Self {
        Self {
            graph,
            output: Output {
                vertices: HashMap::new(),
            },
            undiscovered: HashSet::new(),
            queue: BinaryHeap::new(),
            h,
            w,
            visitor,
        }
    }

    fn run_all(&mut self, start: G::Vertex) -> ControlFlow<()>
    where
        G: Vertices,
    {
        for vertex in self.graph.vertices() {
            self.undiscovered.insert(vertex.clone());
            self.visitor.vertex_initialized(&vertex)?;
        }

        self.run(start)
    }

    fn run(&mut self, start: G::Vertex) -> ControlFlow<()> {
        self.discover_start(start)?;
        while let Some(Reverse(QueueEntry { entry: source, .. })) = self.queue.pop() {
            self.visitor.examine_vertex(&source)?;
            let distance = self.output.vertices[&source].distance;
            for edge in self.graph.out_edges(&source) {
                self.examine_edge(&source, &edge, distance)?;
            }

            self.finish(&source)?;
        }

        ControlFlow::Continue(())
    }

    fn discover_start(&mut self, start: G::Vertex) -> ControlFlow<()> {
        let cost = (self.h)(&start);

        // check for empty first to avoid a hash if possible
        if !self.undiscovered.is_empty() {
            self.undiscovered.remove(&start);
        }

        self.output.vertices.insert(
            start.clone(),
            VertexProperties {
                predecessor: start.clone(),
                distance: 0,
                cost,
                status: SearchStatus::Pending,
            },
        );

        self.enqueue(start.clone(), cost);
        self.visitor.vertex_discovered(&start)
    }

    fn examine_edge(
        &mut self,
        source: &G::Vertex,
        edge: &G::Edge,
        distance: usize,
    ) -> ControlFlow<()> {
        self.visitor.examine_edge(edge)?;
        let distance = distance
            .checked_add((self.w)(edge))
            .expect("A* path distance overflow");

        self.relax(source, edge, distance)
    }

    fn relax(&mut self, source: &G::Vertex, edge: &G::Edge, distance: usize) -> ControlFlow<()> {
        let target = self.graph.target(edge);
        let entry = self.output.vertices.entry(target);
        let previous_status = match &entry {
            Entry::Occupied(entry) => {
                let properties = entry.get();
                if distance >= properties.distance {
                    return self.visitor.edge_not_relaxed(edge);
                }

                Some(properties.status)
            }
            Entry::Vacant(_) => None,
        };

        let cost = distance
            .checked_add((self.h)(entry.key()))
            .expect("A* estimated total cost overflow");

        let target = entry
            .insert_entry(VertexProperties {
                predecessor: source.clone(),
                distance,
                cost,
                status: SearchStatus::Pending,
            })
            .key()
            .clone();

        // check for empty first to avoid a hash if possible
        if previous_status.is_none() && !self.undiscovered.is_empty() {
            self.undiscovered.remove(&target);
        }

        self.visitor.edge_relaxed(edge)?;
        match previous_status {
            None => self.visitor.vertex_discovered(&target)?,
            Some(SearchStatus::Expanded) => self.visitor.target_rediscovered(edge)?,
            Some(SearchStatus::Pending) => {}
        }

        self.enqueue(target, cost);
        ControlFlow::Continue(())
    }

    fn enqueue(&mut self, vertex: G::Vertex, cost: usize) {
        self.queue.push(Reverse(QueueEntry {
            entry: vertex,
            priority: cost,
        }));
    }

    fn finish(&mut self, vertex: &G::Vertex) -> ControlFlow<()> {
        self.output
            .vertices
            .get_mut(vertex)
            .expect("A finished vertex must have been discovered")
            .status = SearchStatus::Expanded;

        self.visitor.vertex_finished(vertex)
    }
}

/// The complete or partial vertex properties produced by [`search`].
///
/// The default value type exposes discovered vertex properties directly. [`AllOutput`] uses
/// [`VertexState`] instead to also represent enumerated, undiscovered vertices.
///
/// ```
/// # use graph::doc_support::{get_graph, h, w};
/// use graph::astar::{search, Output, VertexProperties};
///
/// let output: Output<char> = search('A', get_graph(), h, w, ());
/// let start: &VertexProperties<char> = &output.vertices[&'A'];
/// ```
#[derive(Debug, Clone)]
pub struct Output<V, P = VertexProperties<V>> {
    pub vertices: HashMap<V, P>,
}

/// The output of [`search_all`], including enumerated vertices that may remain undiscovered.
pub type AllOutput<V> = Output<V, VertexState<V>>;

/// Whether a vertex has a known path from the start.
#[derive(Debug, PartialEq, Eq)]
pub enum VertexState<V> {
    /// Enumerated by [`search_all`], but no path from the start is known yet.
    Undiscovered,

    /// A path has been found.
    Discovered(VertexProperties<V>),
}

/// Search properties for a vertex with a known path from the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VertexProperties<V> {
    pub predecessor: V,
    pub distance: usize,
    pub cost: usize,
    pub status: SearchStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStatus {
    /// Discovered, but expansion has not finished.
    Pending,
    /// Expansion has finished; a better path may reopen the vertex.
    Expanded,
}

struct QueueEntry<V, P> {
    entry: V,
    priority: P,
}

impl<V, P: PartialEq> PartialEq for QueueEntry<V, P> {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority
    }
}

impl<V, P: Eq> Eq for QueueEntry<V, P> {}

impl<V, P: PartialOrd> PartialOrd for QueueEntry<V, P> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.priority.partial_cmp(&other.priority)
    }
}

impl<V, P: Ord> Ord for QueueEntry<V, P> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority)
    }
}

impl<V, P: Hash> Hash for QueueEntry<V, P> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.priority.hash(state);
    }
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use super::*;
    use crate::{
        EdgeList,
        test_support::{TrackedGraph, TrackedVertex},
    };

    /// Relaxation hashes the target once per attempt, clones nothing for a
    /// rejected route, and clones only the predecessor and queued target on discovery.
    #[test]
    fn relaxation_clones_only_for_retained_vertex_ownership() {
        let clones = Cell::new(0);
        let hashes = Cell::new(0);
        let graph = TrackedGraph::new(&clones, &hashes);

        let vertex = |id| graph.vertex(id);
        let mut searcher = Searcher::new(&graph, |_| 0, |_| 1, ());
        assert!(searcher.discover_start(vertex(0)).is_continue());

        clones.set(0);
        hashes.set(0);
        assert!(searcher.relax(&vertex(0), &0, 1).is_continue());
        assert_eq!(clones.get(), 0, "Rejected targets must not be cloned");
        assert_eq!(hashes.get(), 1, "Rejected targets need only one lookup");

        hashes.set(0);
        assert!(searcher.relax(&vertex(0), &1, 1).is_continue());
        assert_eq!(hashes.get(), 1, "Discovery must reuse the target lookup");
        assert_eq!(
            clones.get(),
            2,
            "Discovery needs only a predecessor clone and a target shared by the map and queue"
        );

        hashes.set(0);
        assert!(searcher.relax(&vertex(0), &1, 0).is_continue());
        assert_eq!(hashes.get(), 1, "Improvement must reuse the target lookup");
    }

    /// Expansion looks up the source distance once regardless of its out-degree,
    /// and returning the implicit result does not hash the source again.
    #[test]
    fn source_distance_is_looked_up_once_per_expansion() {
        let hashes = [const { Cell::new(0) }; 4];
        let clones = [const { Cell::new(0) }; 4];
        let vertex = |id| TrackedVertex::new(id, &clones[id], &hashes[id]);

        let [hashes0, ..] = &hashes;

        let graph = EdgeList::from_vertex_pairs((1..=3).map(|id| (vertex(0), vertex(id))));
        let mut searcher = Searcher::new(&graph, |_| 0, |_| 1, ());
        // Growing the map would rehash the source independently of the search's lookups.
        searcher.output.vertices.reserve(4);
        hashes0.set(0);

        assert!(searcher.run(vertex(0)).is_continue());
        assert_eq!(
            hashes0.get(),
            3,
            "The source is hashed only for discovery, expansion, and finishing"
        );

        let graph = EdgeList::from_vertex_pairs([(vertex(0), vertex(1))]);
        hashes0.set(0);

        let output = search(vertex(0), graph, |_| 0, |_| 1, ());
        assert_eq!(output.vertices.len(), 2);
        assert_eq!(
            hashes0.get(),
            3,
            "Returning implicit output must not hash the source again"
        );
    }
}

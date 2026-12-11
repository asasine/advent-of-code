//! Single-source breadth-first search over explicit or implicit graphs.
//!
//! Every edge counts as one hop, regardless of any weight stored in its descriptor.
//! Vertices are discovered in FIFO layers, so their distances and predecessors are
//! final at first discovery. Adjacency order breaks ties between shortest paths.

use core::{hash::Hash, ops::ControlFlow};
use std::collections::{HashMap, VecDeque};

use crate::graph::{Graph, OutEdges, Vertices};

mod visitor;
pub use visitor::{
    Event, Visitor, on_examine_edge, on_examine_vertex, on_expanded_target, on_non_tree_edge,
    on_pending_target, on_tree_edge, on_vertex_discovered, on_vertex_finished,
    on_vertex_initialized,
};

/// Finds shortest hop distances from `start` using a FIFO queue.
///
/// Only [`OutEdges`] is required: neighbors are generated lazily through
/// [`OutEdges::adjacent_vertices`], and edge descriptors need not be endpoint tuples.
/// The output contains only discovered vertices, with directly accessible properties.
/// No [`Visitor::vertex_initialized`] notifications are emitted.
///
/// Every visitor callback can stop the search immediately, returning partial output.
/// No later callbacks or additional neighbors are evaluated. An infinite graph may
/// require visitor-based termination. Stopping at discovery is sufficient to obtain
/// a shortest path to that vertex.
///
/// ```rust
/// # use solutions::graph::doc_support::get_graph;
/// # use solutions::graph::bfs::{search, on_vertex_discovered};
/// let output = search('A', get_graph(), on_vertex_discovered(|&v| v == 'C'));
/// let distance = output.vertices[&'C'].distance;
/// let predecessor = output.vertices[&'C'].predecessor;
/// ```
pub fn search<G, V>(start: V, graph: G, visitor: impl Visitor<V>) -> Output<V>
where
    G: Graph<Vertex = V> + OutEdges,
    V: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(visitor);
    let _ = searcher.run(start, graph);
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
/// # use solutions::graph::doc_support::get_graph;
/// # use solutions::graph::bfs::{search_all, VertexState};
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
pub fn search_all<G, V>(start: V, graph: G, visitor: impl Visitor<V>) -> AllOutput<V>
where
    G: Graph<Vertex = V> + OutEdges + Vertices,
    V: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(visitor);
    let _ = searcher.run_all(start, graph);
    searcher.output
}

struct Searcher<V, Vis> {
    output: AllOutput<V>,
    queue: VecDeque<V>,
    visitor: Vis,
}

impl<V, Vis> Searcher<V, Vis>
where
    V: Clone + Eq + Hash,
    Vis: Visitor<V>,
{
    fn new(visitor: Vis) -> Self {
        Self {
            output: Output {
                vertices: HashMap::new(),
            },
            queue: VecDeque::new(),
            visitor,
        }
    }

    fn run_all<G>(&mut self, start: V, graph: G) -> ControlFlow<()>
    where
        G: Graph<Vertex = V> + OutEdges + Vertices,
    {
        for vertex in graph.vertices() {
            self.output
                .vertices
                .entry(vertex.clone())
                .or_insert(VertexState::Undiscovered);

            self.visitor.vertex_initialized(&vertex)?;
        }

        self.run(start, graph)
    }

    fn run<G>(&mut self, start: V, graph: G) -> ControlFlow<()>
    where
        G: Graph<Vertex = V> + OutEdges,
    {
        let predecessor = start.clone();
        self.discover(start, predecessor, 0)?;
        while let Some(source) = self.queue.pop_front() {
            self.visitor.examine_vertex(&source)?;
            let VertexState::Discovered(properties) = &self.output.vertices[&source] else {
                unreachable!("An examined source must have been discovered");
            };

            let distance = properties.distance;
            for target in graph.adjacent_vertices(&source) {
                self.examine_edge(&source, target, distance)?;
            }

            self.finish(&source)?;
        }
        ControlFlow::Continue(())
    }

    fn discover(&mut self, vertex: V, predecessor: V, distance: usize) -> ControlFlow<()> {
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

    fn examine_edge(&mut self, source: &V, target: V, distance: usize) -> ControlFlow<()> {
        self.visitor.examine_edge((source, &target))?;
        if let Some(VertexState::Discovered(properties)) = self.output.vertices.get(&target) {
            let status = properties.status;
            self.visitor.non_tree_edge((source, &target))?;
            return match status {
                SearchStatus::Pending => self.visitor.pending_target((source, &target)),
                SearchStatus::Expanded => self.visitor.expanded_target((source, &target)),
            };
        }

        self.visitor.tree_edge((source, &target))?;
        let distance = distance.checked_add(1).expect("BFS path distance overflow");
        self.discover(target, source.clone(), distance)
    }

    fn finish(&mut self, vertex: &V) -> ControlFlow<()> {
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

    /// All outgoing adjacency entries have been examined.
    Expanded,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::EdgeList;

    fn properties<V>(predecessor: V, distance: usize, status: SearchStatus) -> VertexProperties<V> {
        VertexProperties {
            predecessor,
            distance,
            status,
        }
    }

    #[test]
    fn unit_visitor_completes_search_and_search_all() {
        let graph =
            || EdgeList::new([('S', 'S'), ('S', 'A'), ('A', 'S')]).with_vertices(['S', 'A', 'U']);
        let output = search('S', graph(), ());
        assert_eq!(
            output.vertices,
            HashMap::from([
                ('S', properties('S', 0, SearchStatus::Expanded)),
                ('A', properties('S', 1, SearchStatus::Expanded)),
            ]),
        );

        let mut initialized = search_all('S', graph(), ());
        assert_eq!(
            initialized.vertices.remove(&'U'),
            Some(VertexState::Undiscovered),
        );
        assert_eq!(
            initialized.vertices,
            output
                .vertices
                .into_iter()
                .map(|(vertex, properties)| (vertex, VertexState::Discovered(properties)))
                .collect(),
        );
    }

    #[test]
    fn fifo_layers_find_shortest_paths_and_preserve_first_discovery_ties() {
        // S --> A --> C --> G     U
        // |           ^     ^
        // +---> B ----+-----+
        let mut expanded = Vec::new();
        let output = search(
            'S',
            EdgeList::new([
                ('S', 'A'),
                ('S', 'B'),
                ('A', 'C'),
                ('B', 'C'),
                ('B', 'G'),
                ('C', 'G'),
            ])
            .with_vertices(['S', 'A', 'B', 'C', 'G', 'U']),
            |event: Event<'_, char>| match event {
                Event::VertexInitialized(_) => panic!("search must not enumerate vertices"),
                Event::ExamineVertex(vertex) => expanded.push(*vertex),
                _ => {}
            },
        );

        assert_eq!(expanded, ['S', 'A', 'B', 'C', 'G']);
        assert_eq!(
            output.vertices,
            HashMap::from([
                ('S', properties('S', 0, SearchStatus::Expanded)),
                ('A', properties('S', 1, SearchStatus::Expanded)),
                ('B', properties('S', 1, SearchStatus::Expanded)),
                ('C', properties('A', 2, SearchStatus::Expanded)),
                ('G', properties('B', 2, SearchStatus::Expanded)),
            ]),
        );
    }

    #[test]
    fn search_all_retains_unreachable_vertices_and_discovers_unenumerated_vertices() {
        // S --> A --> B     U
        // Only A and U are enumerated.
        let mut initialized = Vec::new();
        let output = search_all(
            'S',
            EdgeList::new([('S', 'A'), ('A', 'B')]).with_vertices(['U', 'A']),
            on_vertex_initialized(|&vertex| {
                initialized.push(vertex);
            }),
        );

        assert_eq!(initialized, ['U', 'A']);
        assert_eq!(
            output.vertices,
            HashMap::from([
                (
                    'S',
                    VertexState::Discovered(properties('S', 0, SearchStatus::Expanded)),
                ),
                (
                    'A',
                    VertexState::Discovered(properties('S', 1, SearchStatus::Expanded)),
                ),
                (
                    'B',
                    VertexState::Discovered(properties('A', 2, SearchStatus::Expanded)),
                ),
                ('U', VertexState::Undiscovered),
            ]),
        );
    }

    const EVENT_VERTICES: &[char] = &['S', 'A', 'B', 'U'];
    const EVENT_EDGES: &[(char, char)] = &[
        ('S', 'S'),
        ('S', 'A'),
        ('S', 'A'),
        ('S', 'B'),
        ('A', 'S'),
        ('B', 'A'),
    ];

    fn stored_event(event: Event<'_, char>) -> Event<'static, char> {
        event.map(|value| {
            EVENT_VERTICES
                .iter()
                .find(|vertex| *vertex == value)
                .expect("Event vertices must belong to the fixture")
        })
    }

    fn expected_events() -> Vec<Event<'static, char>> {
        use Event::*;
        // S loops to itself, has two edges to A, and one to B.
        // A --> S and B --> A close cycles; U is isolated.
        vec![
            VertexInitialized(&'S'),
            VertexInitialized(&'A'),
            VertexInitialized(&'B'),
            VertexInitialized(&'U'),
            VertexDiscovered(&'S'),
            ExamineVertex(&'S'),
            ExamineEdge((&'S', &'S')),
            NonTreeEdge((&'S', &'S')),
            PendingTarget((&'S', &'S')),
            ExamineEdge((&'S', &'A')),
            TreeEdge((&'S', &'A')),
            VertexDiscovered(&'A'),
            ExamineEdge((&'S', &'A')),
            NonTreeEdge((&'S', &'A')),
            PendingTarget((&'S', &'A')),
            ExamineEdge((&'S', &'B')),
            TreeEdge((&'S', &'B')),
            VertexDiscovered(&'B'),
            VertexFinished(&'S'),
            ExamineVertex(&'A'),
            ExamineEdge((&'A', &'S')),
            NonTreeEdge((&'A', &'S')),
            ExpandedTarget((&'A', &'S')),
            VertexFinished(&'A'),
            ExamineVertex(&'B'),
            ExamineEdge((&'B', &'A')),
            NonTreeEdge((&'B', &'A')),
            ExpandedTarget((&'B', &'A')),
            VertexFinished(&'B'),
        ]
    }

    #[test]
    fn visitor_event_order_classifies_cycles_self_loops_and_parallel_edges() {
        let mut events = Vec::new();
        let output = search_all(
            'S',
            EdgeList::new(EVENT_EDGES.iter().copied())
                .with_vertices(EVENT_VERTICES.iter().copied()),
            |event: Event<'_, char>| events.push(stored_event(event)),
        );

        assert_eq!(events, expected_events());
        assert_eq!(
            output.vertices,
            HashMap::from([
                (
                    'S',
                    VertexState::Discovered(properties('S', 0, SearchStatus::Expanded)),
                ),
                (
                    'A',
                    VertexState::Discovered(properties('S', 1, SearchStatus::Expanded)),
                ),
                (
                    'B',
                    VertexState::Discovered(properties('S', 1, SearchStatus::Expanded)),
                ),
                ('U', VertexState::Undiscovered),
            ]),
        );
    }

    #[test]
    fn every_callback_can_stop_immediately_with_the_corresponding_partial_state() {
        use Event::*;
        let complete = expected_events();
        for stop_at in 0..complete.len() {
            let mut events = Vec::new();
            let output = search_all(
                'S',
                EdgeList::new(EVENT_EDGES.iter().copied())
                    .with_vertices(EVENT_VERTICES.iter().copied()),
                |event: Event<'_, char>| {
                    events.push(stored_event(event));
                    if events.len() == stop_at + 1 {
                        ControlFlow::Break(())
                    } else {
                        ControlFlow::Continue(())
                    }
                },
            );
            let prefix = &complete[..=stop_at];
            assert_eq!(events, prefix, "Stopped at {:?}", complete[stop_at]);

            let expected = EVENT_VERTICES
                .iter()
                .filter_map(|&vertex| {
                    let state = if prefix.contains(&VertexDiscovered(&vertex)) {
                        let status = if prefix.contains(&VertexFinished(&vertex)) {
                            SearchStatus::Expanded
                        } else {
                            SearchStatus::Pending
                        };
                        VertexState::Discovered(properties('S', usize::from(vertex != 'S'), status))
                    } else if prefix.contains(&VertexInitialized(&vertex)) {
                        VertexState::Undiscovered
                    } else {
                        return None;
                    };
                    Some((vertex, state))
                })
                .collect::<HashMap<_, _>>();
            assert_eq!(
                output.vertices, expected,
                "State after stopping at {:?}",
                complete[stop_at],
            );
        }
    }

    #[test]
    fn implicit_infinite_graph_supports_non_tuple_edges_and_stopping_at_discovery() {
        // 0 --> 1 --> 2 --> 3 --> ...
        struct NumberGraph;
        impl Graph for NumberGraph {
            type Vertex = usize;
            type Edge = usize;
        }
        impl OutEdges for NumberGraph {
            fn out_edges(&self, source: &usize) -> impl IntoIterator<Item = usize> {
                [source + 1]
            }

            fn source(&self, edge: &usize) -> usize {
                edge - 1
            }

            fn target(&self, edge: &usize) -> usize {
                *edge
            }
        }

        let mut discovered = Vec::new();
        let output = search(
            0,
            NumberGraph,
            on_vertex_discovered(|&vertex| {
                discovered.push(vertex);
                vertex == 5
            }),
        );

        assert_eq!(discovered, [0, 1, 2, 3, 4, 5]);
        assert_eq!(
            output.vertices,
            (0usize..=5)
                .map(|vertex| {
                    let status = if vertex < 4 {
                        SearchStatus::Expanded
                    } else {
                        SearchStatus::Pending
                    };
                    (vertex, properties(vertex.saturating_sub(1), vertex, status))
                })
                .collect(),
        );
    }

    #[test]
    fn early_stopping_does_not_evaluate_more_lazy_neighbors_or_create_target_state() {
        use core::cell::Cell;

        struct LazyGraph<'a>(&'a Cell<usize>);
        impl Graph for LazyGraph<'_> {
            type Vertex = usize;
            type Edge = usize;
        }
        impl OutEdges for LazyGraph<'_> {
            fn out_edges(&self, _: &usize) -> impl IntoIterator<Item = usize> {
                (1..=3).map(|_| panic!("Search must use the overridden adjacency iterator"))
            }

            fn source(&self, edge: &usize) -> usize {
                edge - 1
            }

            fn target(&self, edge: &usize) -> usize {
                *edge
            }

            fn adjacent_vertices(&self, _: &usize) -> impl IntoIterator<Item = usize> {
                (1..=3).inspect(|_| self.0.set(self.0.get() + 1))
            }
        }

        for stop in [
            Event::VertexDiscovered(&0),
            Event::ExamineVertex(&0),
            Event::ExamineEdge((&0, &1)),
            Event::TreeEdge((&0, &1)),
            Event::VertexDiscovered(&1),
        ] {
            let generated = Cell::new(0);
            let output = search(0, LazyGraph(&generated), |event: Event<'_, usize>| {
                event == stop
            });
            let mut expected = HashMap::from([(0, properties(0, 0, SearchStatus::Pending))]);
            if stop == Event::VertexDiscovered(&1) {
                expected.insert(1, properties(0, 1, SearchStatus::Pending));
            }
            assert_eq!(output.vertices, expected, "{stop:?}");
            let expected_generated = match stop {
                Event::VertexDiscovered(&0) | Event::ExamineVertex(&0) => 0,
                _ => 1,
            };
            assert_eq!(generated.get(), expected_generated, "{stop:?}");
        }
    }

    #[test]
    fn custom_visitors_can_use_defaults_and_optional_visitors_preserve_stopping() {
        struct StopAtTree;
        impl Visitor<char> for StopAtTree {
            fn tree_edge(&mut self, _: (&char, &char)) -> ControlFlow<()> {
                ControlFlow::Break(())
            }
        }

        let graph = || EdgeList::new([('S', 'A')]);
        let stopped = search('S', graph(), Some(StopAtTree));
        assert_eq!(
            stopped.vertices,
            HashMap::from([('S', properties('S', 0, SearchStatus::Pending))]),
        );
        let complete = search('S', graph(), None::<StopAtTree>);
        assert_eq!(
            complete.vertices,
            HashMap::from([
                ('S', properties('S', 0, SearchStatus::Expanded)),
                ('A', properties('S', 1, SearchStatus::Expanded)),
            ]),
        );
    }

    #[test]
    fn owned_non_copy_descriptors_are_not_cloned_for_rejected_neighbors() {
        use core::cell::Cell;

        #[derive(Debug)]
        struct Vertex<'a> {
            id: usize,
            clones: &'a Cell<usize>,
        }
        impl Clone for Vertex<'_> {
            fn clone(&self) -> Self {
                self.clones.set(self.clones.get() + 1);
                Self {
                    id: self.id,
                    clones: self.clones,
                }
            }
        }
        impl PartialEq for Vertex<'_> {
            fn eq(&self, other: &Self) -> bool {
                self.id == other.id
            }
        }
        impl Eq for Vertex<'_> {}
        impl Hash for Vertex<'_> {
            fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                self.id.hash(state);
            }
        }

        let clones = Cell::new(0);
        let vertex = |id| Vertex {
            id,
            clones: &clones,
        };
        let mut searcher = Searcher::new(());
        assert!(searcher.discover(vertex(0), vertex(0), 0).is_continue());
        clones.set(0);
        assert!(
            searcher
                .examine_edge(&vertex(0), vertex(0), 0)
                .is_continue()
        );
        assert_eq!(clones.get(), 0);

        assert!(
            searcher
                .examine_edge(&vertex(0), vertex(1), 0)
                .is_continue()
        );
        assert_eq!(clones.get(), 2, "Retain only the map key and predecessor");
        clones.set(0);
        assert!(
            searcher
                .examine_edge(&vertex(0), vertex(1), 0)
                .is_continue()
        );
        assert_eq!(clones.get(), 0);
        assert_eq!(searcher.queue.len(), 2, "Do not enqueue duplicate targets");
    }

    #[test]
    #[should_panic(expected = "BFS path distance overflow")]
    fn hop_distance_overflow_is_checked_only_when_discovering_a_new_target() {
        let mut searcher = Searcher::new(());
        assert!(searcher.discover('S', 'S', usize::MAX).is_continue());
        assert!(searcher.examine_edge(&'S', 'S', usize::MAX).is_continue());
        let _ = searcher.examine_edge(&'S', 'A', usize::MAX);
    }
}

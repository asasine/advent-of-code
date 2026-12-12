use crate::graph::{Graph, OutEdges, Vertices};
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
/// known at the beginning of the search. When a vertex is visited, its neighbors are generated with
/// [`OutEdges::adjacent_vertices`]. Vertex state is initialized lazily without invoking
/// [`Visitor::vertex_initialized`]. The output contains only discovered vertices, with directly
/// accessible [`VertexProperties`].
/// The discovered-state map is returned directly, without rebuilding it at completion.
/// Use [`search_all`] to initialize all enumerated vertices before traversal, ensuring
/// all vertices are encountered.
///
/// Any visitor callback can stop the search immediately and return the
/// partial output. Updates preceding that callback are preserved and vertices may remain open.
/// No further callbacks are invoked. An infinite graph may require visitor-based termination.
pub fn search<G, V>(
    start: V,
    graph: G,
    h: impl FnMut(&V) -> usize,
    w: impl FnMut((&V, &V)) -> usize,
    visitor: impl Visitor<V>,
) -> Output<V>
where
    G: Graph<Vertex = V> + OutEdges,
    V: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(h, w, visitor);
    let _ = searcher.run(start, graph);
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
pub fn search_all<G, V>(
    start: V,
    graph: G,
    h: impl FnMut(&V) -> usize,
    w: impl FnMut((&V, &V)) -> usize,
    visitor: impl Visitor<V>,
) -> AllOutput<V>
where
    G: Graph<Vertex = V> + Vertices + OutEdges,
    V: Clone + Eq + Hash,
{
    let mut searcher = Searcher::new(h, w, visitor);
    let _ = searcher.run_all(start, graph);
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

struct Searcher<V, H, W, Vis> {
    output: Output<V>,
    /// Enumerated vertices not yet discovered; stays empty for implicit search.
    undiscovered: HashSet<V>,
    queue: BinaryHeap<Reverse<QueueEntry<V, usize>>>,
    h: H,
    w: W,
    visitor: Vis,
}

impl<V, H, W, Vis> Searcher<V, H, W, Vis>
where
    V: Clone + Eq + Hash,
    H: FnMut(&V) -> usize,
    W: FnMut((&V, &V)) -> usize,
    Vis: Visitor<V>,
{
    fn new(h: H, w: W, visitor: Vis) -> Self {
        Self {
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

    fn run_all<G>(&mut self, start: V, graph: G) -> ControlFlow<()>
    where
        G: Graph<Vertex = V> + Vertices + OutEdges,
    {
        for vertex in graph.vertices() {
            self.undiscovered.insert(vertex.clone());

            self.visitor.vertex_initialized(&vertex)?;
        }

        self.run(start, graph)
    }

    fn run<G>(&mut self, start: V, graph: G) -> ControlFlow<()>
    where
        G: Graph<Vertex = V> + OutEdges,
    {
        self.discover_start(start)?;
        while let Some(Reverse(QueueEntry { entry: source, .. })) = self.queue.pop() {
            self.visitor.examine_vertex(&source)?;
            let distance = self.output.vertices[&source].distance;
            for target in graph.adjacent_vertices(&source) {
                self.examine_edge(&source, target, distance)?;
            }

            self.finish(&source)?;
        }

        ControlFlow::Continue(())
    }

    fn discover_start(&mut self, start: V) -> ControlFlow<()> {
        let cost = (self.h)(&start);
        self.undiscovered.remove(&start);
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

    fn examine_edge(&mut self, source: &V, target: V, distance: usize) -> ControlFlow<()> {
        self.visitor.examine_edge((source, &target))?;
        let distance = distance
            .checked_add((self.w)((source, &target)))
            .expect("A* path distance overflow");

        self.relax(source, target, distance)
    }

    fn relax(&mut self, source: &V, target: V, distance: usize) -> ControlFlow<()> {
        let entry = self.output.vertices.entry(target);
        let previous_status = match &entry {
            Entry::Occupied(entry) => {
                let properties = entry.get();
                if distance >= properties.distance {
                    return self.visitor.edge_not_relaxed((source, entry.key()));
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

        if previous_status.is_none() {
            self.undiscovered.remove(&target);
        }

        self.visitor.edge_relaxed((source, &target))?;
        match previous_status {
            None => self.visitor.vertex_discovered(&target)?,
            Some(SearchStatus::Expanded) => self.visitor.target_rediscovered((source, &target))?,
            Some(SearchStatus::Pending) => {}
        }

        self.enqueue(target, cost);
        ControlFlow::Continue(())
    }

    fn enqueue(&mut self, vertex: V, cost: usize) {
        self.queue.push(Reverse(QueueEntry {
            entry: vertex,
            priority: cost,
        }));
    }

    fn finish(&mut self, vertex: &V) -> ControlFlow<()> {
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
/// # use solutions::graph::doc_support::{get_graph, h, w};
/// use solutions::graph::astar::{search, Output, VertexProperties};
///
/// let output: Output<char> = search('A', get_graph(), h, w, ());
/// let start: &VertexProperties<char> = &output.vertices[&'A'];
/// ```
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
#[derive(Debug, PartialEq, Eq)]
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
    use super::*;
    use crate::graph::EdgeList;

    fn assert_vertices<V: Eq + Hash + core::fmt::Debug, const N: usize>(
        output: &Output<V>,
        expected: [(V, V, usize, usize, SearchStatus); N],
    ) {
        let expected = expected
            .into_iter()
            .map(|(vertex, predecessor, distance, cost, status)| {
                (
                    vertex,
                    VertexProperties {
                        predecessor,
                        distance,
                        cost,
                        status,
                    },
                )
            })
            .collect::<HashMap<_, _>>();
        assert_eq!(output.vertices, expected);
    }

    fn assert_all_vertices<V: Eq + Hash + core::fmt::Debug, const N: usize>(
        output: &AllOutput<V>,
        expected: [(V, V, usize, usize, SearchStatus); N],
    ) {
        let expected = expected
            .into_iter()
            .map(|(vertex, predecessor, distance, cost, status)| {
                (
                    vertex,
                    VertexState::Discovered(VertexProperties {
                        predecessor,
                        distance,
                        cost,
                        status,
                    }),
                )
            })
            .collect::<HashMap<_, _>>();
        assert_eq!(output.vertices, expected);
    }

    fn reached<'a, V: Eq + Hash>(output: &'a AllOutput<V>, vertex: &V) -> &'a VertexProperties<V> {
        match &output.vertices[vertex] {
            VertexState::Discovered(properties) => properties,
            VertexState::Undiscovered => panic!("Expected a known path"),
        }
    }

    struct ImplicitGraph<F>(F);

    impl<F> Graph for ImplicitGraph<F> {
        type Vertex = usize;
        type Edge = (usize, usize);
    }

    impl<F, E> OutEdges for ImplicitGraph<F>
    where
        F: Fn(&usize) -> E,
        E: IntoIterator<Item = Self::Edge>,
    {
        fn out_edges(&self, vertex: &Self::Vertex) -> impl IntoIterator<Item = Self::Edge> {
            (self.0)(vertex)
        }

        fn source(&self, edge: &Self::Edge) -> usize {
            edge.0
        }

        fn target(&self, edge: &Self::Edge) -> usize {
            edge.1
        }
    }

    struct TestGraph<'a, F> {
        vertices: &'a [char],
        out_edges: F,
    }

    impl<F> Graph for TestGraph<'_, F> {
        type Vertex = char;
        type Edge = (char, char);
    }

    impl<F> Vertices for TestGraph<'_, F> {
        fn vertices(&self) -> impl IntoIterator<Item = char> {
            self.vertices.into_iter().copied()
        }
    }

    impl<F, E> OutEdges for TestGraph<'_, F>
    where
        F: Fn(&char) -> E,
        E: IntoIterator<Item = Self::Edge>,
    {
        fn out_edges(&self, vertex: &Self::Vertex) -> impl IntoIterator<Item = Self::Edge> {
            (self.out_edges)(vertex)
        }

        fn source(&self, edge: &Self::Edge) -> char {
            edge.0
        }

        fn target(&self, edge: &Self::Edge) -> char {
            edge.1
        }
    }

    /// A visitor that records events and optionally stops at a matching event.
    fn stopping_visitor<'a, 'v: 'a>(
        vertices: &'v [char],
        stop_at: Option<Event<'v, char>>,
        events: &'a mut Vec<Event<'v, char>>,
    ) -> impl Visitor<char> + 'a {
        move |event: Event<'_, char>| {
            // Rebind short-lived callback references to the graph's stable vertex storage.
            let event = event.map(|value| {
                vertices
                    .iter()
                    .find(|vertex| *vertex == value)
                    .expect("Every event vertex must belong to the graph")
            });
            events.push(event);
            if stop_at == Some(event) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        }
    }

    /// Run [`search_all`] on a test graph defined by the vertices, edges, and heuristic function.
    ///
    /// Returns the search [`Output`] alongside the in-order expanded vertices.
    fn run(
        vertices: &[char],
        edges: &[(char, char, usize)],
        h: impl FnMut(&char) -> usize,
    ) -> (AllOutput<char>, Vec<char>) {
        let mut expanded = Vec::new();
        let output = search_all(
            'S',
            EdgeList::new(edges.iter().map(|&(source, target, _)| (source, target)))
                .with_vertices(vertices.iter().copied()),
            h,
            |(source, target)| {
                edges
                    .iter()
                    .find(|(from, to, _)| from == source && to == target)
                    .expect("Every neighbor must have an edge")
                    .2
            },
            on_examine_vertex(|vertex| {
                expanded.push(*vertex);
            }),
        );

        (output, expanded)
    }

    #[test]
    fn unit_visitor_completes_search_and_search_all() {
        let graph =
            || EdgeList::new([('S', 'S'), ('S', 'A'), ('A', 'S')]).with_vertices(['S', 'A', 'U']);
        let expected = [
            ('S', 'S', 0, 0, SearchStatus::Expanded),
            ('A', 'S', 1, 1, SearchStatus::Expanded),
        ];
        let output = search('S', graph(), |_| 0, |_| 1, ());
        assert_vertices(&output, expected);

        let mut output = search_all('S', graph(), |_| 0, |_| 1, ());
        assert_eq!(
            output.vertices.remove(&'U'),
            Some(VertexState::Undiscovered),
        );
        assert_all_vertices(&output, expected);
    }

    #[test]
    fn search_uses_lazy_adjacency_without_tuple_edges() {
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
                (1..=3).inspect(|_| {
                    self.0.set(self.0.get() + 1);
                })
            }
        }

        let generated = Cell::new(0);
        let mut examined = None;
        let output = search(
            0,
            LazyGraph(&generated),
            |_| 0,
            |_| 1,
            on_examine_edge(|(source, target): (&usize, &usize)| {
                examined = Some((*source, *target));
                true
            }),
        );

        assert_eq!(generated.get(), 1);
        assert_eq!(examined, Some((0, 1)));
        assert_vertices(&output, [(0, 0, 0, 0, SearchStatus::Pending)]);
    }

    #[test]
    fn relaxation_clones_only_for_retained_vertex_ownership() {
        use core::cell::Cell;

        #[derive(Debug)]
        struct TrackedVertex<'a> {
            id: usize,
            clones: &'a Cell<usize>,
            hashes: &'a Cell<usize>,
        }

        impl Clone for TrackedVertex<'_> {
            fn clone(&self) -> Self {
                self.clones.set(self.clones.get() + 1);
                Self {
                    id: self.id,
                    clones: self.clones,
                    hashes: self.hashes,
                }
            }
        }

        impl PartialEq for TrackedVertex<'_> {
            fn eq(&self, other: &Self) -> bool {
                self.id == other.id
            }
        }

        impl Eq for TrackedVertex<'_> {}

        impl Hash for TrackedVertex<'_> {
            fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                self.hashes.set(self.hashes.get() + 1);
                self.id.hash(state);
            }
        }

        let clones = Cell::new(0);
        let hashes = Cell::new(0);
        let vertex = |id| TrackedVertex {
            id,
            clones: &clones,
            hashes: &hashes,
        };
        let mut searcher = Searcher::new(|_: &TrackedVertex<'_>| 0, |_| 1, ());
        assert!(searcher.discover_start(vertex(0)).is_continue());

        clones.set(0);
        hashes.set(0);
        assert!(
            searcher
                .examine_edge(&vertex(0), vertex(0), 0)
                .is_continue()
        );
        assert_eq!(clones.get(), 0, "Rejected targets must not be cloned");
        assert_eq!(hashes.get(), 1, "Rejected targets need only one lookup");

        hashes.set(0);
        assert!(
            searcher
                .examine_edge(&vertex(0), vertex(1), 0)
                .is_continue()
        );
        assert_eq!(hashes.get(), 1, "Discovery must reuse the target lookup");
        assert_eq!(
            clones.get(),
            2,
            "Discovery needs only a predecessor clone and a target shared by the map and queue"
        );
        assert_eq!(searcher.output.vertices[&vertex(1)].distance, 1);

        hashes.set(0);
        assert!(searcher.relax(&vertex(0), vertex(1), 0).is_continue());
        assert_eq!(hashes.get(), 1, "Improvement must reuse the target lookup");
    }

    #[test]
    fn source_distance_is_looked_up_once_per_expansion() {
        use core::cell::Cell;

        #[derive(Clone, PartialEq, Eq)]
        struct Vertex<'a> {
            id: usize,
            source_hashes: &'a Cell<usize>,
        }

        impl Hash for Vertex<'_> {
            fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                if self.id == 0 {
                    self.source_hashes.set(self.source_hashes.get() + 1);
                }
                self.id.hash(state);
            }
        }

        let source_hashes = Cell::new(0);
        let vertex = |id| Vertex {
            id,
            source_hashes: &source_hashes,
        };
        let graph = EdgeList::new((1..=3).map(|id| (vertex(0), vertex(id))));
        let mut searcher = Searcher::new(|_: &Vertex<'_>| 0, |_| 1, ());
        searcher.output.vertices.reserve(4);
        source_hashes.set(0);

        assert!(searcher.run(vertex(0), graph).is_continue());
        assert_eq!(
            source_hashes.get(),
            3,
            "The source is hashed only for discovery, expansion, and finishing"
        );

        let graph = EdgeList::new([(vertex(0), vertex(1))]);
        source_hashes.set(0);
        let output = search(vertex(0), graph, |_| 0, |_| 1, ());
        assert_eq!(output.vertices.len(), 2);
        assert_eq!(
            source_hashes.get(),
            3,
            "Returning implicit output must not hash the source again"
        );
    }

    #[test]
    fn implicit_search_handles_cycles_and_reopening_without_initialization_events() {
        // 0 --3--> 1 --2--> 3
        // |        ^       |
        // 1        1       0
        // v        |       |
        // 2 -------+       +--> 0
        // h(2)=3; all other heuristics are zero.
        let mut discovered = Vec::new();
        let mut rediscovered = Vec::new();
        let mut expanded = Vec::new();
        let output = search(
            0,
            ImplicitGraph(|vertex: &usize| match vertex {
                0 => vec![(0, 0), (0, 1), (0, 2)],
                1 => vec![(1, 3)],
                2 => vec![(2, 1)],
                3 => vec![(3, 0)],
                _ => unreachable!(),
            }),
            |vertex| if *vertex == 2 { 3 } else { 0 },
            |edge| match edge {
                (0, 0) | (3, 0) => 0,
                (0, 1) => 3,
                (0, 2) | (2, 1) => 1,
                (1, 3) => 2,
                _ => unreachable!(),
            },
            |event: Event<'_, usize>| match event {
                Event::VertexInitialized(_) => {
                    panic!("Implicit search must not emit initialization")
                }
                Event::VertexDiscovered(vertex) => discovered.push(*vertex),
                Event::TargetRediscovered((source, target)) => {
                    rediscovered.push((*source, *target));
                }
                Event::ExamineVertex(vertex) => expanded.push(*vertex),
                _ => {}
            },
        );

        assert_eq!(discovered, [0, 1, 2, 3]);
        assert_eq!(rediscovered, [(2, 1)]);
        assert_eq!(&expanded[..4], [0, 1, 2, 1]);
        assert_vertices(
            &output,
            [
                (0, 0, 0, 0, SearchStatus::Expanded),
                (1, 2, 2, 2, SearchStatus::Expanded),
                (2, 0, 1, 4, SearchStatus::Expanded),
                (3, 1, 4, 4, SearchStatus::Expanded),
            ],
        );
    }

    #[test]
    fn implicit_search_can_stop_on_an_infinite_graph() {
        // 0 --1--> 1 --1--> 2 --1--> 3 --1--> ...
        let mut expanded = Vec::new();
        let output = search(
            0,
            ImplicitGraph(|vertex: &usize| {
                assert!(*vertex < 3, "The goal's neighbors must not be generated");
                core::iter::once((*vertex, *vertex + 1))
            }),
            |_| 0,
            |_| 1,
            |event: Event<'_, usize>| {
                match event {
                    Event::VertexInitialized(_) => panic!("Implicit search must not initialize"),
                    Event::ExamineVertex(vertex) => {
                        expanded.push(*vertex);
                        if *vertex == 3 {
                            return ControlFlow::Break(());
                        }
                    }
                    _ => {}
                }
                ControlFlow::Continue(())
            },
        );

        assert_eq!(expanded, [0, 1, 2, 3]);
        assert_vertices(
            &output,
            [
                (0, 0, 0, 0, SearchStatus::Expanded),
                (1, 0, 1, 1, SearchStatus::Expanded),
                (2, 1, 2, 2, SearchStatus::Expanded),
                (3, 2, 3, 3, SearchStatus::Pending),
            ],
        );
    }

    #[test]
    fn implicit_search_can_stop_before_creating_target_state() {
        // 0 --1--> 1
        let output = search(
            0,
            ImplicitGraph(|vertex: &usize| [(*vertex, *vertex + 1)]),
            |vertex| {
                assert_eq!(*vertex, 0, "Target heuristic must not be evaluated");
                0
            },
            |_| panic!("The edge weight must not be evaluated"),
            on_examine_edge(|_| ControlFlow::Break(())),
        );

        assert_vertices(&output, [(0, 0, 0, 0, SearchStatus::Pending)]);
    }

    #[test]
    fn maximum_distance_is_reachable_in_both_search_modes() {
        // S --usize::MAX--> G    U (isolated)
        for eager in [false, true] {
            let graph = EdgeList::new([('S', 'G')]).with_vertices(['S', 'G', 'U']);
            let mut discovered = Vec::new();
            let visitor = on_vertex_discovered(|vertex| discovered.push(*vertex));
            let expected = [
                ('S', 'S', 0, 0, SearchStatus::Expanded),
                ('G', 'S', usize::MAX, usize::MAX, SearchStatus::Expanded),
            ];
            if eager {
                let mut output: AllOutput<char> =
                    search_all('S', graph, |_| 0, |_| usize::MAX, visitor);
                assert_eq!(
                    output.vertices.remove(&'U'),
                    Some(VertexState::Undiscovered)
                );
                assert_all_vertices(&output, expected);
            } else {
                let output: Output<char> = search('S', graph, |_| 0, |_| usize::MAX, visitor);
                assert_eq!(output.vertices[&'G'].distance, usize::MAX);
                assert_vertices(&output, expected);
            }
            assert_eq!(discovered, ['S', 'G']);
        }
    }

    #[test]
    #[should_panic(expected = "A* path distance overflow")]
    fn overflowing_path_distance_is_rejected() {
        // 0 --usize::MAX--> 1 --1--> 2
        search(
            0,
            ImplicitGraph(|vertex: &usize| [(*vertex, *vertex + 1)]),
            |_| 0,
            |(source, _)| if *source == 0 { usize::MAX } else { 1 },
            (),
        );
    }

    #[test]
    #[should_panic(expected = "A* estimated total cost overflow")]
    fn overflowing_estimated_cost_is_rejected() {
        // 0 --usize::MAX--> 1 (h=1)
        search(
            0,
            ImplicitGraph(|vertex: &usize| [(*vertex, *vertex + 1)]),
            |vertex| if *vertex == 0 { 0 } else { 1 },
            |_| usize::MAX,
            (),
        );
    }

    #[test]
    fn visitor_can_stop_at_every_callback_and_preserve_partial_output() {
        // +---0----+
        // v        |
        // S --3--> A --2--> G
        // |        ^
        // 1        1
        // v        |
        // B -------+
        // h(B)=3; all other heuristics are zero.
        use Event::*;

        fn run_until(
            stop_at: Option<Event<'static, char>>,
            events: &mut Vec<Event<'static, char>>,
        ) -> AllOutput<char> {
            let edges = [
                ('S', 'A', 3),
                ('S', 'B', 1),
                ('A', 'G', 2),
                ('A', 'S', 0),
                ('B', 'A', 1),
            ];
            search_all(
                'S',
                EdgeList::new(edges.iter().map(|&(source, target, _)| (source, target)))
                    .with_vertices(['S', 'A', 'B', 'G']),
                |vertex| if *vertex == 'B' { 3 } else { 0 },
                |(source, target)| {
                    edges
                        .iter()
                        .find(|(from, to, _)| from == source && to == target)
                        .expect("Every neighbor must have an edge")
                        .2
                },
                stopping_visitor(&['S', 'A', 'B', 'G'], stop_at, events),
            )
        }
        let mut complete_events = Vec::new();
        let complete = run_until(None, &mut complete_events);
        assert_eq!(reached(&complete, &'G').distance, 4);
        assert!(complete.vertices.values().all(|state| matches!(
            state,
            VertexState::Discovered(VertexProperties {
                status: SearchStatus::Expanded,
                ..
            })
        )));

        for stop_at in [
            VertexInitialized(&'S'),
            VertexDiscovered(&'S'),
            ExamineVertex(&'S'),
            ExamineEdge((&'S', &'A')),
            EdgeRelaxed((&'S', &'A')),
            VertexDiscovered(&'A'),
            EdgeNotRelaxed((&'A', &'S')),
            TargetRediscovered((&'B', &'A')),
            VertexFinished(&'S'),
        ] {
            let mut events = Vec::new();
            let output = run_until(Some(stop_at), &mut events);
            let stop_index = complete_events
                .iter()
                .position(|event| *event == stop_at)
                .expect("The complete search must reach every stop point");
            assert_eq!(events, complete_events[..=stop_index], "{stop_at:?}");

            match stop_at {
                VertexInitialized(vertex) => {
                    assert_eq!(
                        output.vertices,
                        HashMap::from([(*vertex, VertexState::Undiscovered)])
                    );
                }
                VertexDiscovered(vertex) | ExamineVertex(vertex) => {
                    assert_eq!(
                        reached(&output, vertex).distance,
                        if *vertex == 'S' { 0 } else { 3 }
                    );
                    assert_eq!(reached(&output, vertex).status, SearchStatus::Pending);
                    assert_eq!(output.vertices[&'G'], VertexState::Undiscovered);
                }
                ExamineEdge((_, target)) => {
                    assert_eq!(output.vertices[target], VertexState::Undiscovered);
                }
                EdgeRelaxed((source, target)) | TargetRediscovered((source, target)) => {
                    let distance = if *source == 'S' { 3 } else { 2 };
                    assert_eq!(reached(&output, target).distance, distance);
                    assert_eq!(reached(&output, target).cost, distance);
                    assert_eq!(reached(&output, target).predecessor, *source);
                    assert_eq!(reached(&output, target).status, SearchStatus::Pending);
                }
                EdgeNotRelaxed((source, target)) => {
                    assert_eq!(reached(&output, target).distance, 0);
                    assert_eq!(reached(&output, target).predecessor, *target);
                    assert_eq!(reached(&output, source).status, SearchStatus::Pending);
                }
                VertexFinished(vertex) => {
                    assert_eq!(reached(&output, vertex).status, SearchStatus::Expanded);
                    assert_eq!(reached(&output, &'A').status, SearchStatus::Pending);
                    assert_eq!(reached(&output, &'B').status, SearchStatus::Pending);
                    assert_eq!(output.vertices[&'G'], VertexState::Undiscovered);
                }
            }
        }
    }

    #[test]
    fn visitor_events_follow_search_order_without_rediscovering_open_targets() {
        // S --10--> A
        // |         ^
        // 1         2
        // v         |
        // B --------+
        use Event::*;

        let mut events = Vec::new();
        let output = search_all(
            'S',
            EdgeList::new([('S', 'A'), ('S', 'B'), ('B', 'A')]).with_vertices(['S', 'A', 'B']),
            |_| 0,
            |edge| match edge {
                ('S', 'A') => 10,
                ('S', 'B') => 1,
                ('B', 'A') => 2,
                _ => unreachable!(),
            },
            stopping_visitor(&['S', 'A', 'B'], Some(VertexFinished(&'A')), &mut events),
        );

        assert_eq!(
            events,
            [
                VertexInitialized(&'S'),
                VertexInitialized(&'A'),
                VertexInitialized(&'B'),
                VertexDiscovered(&'S'),
                ExamineVertex(&'S'),
                ExamineEdge((&'S', &'A')),
                EdgeRelaxed((&'S', &'A')),
                VertexDiscovered(&'A'),
                ExamineEdge((&'S', &'B')),
                EdgeRelaxed((&'S', &'B')),
                VertexDiscovered(&'B'),
                VertexFinished(&'S'),
                ExamineVertex(&'B'),
                ExamineEdge((&'B', &'A')),
                EdgeRelaxed((&'B', &'A')),
                VertexFinished(&'B'),
                ExamineVertex(&'A'),
                VertexFinished(&'A'),
            ]
        );
        assert_eq!(reached(&output, &'A').distance, 3);
        assert_eq!(reached(&output, &'A').predecessor, 'B');
        assert!(output.vertices.values().all(|state| matches!(
            state,
            VertexState::Discovered(VertexProperties {
                status: SearchStatus::Expanded,
                ..
            })
        )));
    }

    #[test]
    fn stopping_at_goal_does_not_generate_its_neighbors() {
        // S --2--> G --1--> X
        // |
        // 5
        // v
        // A
        use Event::*;

        let mut events = Vec::new();
        let output = search_all(
            'S',
            TestGraph {
                vertices: &['S', 'G', 'A', 'X'],
                out_edges: |source: &char| {
                    assert_eq!(
                        *source, 'S',
                        "Only the start's neighbors should be generated"
                    );
                    [('S', 'G'), ('S', 'A')]
                },
            },
            |_| 0,
            |edge| match edge {
                ('S', 'G') => 2,
                ('S', 'A') => 5,
                _ => panic!("No other edge should be evaluated"),
            },
            stopping_visitor(
                &['S', 'G', 'A', 'X'],
                Some(ExamineVertex(&'G')),
                &mut events,
            ),
        );

        assert_eq!(events.last(), Some(&ExamineVertex(&'G')));
        assert!(!events.contains(&VertexFinished(&'G')));
        assert!(!events.contains(&ExamineVertex(&'A')));
        assert_eq!(reached(&output, &'G').distance, 2);
        assert_eq!(reached(&output, &'G').cost, 2);
        assert_eq!(reached(&output, &'G').predecessor, 'S');
        assert_eq!(reached(&output, &'S').status, SearchStatus::Expanded);
        assert_eq!(reached(&output, &'G').status, SearchStatus::Pending);
        assert_eq!(reached(&output, &'A').status, SearchStatus::Pending);
        assert_eq!(output.vertices[&'X'], VertexState::Undiscovered);
    }

    #[test]
    fn stopping_during_initialization_does_not_discover_start() {
        // S    A    B (isolated)
        use Event::*;

        let mut events = Vec::new();
        let output = search_all(
            'S',
            TestGraph {
                vertices: &['S', 'A', 'B'],
                out_edges: |_: &char| -> [(char, char); 0] {
                    panic!("Neighbors must not be generated")
                },
            },
            |_| panic!("The heuristic must not be evaluated"),
            |_| panic!("Edge weights must not be evaluated"),
            stopping_visitor(&['S', 'A', 'B'], Some(VertexInitialized(&'A')), &mut events),
        );

        assert_eq!(events, [VertexInitialized(&'S'), VertexInitialized(&'A')]);
        assert_eq!(
            output.vertices,
            HashMap::from([
                ('S', VertexState::Undiscovered),
                ('A', VertexState::Undiscovered)
            ])
        );
    }

    #[test]
    fn stopping_before_edge_evaluation_does_not_compute_weight_or_relax_target() {
        // S --2--> A
        // |
        // 3
        // v
        // B
        use Event::*;

        let mut events = Vec::new();
        let output = search_all(
            'S',
            EdgeList::new([('S', 'A'), ('S', 'B')]).with_vertices(['S', 'A', 'B']),
            |vertex| {
                assert_eq!(*vertex, 'S', "No target heuristic should be evaluated");
                0
            },
            |_| panic!("Edge weights must not be evaluated"),
            stopping_visitor(
                &['S', 'A', 'B'],
                Some(ExamineEdge((&'S', &'A'))),
                &mut events,
            ),
        );

        assert_eq!(
            events,
            [
                VertexInitialized(&'S'),
                VertexInitialized(&'A'),
                VertexInitialized(&'B'),
                VertexDiscovered(&'S'),
                ExamineVertex(&'S'),
                ExamineEdge((&'S', &'A')),
            ]
        );
        assert_eq!(reached(&output, &'S').status, SearchStatus::Pending);
        for vertex in ['A', 'B'] {
            assert_eq!(output.vertices[&vertex], VertexState::Undiscovered);
        }
    }

    #[test]
    fn start_only() {
        // S (h=7)
        let (output, expanded) = run(&['S'], &[], |_| 7);

        assert_all_vertices(&output, [('S', 'S', 0, 7, SearchStatus::Expanded)]);
        assert_eq!(expanded, ['S']);
    }

    #[test]
    fn unreachable_vertices_remain_unvisited() {
        // S --2--> A    U (isolated)
        let (output, expanded) = run(&['S', 'A', 'U'], &[('S', 'A', 2)], |_| 0);

        assert_eq!(output.vertices[&'U'], VertexState::Undiscovered);
        assert_eq!(reached(&output, &'S').status, SearchStatus::Expanded);
        assert_eq!(reached(&output, &'A').status, SearchStatus::Expanded);
        assert_eq!(expanded, ['S', 'A']);
    }

    #[test]
    fn simple_path_accumulates_weights_and_heuristics() {
        // S --2--> A --3--> B
        // h: 5     3       0
        let (output, _) = run(
            &['S', 'A', 'B'],
            &[('S', 'A', 2), ('A', 'B', 3)],
            |vertex| match vertex {
                'S' => 5,
                'A' => 3,
                'B' => 0,
                _ => unreachable!(),
            },
        );

        assert_all_vertices(
            &output,
            [
                ('S', 'S', 0, 5, SearchStatus::Expanded),
                ('A', 'S', 2, 5, SearchStatus::Expanded),
                ('B', 'A', 5, 5, SearchStatus::Expanded),
            ],
        );
    }

    #[test]
    fn cheaper_indirect_route_updates_distance_and_predecessor() {
        // S --10--> A
        // |         ^
        // 1         2
        // v         |
        // B --------+
        let (output, _) = run(
            &['S', 'A', 'B'],
            &[('S', 'A', 10), ('S', 'B', 1), ('B', 'A', 2)],
            |_| 0,
        );

        assert_eq!(reached(&output, &'A').distance, 3);
        assert_eq!(reached(&output, &'A').cost, 3);
        assert_eq!(reached(&output, &'A').predecessor, 'B');
        assert_eq!(reached(&output, &'B').predecessor, 'S');
    }

    #[test]
    fn expands_by_distance_plus_heuristic() {
        // S --1--> A (h=5)
        // |
        // 2
        // v
        // B (h=0)
        let (_, expanded) = run(
            &['S', 'A', 'B'],
            &[('S', 'A', 1), ('S', 'B', 2)],
            |vertex| if *vertex == 'A' { 5 } else { 0 },
        );

        assert_eq!(expanded, ['S', 'B', 'A']);
    }

    #[test]
    fn reopens_finished_vertex_and_improves_descendants() {
        // S --3--> A --2--> G
        // |        ^
        // 1        1
        // v        |
        // B -------+
        // h(B)=3; all other heuristics are zero.
        let (output, expanded) = run(
            &['S', 'A', 'B', 'G'],
            &[('S', 'A', 3), ('S', 'B', 1), ('B', 'A', 1), ('A', 'G', 2)],
            |vertex| if *vertex == 'B' { 3 } else { 0 },
        );

        assert_eq!(&expanded[..4], ['S', 'A', 'B', 'A']);
        assert_eq!(reached(&output, &'A').distance, 2);
        assert_eq!(reached(&output, &'G').distance, 4);
        assert_eq!(reached(&output, &'A').cost, 2);
        assert_eq!(reached(&output, &'G').cost, 4);
        assert_eq!(reached(&output, &'A').predecessor, 'B');
        assert_eq!(reached(&output, &'G').predecessor, 'A');
        assert!(output.vertices.values().all(|state| matches!(
            state,
            VertexState::Discovered(VertexProperties {
                status: SearchStatus::Expanded,
                ..
            })
        )));
    }

    #[test]
    fn zero_weight_cycles_and_self_loops_do_not_replace_equal_cost_paths() {
        // S --0--> A --0--> B --2--> G
        // ^        ^        |
        // |        +---0----+
        // +--------0--------+
        // S --0--> S (self-loop)
        let (output, expanded) = run(
            &['S', 'A', 'B', 'G'],
            &[
                ('S', 'S', 0),
                ('S', 'A', 0),
                ('A', 'B', 0),
                ('B', 'S', 0),
                ('B', 'A', 0),
                ('B', 'G', 2),
            ],
            |_| 0,
        );

        assert_all_vertices(
            &output,
            [
                ('S', 'S', 0, 0, SearchStatus::Expanded),
                ('A', 'S', 0, 0, SearchStatus::Expanded),
                ('B', 'A', 0, 0, SearchStatus::Expanded),
                ('G', 'B', 2, 2, SearchStatus::Expanded),
            ],
        );
        assert_eq!(expanded, ['S', 'A', 'B', 'G']);
    }

    #[test]
    fn equal_cost_alternatives_preserve_first_predecessor() {
        // S --1--> A
        // |        |
        // 1        1
        // v        v
        // B --1--> G
        let (output, expanded) = run(
            &['S', 'A', 'B', 'G'],
            &[('S', 'A', 1), ('S', 'B', 1), ('A', 'G', 1), ('B', 'G', 1)],
            |_| 0,
        );

        let distances = output
            .vertices
            .iter()
            .map(|(vertex, _)| (*vertex, reached(&output, vertex).distance))
            .collect::<HashMap<_, _>>();
        assert_eq!(
            distances,
            HashMap::from([('S', 0), ('A', 1), ('B', 1), ('G', 2)])
        );
        let predecessor = reached(&output, &'G').predecessor;
        assert!(matches!(predecessor, 'A' | 'B'));
        assert_eq!(predecessor, expanded[1]);
        assert_eq!(reached(&output, &predecessor).predecessor, 'S');
        assert_eq!(reached(&output, &'S').predecessor, 'S');
    }

    #[test]
    fn stale_queue_entries_do_not_restore_outdated_paths() {
        // +------------20----------> G
        // |                          ^
        // S --10--> A -------1-------+
        // |         ^
        // 1         2
        // v         |
        // B --------+
        let (output, _) = run(
            &['S', 'A', 'B', 'G'],
            &[
                ('S', 'A', 10),
                ('S', 'B', 1),
                ('S', 'G', 20),
                ('B', 'A', 2),
                ('A', 'G', 1),
            ],
            |_| 0,
        );

        assert_all_vertices(
            &output,
            [
                ('S', 'S', 0, 0, SearchStatus::Expanded),
                ('A', 'B', 3, 3, SearchStatus::Expanded),
                ('B', 'S', 1, 1, SearchStatus::Expanded),
                ('G', 'A', 4, 4, SearchStatus::Expanded),
            ],
        );
    }
}

use core::{cmp::Reverse, hash::Hash, ops::ControlFlow};
use std::collections::{HashMap, binary_heap::BinaryHeap};

#[doc(hidden)]
pub mod doc_support;
mod visitor;
pub use visitor::{
    Event, IntoControlFlow, Visitor, on_edge_not_relaxed, on_edge_relaxed, on_examine_edge,
    on_examine_vertex, on_target_rediscovered, on_vertex_discovered, on_vertex_finished,
    on_vertex_initialized,
};

use crate::graph::{Graph, OutEdges, Vertices};

/// The [A* Algorithm](https://en.wikipedia.org/wiki/A%2A_search_algorithm) is a search guided by a
/// heuristic function.
///
/// A* is particularly useful for searching implicit graphs. These are graphs that are not completely
/// known at the beginning of the search. When a vertex is visited, its neighbors are generated with
/// [`OutEdges::out_edges`]. To search such a graph, return [`empty()`](core::iter::empty) from the
/// [`Vertices::vertices`] method.
///
/// Any visitor callback can return [`ControlFlow::Break`] to stop immediately and return the
/// partial output. Updates preceding that callback are preserved; initialization may be incomplete
/// and vertices may remain gray. No further callbacks are invoked.
pub fn search<G, V>(
    start: V,
    graph: G,
    h: impl FnMut(&V) -> usize,
    w: impl FnMut((&V, &V)) -> usize,
    visitor: impl Visitor<V>,
) -> Output<V>
where
    G: Graph<Vertex = V, Edge = (V, V)> + Vertices + OutEdges,
    V: Clone + Eq + Hash,
{
    let mut searcher = Searcher {
        output: Output {
            predecessors: HashMap::new(),
            costs: HashMap::new(),
            distances: HashMap::new(),
            colors: HashMap::new(),
        },
        queue: BinaryHeap::new(),
        h,
        w,
        visitor,
    };
    let _ = searcher.run(start, graph);
    searcher.output
}

struct Searcher<V, H, W, Vis> {
    output: Output<V>,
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
    fn run<G>(&mut self, start: V, graph: G) -> ControlFlow<()>
    where
        G: Graph<Vertex = V, Edge = (V, V)> + Vertices + OutEdges,
    {
        for vertex in graph.vertices() {
            self.initialize(vertex)?;
        }

        self.discover_start(start)?;
        while let Some(Reverse(QueueEntry { entry: source, .. })) = self.queue.pop() {
            self.visitor.examine_vertex(&source)?;
            for (_, target) in graph.out_edges(&source) {
                self.examine_edge(&source, &target)?;
            }

            self.finish(&source)?;
        }
        ControlFlow::Continue(())
    }

    fn initialize(&mut self, vertex: V) -> ControlFlow<()> {
        self.output.distances.insert(vertex.clone(), usize::MAX);
        self.output.costs.insert(vertex.clone(), usize::MAX);
        self.output.colors.insert(vertex.clone(), Color::White);
        self.output
            .predecessors
            .insert(vertex.clone(), vertex.clone());
        self.visitor.vertex_initialized(&vertex)
    }

    fn discover_start(&mut self, start: V) -> ControlFlow<()> {
        self.output.colors.insert(start.clone(), Color::Gray);
        self.output.distances.insert(start.clone(), 0);
        self.output.costs.insert(start.clone(), (self.h)(&start));
        self.enqueue(&start);
        self.visitor.vertex_discovered(&start)
    }

    fn examine_edge(&mut self, source: &V, target: &V) -> ControlFlow<()> {
        self.visitor.examine_edge((source, target))?;
        let distance = (self.w)((source, target)) + self.output.distances[source];
        if distance < self.output.distances[target] {
            self.relax(source, target, distance)
        } else {
            self.visitor.edge_not_relaxed((source, target))
        }
    }

    fn relax(&mut self, source: &V, target: &V, distance: usize) -> ControlFlow<()> {
        self.output.distances.insert(target.clone(), distance);
        self.output
            .costs
            .insert(target.clone(), distance + (self.h)(target));

        self.output
            .predecessors
            .insert(target.clone(), source.clone());

        let prev_color = self
            .output
            .colors
            .insert(target.clone(), Color::Gray)
            .unwrap();

        self.visitor.edge_relaxed((source, target))?;
        match prev_color {
            Color::White => self.visitor.vertex_discovered(target)?,
            Color::Black => self.visitor.target_rediscovered((source, target))?,
            Color::Gray => {}
        }

        self.enqueue(target);
        ControlFlow::Continue(())
    }

    fn enqueue(&mut self, vertex: &V) {
        self.queue.push(Reverse(QueueEntry {
            entry: vertex.clone(),
            priority: self.output.costs[vertex],
        }));
    }

    fn finish(&mut self, vertex: &V) -> ControlFlow<()> {
        self.output.colors.insert(vertex.clone(), Color::Black);
        self.visitor.vertex_finished(vertex)
    }
}

pub struct Output<V> {
    pub predecessors: HashMap<V, V>,
    pub costs: HashMap<V, usize>,
    pub distances: HashMap<V, usize>,
    pub colors: HashMap<V, Color>,
}

pub enum Color {
    White,
    Gray,
    Black,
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
        E: IntoIterator<Item = (char, char)>,
    {
        fn out_edges(&self, vertex: &char) -> impl IntoIterator<Item = (char, char)> {
            (self.out_edges)(vertex)
        }

        fn source(&self, edge: &(char, char)) -> char {
            edge.0
        }

        fn target(&self, edge: &(char, char)) -> char {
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
            use Event::*;

            // Rebind short-lived callback references to the graph's stable vertex storage.
            let vertex = |value: &char| {
                vertices
                    .iter()
                    .find(|vertex| *vertex == value)
                    .expect("Every event vertex must belong to the graph")
            };
            let event = match event {
                VertexInitialized(v) => VertexInitialized(vertex(v)),
                VertexDiscovered(v) => VertexDiscovered(vertex(v)),
                ExamineVertex(v) => ExamineVertex(vertex(v)),
                ExamineEdge((s, t)) => ExamineEdge((vertex(s), vertex(t))),
                EdgeRelaxed((s, t)) => EdgeRelaxed((vertex(s), vertex(t))),
                EdgeNotRelaxed((s, t)) => EdgeNotRelaxed((vertex(s), vertex(t))),
                TargetRediscovered((s, t)) => TargetRediscovered((vertex(s), vertex(t))),
                VertexFinished(v) => VertexFinished(vertex(v)),
            };
            events.push(event);
            if stop_at == Some(event) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        }
    }

    /// Run [`search`] on a test graph defined by the vertices, edges, and heuristic function.
    ///
    /// Returns the search [`Output`] alongside the in-order expanded vertices.
    fn run(
        vertices: &[char],
        edges: &[(char, char, usize)],
        h: impl FnMut(&char) -> usize,
    ) -> (Output<char>, Vec<char>) {
        let mut expanded = Vec::new();
        let output = search(
            'S',
            TestGraph {
                vertices,
                out_edges: |source: &char| {
                    let source = *source;
                    edges
                        .iter()
                        .filter(move |(from, _, _)| *from == source)
                        .map(|(from, to, _)| (*from, *to))
                },
            },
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
        ) -> Output<char> {
            let edges = [
                ('S', 'A', 3),
                ('S', 'B', 1),
                ('A', 'G', 2),
                ('A', 'S', 0),
                ('B', 'A', 1),
            ];
            search(
                'S',
                TestGraph {
                    vertices: &['S', 'A', 'B', 'G'],
                    out_edges: |source: &char| {
                        let source = *source;
                        edges
                            .iter()
                            .filter(move |(from, _, _)| *from == source)
                            .map(|(from, to, _)| (*from, *to))
                    },
                },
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
        assert_eq!(complete.distances[&'G'], 4);
        assert!(
            complete
                .colors
                .values()
                .all(|color| matches!(color, Color::Black))
        );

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
                    assert_eq!(output.distances, HashMap::from([(*vertex, usize::MAX)]));
                    assert_eq!(output.costs, HashMap::from([(*vertex, usize::MAX)]));
                    assert_eq!(output.predecessors, HashMap::from([(*vertex, *vertex)]));
                    assert!(matches!(output.colors[vertex], Color::White));
                }
                VertexDiscovered(vertex) | ExamineVertex(vertex) => {
                    assert_eq!(output.distances[vertex], if *vertex == 'S' { 0 } else { 3 });
                    assert!(matches!(output.colors[vertex], Color::Gray));
                    assert_eq!(output.distances[&'G'], usize::MAX);
                }
                ExamineEdge((_, target)) => {
                    assert_eq!(output.distances[target], usize::MAX);
                    assert_eq!(output.predecessors[target], *target);
                    assert!(matches!(output.colors[target], Color::White));
                }
                EdgeRelaxed((source, target)) | TargetRediscovered((source, target)) => {
                    let distance = if *source == 'S' { 3 } else { 2 };
                    assert_eq!(output.distances[target], distance);
                    assert_eq!(output.costs[target], distance);
                    assert_eq!(output.predecessors[target], *source);
                    assert!(matches!(output.colors[target], Color::Gray));
                }
                EdgeNotRelaxed((source, target)) => {
                    assert_eq!(output.distances[target], 0);
                    assert_eq!(output.predecessors[target], *target);
                    assert!(matches!(output.colors[source], Color::Gray));
                }
                VertexFinished(vertex) => {
                    assert!(matches!(output.colors[vertex], Color::Black));
                    assert!(matches!(output.colors[&'A'], Color::Gray));
                    assert!(matches!(output.colors[&'B'], Color::Gray));
                    assert_eq!(output.distances[&'G'], usize::MAX);
                }
            }
        }
    }

    #[test]
    fn visitor_events_follow_search_order_without_rediscovering_gray_targets() {
        // S --10--> A
        // |         ^
        // 1         2
        // v         |
        // B --------+
        use Event::*;

        let mut events = Vec::new();
        let output = search(
            'S',
            TestGraph {
                vertices: &['S', 'A', 'B'],
                out_edges: |source: &char| match source {
                    'S' => [('S', 'A'), ('S', 'B')].as_slice().into_iter().copied(),
                    'B' => [('B', 'A')].as_slice().into_iter().copied(),
                    'A' => [].as_slice().into_iter().copied(),
                    _ => unreachable!(),
                },
            },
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
        assert_eq!(output.distances[&'A'], 3);
        assert_eq!(output.predecessors[&'A'], 'B');
        assert!(
            output
                .colors
                .values()
                .all(|color| matches!(color, Color::Black))
        );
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
        let output = search(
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
        assert_eq!(output.distances[&'G'], 2);
        assert_eq!(output.costs[&'G'], 2);
        assert_eq!(output.predecessors[&'G'], 'S');
        assert!(matches!(output.colors[&'S'], Color::Black));
        assert!(matches!(output.colors[&'G'], Color::Gray));
        assert!(matches!(output.colors[&'A'], Color::Gray));
        assert_eq!(output.distances[&'X'], usize::MAX);
        assert!(matches!(output.colors[&'X'], Color::White));
    }

    #[test]
    fn stopping_during_initialization_does_not_discover_start() {
        // S    A    B (isolated)
        use Event::*;

        let mut events = Vec::new();
        let output = search(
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
        let expected = HashMap::from([('S', usize::MAX), ('A', usize::MAX)]);
        assert_eq!(output.distances, expected);
        assert_eq!(output.costs, expected);
        assert_eq!(output.predecessors, HashMap::from([('S', 'S'), ('A', 'A')]));
        assert_eq!(output.colors.len(), 2);
        assert!(
            output
                .colors
                .values()
                .all(|color| matches!(color, Color::White))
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
        let output = search(
            'S',
            TestGraph {
                vertices: &['S', 'A', 'B'],
                out_edges: |_: &char| [('S', 'A'), ('S', 'B')],
            },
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
        assert!(matches!(output.colors[&'S'], Color::Gray));
        for vertex in ['A', 'B'] {
            assert_eq!(output.distances[&vertex], usize::MAX);
            assert_eq!(output.costs[&vertex], usize::MAX);
            assert_eq!(output.predecessors[&vertex], vertex);
            assert!(matches!(output.colors[&vertex], Color::White));
        }
    }

    #[test]
    fn start_only() {
        // S (h=7)
        let (output, expanded) = run(&['S'], &[], |_| 7);

        assert_eq!(output.distances, HashMap::from([('S', 0)]));
        assert_eq!(output.costs, HashMap::from([('S', 7)]));
        assert_eq!(output.predecessors, HashMap::from([('S', 'S')]));
        assert!(matches!(output.colors[&'S'], Color::Black));
        assert_eq!(expanded, ['S']);
    }

    #[test]
    fn unreachable_vertices_remain_unvisited() {
        // S --2--> A    U (isolated)
        let (output, expanded) = run(&['S', 'A', 'U'], &[('S', 'A', 2)], |_| 0);

        assert_eq!(output.distances[&'U'], usize::MAX);
        assert_eq!(output.costs[&'U'], usize::MAX);
        assert_eq!(output.predecessors[&'U'], 'U');
        assert!(matches!(output.colors[&'U'], Color::White));
        assert!(matches!(output.colors[&'S'], Color::Black));
        assert!(matches!(output.colors[&'A'], Color::Black));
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

        assert_eq!(
            output.distances,
            HashMap::from([('S', 0), ('A', 2), ('B', 5)])
        );
        assert_eq!(output.costs, HashMap::from([('S', 5), ('A', 5), ('B', 5)]));
        assert_eq!(
            output.predecessors,
            HashMap::from([('S', 'S'), ('A', 'S'), ('B', 'A')])
        );
        assert!(
            output
                .colors
                .values()
                .all(|color| matches!(color, Color::Black))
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

        assert_eq!(output.distances[&'A'], 3);
        assert_eq!(output.costs[&'A'], 3);
        assert_eq!(output.predecessors[&'A'], 'B');
        assert_eq!(output.predecessors[&'B'], 'S');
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
        assert_eq!(output.distances[&'A'], 2);
        assert_eq!(output.distances[&'G'], 4);
        assert_eq!(output.costs[&'A'], 2);
        assert_eq!(output.costs[&'G'], 4);
        assert_eq!(output.predecessors[&'A'], 'B');
        assert_eq!(output.predecessors[&'G'], 'A');
        assert!(
            output
                .colors
                .values()
                .all(|color| matches!(color, Color::Black))
        );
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

        assert_eq!(
            output.distances,
            HashMap::from([('S', 0), ('A', 0), ('B', 0), ('G', 2)])
        );
        assert_eq!(
            output.predecessors,
            HashMap::from([('S', 'S'), ('A', 'S'), ('B', 'A'), ('G', 'B')])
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

        assert_eq!(
            output.distances,
            HashMap::from([('S', 0), ('A', 1), ('B', 1), ('G', 2)])
        );
        let predecessor = output.predecessors[&'G'];
        assert!(matches!(predecessor, 'A' | 'B'));
        assert_eq!(predecessor, expanded[1]);
        assert_eq!(output.predecessors[&predecessor], 'S');
        assert_eq!(output.predecessors[&'S'], 'S');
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

        let expected = HashMap::from([('S', 0), ('A', 3), ('B', 1), ('G', 4)]);
        assert_eq!(output.distances, expected);
        assert_eq!(output.costs, expected);
        assert_eq!(
            output.predecessors,
            HashMap::from([('S', 'S'), ('A', 'B'), ('B', 'S'), ('G', 'A')])
        );
        assert!(
            output
                .colors
                .values()
                .all(|color| matches!(color, Color::Black))
        );
    }
}

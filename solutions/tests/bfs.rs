use core::ops::ControlFlow;
use std::collections::HashMap;

use solutions::graph::{
    EdgeList, Graph, OutEdges, Vertices,
    bfs::{
        Event, SearchStatus, VertexProperties, VertexState, Visitor, on_vertex_discovered,
        on_vertex_initialized, search, search_all,
    },
};

/// Shortest hop distances and lazy traversal of explicit and implicit graphs.
mod traversal {
    use super::*;

    /// BFS expands vertices in layers and keeps the first predecessor when
    /// two routes reach the same vertex at the same depth.
    #[test]
    fn fifo_layers_find_shortest_paths_and_preserve_first_discovery_ties() {
        // S --> A --> C --> G     U
        // |           ^     ^
        // +---> B ----+-----+
        let mut expanded = Vec::new();
        let output = search(
            'S',
            EdgeList::from_vertex_pairs([
                ('S', 'A'),
                ('S', 'B'),
                ('A', 'C'),
                ('B', 'C'),
                ('B', 'G'),
                ('C', 'G'),
            ])
            .with_vertices(['S', 'A', 'B', 'C', 'G', 'U']),
            |event: Event<'_, char, (char, char)>| match event {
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

    /// Enumeration retains an unreachable vertex without limiting which
    /// vertices can be discovered from the start.
    #[test]
    fn search_all_retains_unreachable_vertices_and_discovers_unenumerated_vertices() {
        // S --> A --> B     U
        // Only A and U are enumerated.
        let mut initialized = Vec::new();
        let output = search_all(
            'S',
            EdgeList::from_vertex_pairs([('S', 'A'), ('A', 'B')]).with_vertices(['U', 'A']),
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

    /// An implicit search can stop at discovery on an unbounded graph whose
    /// edge descriptors are not endpoint pairs.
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

    /// Stopping before discovery only consumes the requested edge prefix and
    /// does not create target state prematurely.
    #[test]
    fn early_stopping_does_not_evaluate_more_lazy_neighbors_or_create_target_state() {
        use core::cell::Cell;

        #[derive(Debug, PartialEq, Eq)]
        struct EdgeId(usize);
        struct LazyGraph<'a> {
            generated: &'a Cell<usize>,
            resolved: &'a Cell<usize>,
        }

        impl Graph for LazyGraph<'_> {
            type Vertex = usize;
            type Edge = EdgeId;
        }
        impl OutEdges for LazyGraph<'_> {
            fn out_edges(&self, _: &usize) -> impl IntoIterator<Item = EdgeId> {
                (1..=3)
                    .inspect(|_| self.generated.set(self.generated.get() + 1))
                    .map(EdgeId)
            }

            fn source(&self, _: &EdgeId) -> usize {
                0
            }

            fn target(&self, edge: &EdgeId) -> usize {
                self.resolved.set(self.resolved.get() + 1);
                edge.0
            }

            fn adjacent_vertices(&self, _: &usize) -> impl IntoIterator<Item = usize> {
                (1..=3).map(|_| panic!("Search must use edge descriptors, not just neighbors"))
            }
        }

        for stop in [
            Event::VertexDiscovered(&0),
            Event::ExamineVertex(&0),
            Event::ExamineEdge(&EdgeId(1)),
            Event::TreeEdge(&EdgeId(1)),
            Event::VertexDiscovered(&1),
        ] {
            let generated = Cell::new(0);
            let resolved = Cell::new(0);
            let graph = LazyGraph {
                generated: &generated,
                resolved: &resolved,
            };
            let output = search(0, graph, |event: Event<'_, usize, EdgeId>| event == stop);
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
            let expected_resolved = usize::from(matches!(
                stop,
                Event::TreeEdge(_) | Event::VertexDiscovered(&1)
            ));
            assert_eq!(resolved.get(), expected_resolved, "{stop:?}");
        }
    }
}

/// Event ordering, edge classification, and partial state on early exit.
mod visitors {
    use super::*;

    /// A no-op visitor allows both search modes to finish with the same paths.
    #[test]
    fn unit_visitor_completes_search_and_search_all() {
        let graph = || {
            EdgeList::from_vertex_pairs([('S', 'S'), ('S', 'A'), ('A', 'S')])
                .with_vertices(['S', 'A', 'U'])
        };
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

    /// Callbacks distinguish tree edges, self-loops, parallel edges, and edges
    /// returning to an expanded vertex in their traversal order.
    #[test]
    fn visitor_event_order_classifies_cycles_self_loops_and_parallel_edges() {
        let mut events = Vec::new();
        let output = search_all('S', event_graph(), |event: TestEvent<'_>| {
            events.push(stored_event(event))
        });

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

    /// Stopping at any callback preserves the state committed up to that
    /// callback and suppresses all later events.
    #[test]
    fn every_callback_can_stop_immediately_with_the_corresponding_partial_state() {
        use Event::*;
        let complete = expected_events();
        for stop_at in 0..complete.len() {
            let mut events = Vec::new();
            let output = search_all('S', event_graph(), |event: TestEvent<'_>| {
                events.push(stored_event(event));
                if events.len() == stop_at + 1 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            });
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

    /// An optional custom visitor can stop before tree-edge discovery without
    /// implementing the other callbacks; an absent visitor leaves search running.
    #[test]
    fn custom_visitors_can_use_defaults_and_optional_visitors_preserve_stopping() {
        struct StopAtTree;
        impl Visitor<char, (char, char)> for StopAtTree {
            fn tree_edge(&mut self, _: &(char, char)) -> ControlFlow<()> {
                ControlFlow::Break(())
            }
        }

        let graph = || EdgeList::from_vertex_pairs([('S', 'A')]);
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
}

/// Builds a vertex state expectation from its predecessor, hop count, and status.
fn properties<V>(predecessor: V, distance: usize, status: SearchStatus) -> VertexProperties<V> {
    VertexProperties {
        predecessor,
        distance,
        status,
    }
}

const EVENT_VERTICES: &[char] = &['S', 'A', 'B', 'U'];
const EVENT_EDGES: &[TestEdge; 6] = &[
    TestEdge::new(0, 'S', 'S'),
    TestEdge::new(1, 'S', 'A'),
    TestEdge::new(2, 'S', 'A'),
    TestEdge::new(3, 'S', 'B'),
    TestEdge::new(4, 'A', 'S'),
    TestEdge::new(5, 'B', 'A'),
];

/// Gives parallel fixture edges distinct identities even with the same endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TestEdge {
    id: usize,
    source: char,
    target: char,
}

impl TestEdge {
    const fn new(id: usize, source: char, target: char) -> Self {
        Self { id, source, target }
    }
}

/// A visitor event over the explicit graph fixture.
type TestEvent<'a> = Event<'a, char, TestEdge>;

/// Builds the event-order fixture with a fixed vertex enumeration.
fn event_graph() -> impl OutEdges<Vertex = char, Edge = TestEdge> + Vertices {
    EdgeList::from_edges(EVENT_EDGES.iter().cloned(), |edge| {
        (&edge.source, &edge.target)
    })
    .with_vertices(EVENT_VERTICES.iter().copied())
}

/// Rebinds descriptors to static fixture storage so events survive the search.
fn stored_event(event: TestEvent<'_>) -> TestEvent<'static> {
    event.map(
        |value| {
            EVENT_VERTICES
                .iter()
                .find(|vertex| *vertex == value)
                .expect("Event vertices must belong to the fixture")
        },
        |value| {
            EVENT_EDGES
                .iter()
                .find(|edge| *edge == value)
                .expect("Event edges must belong to the fixture")
        },
    )
}

/// Lists the complete callback sequence, including each distinct parallel edge.
fn expected_events() -> Vec<TestEvent<'static>> {
    use Event::*;
    let [
        self_loop,
        first_to_a,
        second_to_a,
        to_b,
        back_to_s,
        back_to_a,
    ] = EVENT_EDGES;
    // S loops to itself, has two edges to A, and one to B.
    // A --> S and B --> A close cycles; U is isolated.
    vec![
        VertexInitialized(&'S'),
        VertexInitialized(&'A'),
        VertexInitialized(&'B'),
        VertexInitialized(&'U'),
        VertexDiscovered(&'S'),
        ExamineVertex(&'S'),
        ExamineEdge(self_loop),
        NonTreeEdge(self_loop),
        PendingTarget(self_loop),
        ExamineEdge(first_to_a),
        TreeEdge(first_to_a),
        VertexDiscovered(&'A'),
        ExamineEdge(second_to_a),
        NonTreeEdge(second_to_a),
        PendingTarget(second_to_a),
        ExamineEdge(to_b),
        TreeEdge(to_b),
        VertexDiscovered(&'B'),
        VertexFinished(&'S'),
        ExamineVertex(&'A'),
        ExamineEdge(back_to_s),
        NonTreeEdge(back_to_s),
        ExpandedTarget(back_to_s),
        VertexFinished(&'A'),
        ExamineVertex(&'B'),
        ExamineEdge(back_to_a),
        NonTreeEdge(back_to_a),
        ExpandedTarget(back_to_a),
        VertexFinished(&'B'),
    ]
}

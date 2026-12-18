use core::{hash::Hash, ops::ControlFlow};
use std::collections::HashMap;

use solutions::graph::{
    EdgeList, Graph, OutEdges, Vertices,
    astar::{
        AllOutput, Event, Output, SearchStatus, VertexProperties, VertexState, Visitor,
        on_examine_edge, on_examine_vertex, on_vertex_discovered, search, search_all,
    },
};

/// Distances, predecessors, and numeric limits.
mod paths {
    use super::*;

    /// Along a path, distance is the sum of edge weights, estimated cost adds
    /// the current vertex's heuristic, and predecessors point to the prior vertex.
    #[test]
    fn simple_path_accumulates_weights_and_heuristics() {
        //    S --(2)--> A --(3)--> B
        // h: 5          3          0
        let (output, _) = run(
            &['S', 'A', 'B'],
            &[('S', 'A', 2), ('A', 'B', 3)],
            |vertex| match vertex {
                'S' => 5,
                'A' => 3,
                'B' => 0,
                other => unreachable!("An unexpected vertex was passed to h({:?})", other),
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

    /// A cheaper route through an intermediate vertex replaces the direct
    /// route's distance, estimated cost, and predecessor.
    #[test]
    fn cheaper_indirect_route_updates_distance_and_predecessor() {
        //  S --(10)--> A
        //  |           ^
        // (1)         (2)
        //  v           |
        //  B ----------+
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

    /// Parallel edges are weighted and reported individually, even when they share
    /// the same endpoints. The cheapest determines the target distance.
    #[test]
    fn parallel_edges_keep_distinct_weights_and_visitor_ids() {
        #[derive(Clone)]
        struct WeightedEdge {
            /// Differentiates parallel edges with the same [`source`](Self::source)
            /// and [`target`](Self::target)
            id: usize,
            source: char,
            target: char,
            weight: usize,
        }

        let edges = [8, 3, 5]
            .into_iter()
            .enumerate()
            .map(|(id, weight)| WeightedEdge {
                id,
                source: 'S',
                target: 'A',
                weight,
            });

        let graph = EdgeList::from_edges(edges, |edge| (&edge.source, &edge.target));
        let mut relaxed = Vec::new();
        let mut rejected = Vec::new();
        let output = search(
            'S',
            graph,
            |_| 0,
            |edge| edge.weight,
            |event: Event<'_, char, WeightedEdge>| match event {
                Event::EdgeRelaxed(edge) => relaxed.push(edge.id),
                Event::EdgeNotRelaxed(edge) => rejected.push(edge.id),
                _ => {}
            },
        );

        assert_eq!(output.vertices[&'A'].distance, 3);
        assert_eq!(relaxed, [0, 1]);
        assert_eq!(rejected, [2]);
    }

    /// When two routes tie, the goal keeps the first route's predecessor without
    /// requiring a specific tie-breaking order in the priority queue.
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

    /// Zero-weight cycles and self-loops do not replace existing predecessors
    /// with equal-cost routes or cause repeated expansions.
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

    /// Old priority queue entries must not overwrite improved distances or
    /// predecessors after cheaper routes are found.
    #[test]
    fn stale_queue_entries_do_not_restore_outdated_paths() {
        //  +----------(20)----------> G
        //  |                          ^
        //  S --(10)--> A -----(1)-----+
        //  |           ^
        // (1)         (2)
        //  v           |
        //  B ----------+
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

    /// Both search modes accept [`usize::MAX`] as a reachable distance rather than
    /// treating it as an undiscovered-state sentinel.
    #[test]
    fn maximum_distance_is_reachable_in_both_search_modes() {
        // S --(usize::MAX)--> G
        for eager in [false, true] {
            let graph = EdgeList::from_vertex_pairs([('S', 'G')]);
            let mut discovered = Vec::new();
            let visitor = on_vertex_discovered(|vertex| discovered.push(*vertex));
            let expected = [
                ('S', 'S', 0, 0, SearchStatus::Expanded),
                ('G', 'S', usize::MAX, usize::MAX, SearchStatus::Expanded),
            ];
            if eager {
                let output = search_all('S', graph, |_| 0, |_| usize::MAX, visitor);
                assert_all_vertices(&output, expected);
            } else {
                let output: Output<char> = search('S', graph, |_| 0, |_| usize::MAX, visitor);
                assert_eq!(output.vertices[&'G'].distance, usize::MAX);
                assert_vertices(&output, expected);
            }
            assert_eq!(discovered, ['S', 'G']);
        }
    }

    /// Adding an edge weight to a maximum-length path must panic rather than wrap.
    #[test]
    #[should_panic(expected = "A* path distance overflow")]
    fn overflowing_path_distance_does_not_wrap() {
        // 0 --(usize::MAX)--> 1 --(1)--> 2
        search(
            0,
            EdgeList::from_edges([(0, 1, usize::MAX), (1, 2, 1)], |(u, v, _)| (u, v)),
            |_| 0,
            |(_, _, weight)| *weight,
            (),
        );
    }

    /// A representable path distance can still overflow when the heuristic is
    /// added, and that overflow must be reported separately.
    #[test]
    #[should_panic(expected = "A* estimated total cost overflow")]
    fn overflowing_estimated_cost_does_not_wrap() {
        // 0 --(usize::MAX)--> 1
        // h=1
        search(
            0,
            EdgeList::from_vertex_pairs([(0, 1)]),
            |_| 1,
            |_| usize::MAX,
            (),
        );
    }
}

/// Which vertices are expanded and when outgoing edges are requested.
mod traversal {
    use super::*;

    /// An isolated start is expanded once. Its distance is zero and its estimated
    /// cost is its heuristic.
    #[test]
    fn start_only() {
        // S
        // h=7
        let (output, expanded) = run(&['S'], &[], |_| 7);

        assert_all_vertices(&output, [('S', 'S', 0, 7, SearchStatus::Expanded)]);
        assert_eq!(expanded, ['S']);
    }

    /// An unreachable vertex is absent from `search` output and considered
    /// undiscovered by `search_all`; neither mode expands it.
    #[test]
    fn unreachable_vertices_remain_unvisited() {
        // S --(2)--> A    U (isolated)
        let graph = || EdgeList::from_vertex_pairs([('S', 'A')]).with_vertices(['S', 'A', 'U']);
        let reachable = [
            ('S', 'S', 0, 0, SearchStatus::Expanded),
            ('A', 'S', 2, 2, SearchStatus::Expanded),
        ];
        let output = search('S', graph(), |_| 0, |_| 2, ());
        assert_vertices(&output, reachable);

        let mut expanded = Vec::new();
        let mut output = search_all(
            'S',
            graph(),
            |_| 0,
            |_| 2,
            on_examine_vertex(|&vertex| expanded.push(vertex)),
        );
        assert_eq!(
            output.vertices.remove(&'U'),
            Some(VertexState::Undiscovered)
        );
        assert_all_vertices(&output, reachable);
        assert_eq!(expanded, ['S', 'A']);
    }

    /// The queue expands the vertex with lower estimated total cost first, even
    /// when reaching it costs more so far.
    #[test]
    fn expands_by_distance_plus_heuristic() {
        //  S --(1)--> A (h=5)
        //  |
        // (2)
        //  v
        //  B (h=0)
        let (_, expanded) = run(
            &['S', 'A', 'B'],
            &[('S', 'A', 1), ('S', 'B', 2)],
            |vertex| if *vertex == 'A' { 5 } else { 0 },
        );

        assert_eq!(expanded, ['S', 'B', 'A']);
    }

    /// Finding a cheaper route to an already expanded vertex reopens it so the
    /// improvement can propagate to its descendants.
    #[test]
    fn reopens_finished_vertex_and_improves_descendants() {
        use std::assert_matches;

        //  S --(3)--> A --(2)--> G
        //  |          ^
        // (1)        (1)
        //  v          |
        //  B ---------+
        // h(B)=3; all other heuristics are zero.
        let (output, expanded) = run(
            &['S', 'A', 'B', 'G'],
            &[('S', 'A', 3), ('S', 'B', 1), ('B', 'A', 1), ('A', 'G', 2)],
            |vertex| if *vertex == 'B' { 3 } else { 0 },
        );

        assert_eq!(&expanded[..4], ['S', 'A', 'B', 'A']);
        assert_matches!(
            reached(&output, &'A'),
            VertexProperties {
                distance: 2,
                cost: 2,
                predecessor: 'B',
                ..
            }
        );

        assert_matches!(
            reached(&output, &'G'),
            VertexProperties {
                distance: 4,
                cost: 4,
                predecessor: 'A',
                ..
            }
        );

        for (vertex, state) in &output.vertices {
            assert_matches!(
                state,
                VertexState::Discovered(VertexProperties {
                    status: SearchStatus::Expanded,
                    ..
                }),
                "vertex={vertex}"
            );
        }
    }

    /// The visitor receives the original edge ID, and stopping on the first edge
    /// leaves the rest of the outgoing-edge iterator unconsumed.
    #[test]
    fn search_uses_lazy_out_edges_without_tuple_edges() {
        use core::cell::Cell;

        struct EdgeId(usize);
        struct LazyGraph<'a>(&'a Cell<usize>);

        impl Graph for LazyGraph<'_> {
            type Vertex = usize;
            type Edge = EdgeId;
        }

        impl OutEdges for LazyGraph<'_> {
            fn out_edges(&self, _: &usize) -> impl IntoIterator<Item = EdgeId> {
                (1..=3)
                    .inspect(|_| self.0.set(self.0.get() + 1))
                    .map(EdgeId)
            }

            fn source(&self, edge: &EdgeId) -> usize {
                edge.0 - 1
            }

            fn target(&self, edge: &EdgeId) -> usize {
                edge.0
            }

            fn adjacent_vertices(&self, _: &usize) -> impl IntoIterator<Item = usize> {
                (1..=3).map(|_| panic!("Search must use edge descriptors, not just neighbors"))
            }
        }

        let generated = Cell::new(0);
        let mut examined = None;
        let output = search(
            0,
            LazyGraph(&generated),
            |_| 0,
            |_| 1,
            on_examine_edge(|edge: &EdgeId| {
                examined = Some(edge.0);
                true
            }),
        );

        assert_eq!(generated.get(), 1);
        assert_eq!(examined, Some(1));
        assert_vertices(&output, [(0, 0, 0, 0, SearchStatus::Pending)]);
    }

    /// An implicit search handles cycles without eagerly initializing vertices.
    /// A better route to a finished vertex reports the edge that reopened it.
    #[test]
    fn implicit_search_handles_cycles_and_reopening_without_initialization_events() {
        //  0 --(3)--> 1 --(2)--> 3
        //  |          ^          |
        // (1)        (1)        (0)
        //  v          |          |
        //  2 ---------+          +--> 0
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
                other => unreachable!("An unexpected vertex was passed to out_edges({})", other),
            }),
            |vertex| if *vertex == 2 { 3 } else { 0 },
            |edge| match edge {
                (0, 0) | (3, 0) => 0,
                (0, 1) => 3,
                (0, 2) | (2, 1) => 1,
                (1, 3) => 2,
                other => unreachable!("An unexpected edge was passed to w({:?})", other),
            },
            |event: Event<'_, _, _>| match event {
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

    /// A visitor can stop traversal of an unbounded graph when a goal is popped,
    /// without generating the goal's outgoing edges.
    #[test]
    fn implicit_search_can_stop_on_an_infinite_graph() {
        // 0 --(1)--> 1 --(1)--> 2 --(1)--> 3 --(1)--> ...
        let mut expanded = Vec::new();
        let output = search(
            0,
            ImplicitGraph(|vertex: &usize| {
                assert!(*vertex < 3, "The goal's neighbors must not be generated");
                core::iter::once((*vertex, *vertex + 1))
            }),
            |_| 0,
            |_| 1,
            on_examine_vertex(|vertex| {
                expanded.push(*vertex);
                *vertex == 3
            }),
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
}

/// Callback order, edge identity, and the state returned on early termination.
mod visitors {
    use core::assert_matches;

    use super::*;

    /// A no-op visitor permits both search modes to finish with the same paths.
    #[test]
    fn unit_visitor_completes_search_and_search_all() {
        let graph = || EdgeList::from_vertex_pairs([('S', 'S'), ('S', 'A'), ('A', 'S')]);
        let expected = [
            ('S', 'S', 0, 0, SearchStatus::Expanded),
            ('A', 'S', 1, 1, SearchStatus::Expanded),
        ];
        let output = search('S', graph(), |_| 0, |_| 1, ());
        assert_vertices(&output, expected);

        let output = search_all('S', graph(), |_| 0, |_| 1, ());
        assert_all_vertices(&output, expected);
    }

    /// Visitor events follow initialization and expansion order. Improving a
    /// pending target reports relaxation without discovering the target again.
    #[test]
    fn visitor_events_follow_search_order_without_rediscovering_open_targets() {
        //  S --(10)--> A
        //  |           ^
        // (1)         (2)
        //  v           |
        //  B ----------+
        use Event::*;

        let edges = &[('S', 'A'), ('S', 'B'), ('B', 'A')];
        let mut events = Vec::new();
        let output = search_all(
            'S',
            EdgeList::from_vertex_pairs(edges.iter().copied()),
            |_| 0,
            |edge| match edge {
                ('S', 'A') => 10,
                ('S', 'B') => 1,
                ('B', 'A') => 2,
                other => unreachable!("An unexpected edge was passed to w({:?})", other),
            },
            stopping_visitor(
                &['S', 'A', 'B'],
                edges,
                Some(VertexFinished(&'A')),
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
                ExamineEdge(&('S', 'A')),
                EdgeRelaxed(&('S', 'A')),
                VertexDiscovered(&'A'),
                ExamineEdge(&('S', 'B')),
                EdgeRelaxed(&('S', 'B')),
                VertexDiscovered(&'B'),
                VertexFinished(&'S'),
                ExamineVertex(&'B'),
                ExamineEdge(&('B', 'A')),
                EdgeRelaxed(&('B', 'A')),
                VertexFinished(&'B'),
                ExamineVertex(&'A'),
                VertexFinished(&'A'),
            ]
        );

        assert_matches!(
            reached(&output, &'A'),
            VertexProperties {
                distance: 3,
                predecessor: 'B',
                ..
            }
        );

        for (vertex, state) in output.vertices {
            assert_matches!(
                state,
                VertexState::Discovered(VertexProperties {
                    status: SearchStatus::Expanded,
                    ..
                }),
                "vertex={}",
                vertex
            );
        }
    }

    /// Stopping at any visitor callback returns the state committed up to that
    /// callback and emits no subsequent events.
    #[test]
    fn visitor_can_stop_at_every_callback_and_preserve_partial_output() {
        //  +---(0)----+
        //  v          |
        //  S --(3)--> A --(2)--> G
        //  |          ^
        // (1)        (1)
        //  v          |
        //  B ---------+
        // h(B)=3; all other heuristics are zero.
        use Event::*;

        fn run_until(
            stop_at: Option<TestEvent<'static>>,
            events: &mut Vec<TestEvent<'static>>,
        ) -> AllOutput<char> {
            let edges = &[('S', 'A'), ('S', 'B'), ('A', 'G'), ('A', 'S'), ('B', 'A')];
            search_all(
                'S',
                EdgeList::from_vertex_pairs(edges.iter().copied()),
                |vertex| if *vertex == 'B' { 3 } else { 0 },
                |edge| match edge {
                    ('S', 'A') => 3,
                    ('S', 'B') | ('B', 'A') => 1,
                    ('A', 'G') => 2,
                    ('A', 'S') => 0,
                    other => unreachable!("An unexpected edge was passed to w({:?})", other),
                },
                stopping_visitor(&['S', 'A', 'B', 'G'], edges, stop_at, events),
            )
        }
        let mut complete_events = Vec::new();
        let complete = run_until(None, &mut complete_events);
        assert_eq!(reached(&complete, &'G').distance, 4);
        for (vertex, state) in complete.vertices {
            assert_matches!(
                state,
                VertexState::Discovered(VertexProperties {
                    status: SearchStatus::Expanded,
                    ..
                }),
                "vertex={}",
                vertex
            );
        }

        for stop_at in [
            VertexInitialized(&'S'),
            VertexDiscovered(&'S'),
            ExamineVertex(&'S'),
            ExamineEdge(&('S', 'A')),
            EdgeRelaxed(&('S', 'A')),
            VertexDiscovered(&'A'),
            EdgeNotRelaxed(&('A', 'S')),
            TargetRediscovered(&('B', 'A')),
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
                    assert_matches!(
                        reached(&output, vertex),
                        VertexProperties { distance, status: SearchStatus::Pending, .. } if
                        *distance == if *vertex == 'S' { 0 } else { 3 }
                    );

                    assert_eq!(output.vertices[&'G'], VertexState::Undiscovered);
                }
                ExamineEdge((_, target)) => {
                    assert_eq!(output.vertices[target], VertexState::Undiscovered);
                }
                EdgeRelaxed((source, target)) | TargetRediscovered((source, target)) => {
                    let reached = reached(&output, target);
                    if *source == 'S' {
                        assert_matches!(
                            reached,
                            VertexProperties {
                                predecessor: 'S',
                                distance: 3,
                                cost: 3,
                                status: SearchStatus::Pending,
                            }
                        )
                    } else {
                        assert_matches!(reached, VertexProperties {
                            predecessor,
                            distance: 2,
                            cost: 2,
                            status: SearchStatus::Pending,
                            ..
                        } if predecessor == source)
                    }
                }
                EdgeNotRelaxed((source, target)) => {
                    assert_matches!(reached(&output, target), VertexProperties { distance: 0, predecessor, .. } if predecessor == target);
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

    /// An early stop during enumeration returns just the vertices initialized so
    /// far; the start is not discovered and traversal never begins.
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
            |v| panic!("The heuristic must not be evaluated: {}", v),
            |e| panic!("Edge weights must not be evaluated: {:?}", e),
            stopping_visitor(
                &['S', 'A', 'B'],
                &[],
                Some(VertexInitialized(&'A')),
                &mut events,
            ),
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

    /// Stopping when the goal is popped preserves its distance and predecessor
    /// without expanding it or processing the remaining queue.
    #[test]
    fn stopping_at_goal_does_not_generate_its_neighbors() {
        //  S --(2)--> G --(1)--> X
        //  |
        // (5)
        //  v
        //  A
        use Event::*;

        let edges = &[('S', 'G'), ('S', 'A')];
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
                    edges.iter().copied()
                },
            },
            |_| 0,
            |edge| match edge {
                ('S', 'G') => 2,
                ('S', 'A') => 5,
                edge => panic!("No other edge should be evaluated: {:?}", edge),
            },
            stopping_visitor(
                &['S', 'G', 'A', 'X'],
                edges,
                Some(ExamineVertex(&'G')),
                &mut events,
            ),
        );

        assert_eq!(events.last(), Some(&ExamineVertex(&'G')));
        assert!(!events.contains(&VertexFinished(&'G')));
        assert!(!events.contains(&ExamineVertex(&'A')));
        assert_matches!(
            reached(&output, &'G'),
            VertexProperties {
                distance: 2,
                cost: 2,
                predecessor: 'S',
                status: SearchStatus::Pending
            }
        );

        assert_eq!(reached(&output, &'S').status, SearchStatus::Expanded);
        assert_eq!(reached(&output, &'A').status, SearchStatus::Pending);
        assert_eq!(output.vertices[&'X'], VertexState::Undiscovered);
    }

    /// Stopping at `ExamineEdge` leaves the source pending and all targets
    /// undiscovered without evaluating a weight or target heuristic.
    #[test]
    fn stopping_before_edge_evaluation_does_not_compute_weight_or_relax_target() {
        //  S --(2)--> A
        //  |
        // (3)
        //  v
        //  B
        use Event::*;

        let edges = &[('S', 'A'), ('S', 'B')];
        let mut events = Vec::new();
        let output = search_all(
            'S',
            EdgeList::from_vertex_pairs(edges.iter().copied()).with_vertices(['S', 'A', 'B']),
            |vertex| {
                assert_eq!(*vertex, 'S', "No target heuristic should be evaluated");
                0
            },
            |e| panic!("Edge weights must not be evaluated: {e:?}"),
            stopping_visitor(
                &['S', 'A', 'B'],
                edges,
                Some(ExamineEdge(&('S', 'A'))),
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
                ExamineEdge(&('S', 'A')),
            ]
        );
        assert_eq!(reached(&output, &'S').status, SearchStatus::Pending);
        for vertex in ['A', 'B'] {
            assert_eq!(output.vertices[&vertex], VertexState::Undiscovered);
        }
    }

    /// Stopping at the first edge notification leaves only the source in the
    /// implicit result and skips the edge weight and target heuristic.
    #[test]
    fn implicit_search_can_stop_before_creating_target_state() {
        // 0 --(1)--> 1
        let output = search(
            0,
            ImplicitGraph(|vertex: &usize| [(*vertex, *vertex + 1)]),
            |vertex| {
                assert_eq!(*vertex, 0, "Target heuristic must not be evaluated");
                0
            },
            |e| panic!("The edge weight must not be evaluated: {e:?}"),
            on_examine_edge(|_| ControlFlow::Break(())),
        );

        assert_vertices(&output, [(0, 0, 0, 0, SearchStatus::Pending)]);
    }
}

/// Compares the entire [`search`] result against rows of
/// `(vertex, predecessor, distance, estimated cost, status)`.
#[track_caller]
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

/// Compares a [`search_all`] result using the same rows as [`assert_vertices`].
/// Callers must check and remove any undiscovered entries first.
#[track_caller]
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

/// Returns a discovered vertex's properties, failing the test if the vertex
/// is absent or has no known path.
#[track_caller]
fn reached<'a, V: Eq + Hash>(output: &'a AllOutput<V>, vertex: &V) -> &'a VertexProperties<V> {
    match &output.vertices[vertex] {
        VertexState::Discovered(properties) => properties,
        VertexState::Undiscovered => panic!("Expected a known path"),
    }
}

/// Generates outgoing edges for numbered vertices on demand, without
/// providing a full vertex list.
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

/// Supplies a fixed enumeration order and delegates outgoing-edge generation
/// to a callback so tests can check when each vertex is expanded.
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

/// An event for character-labeled vertices and edges represented by endpoint pairs.
type TestEvent<'a> = Event<'a, char, (char, char)>;

/// Records each event against stable fixture descriptors so the log can be
/// inspected after the search. The matching stop event is recorded before returning.
fn stopping_visitor<'a, 'g: 'a>(
    vertices: &'g [char],
    edges: &'g [(char, char)],
    stop_at: Option<TestEvent<'g>>,
    events: &'a mut Vec<TestEvent<'g>>,
) -> impl Visitor<char, (char, char)> + 'a {
    move |event: TestEvent<'_>| {
        let event = event.map(
            |value| {
                vertices
                    .iter()
                    .find(|vertex| *vertex == value)
                    .expect("Every event vertex must belong to the graph")
            },
            |value| {
                edges
                    .iter()
                    .find(|edge| *edge == value)
                    .expect("Every event edge must belong to the graph")
            },
        );

        events.push(event);
        stop_at == Some(event)
    }
}

/// Runs [`search_all`] from `S` using `(source, target, weight)` edge rows.
/// Returns the result and the order in which vertices were examined.
fn run(
    vertices: &[char],
    edges: &[(char, char, usize)],
    h: impl FnMut(&char) -> usize,
) -> (AllOutput<char>, Vec<char>) {
    let mut expanded = Vec::new();
    let output = search_all(
        'S',
        EdgeList::from_edges(edges.iter().copied(), |(source, target, _)| {
            (source, target)
        })
        .with_vertices(vertices.iter().copied()),
        h,
        |(_, _, weight)| *weight,
        on_examine_vertex(|vertex| {
            expanded.push(*vertex);
        }),
    );

    (output, expanded)
}

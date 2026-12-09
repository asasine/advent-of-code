use aoc_graph::*;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    ops::ControlFlow,
};

struct Lists<'a>(&'a [&'a [usize]]);

struct RecordDepths<M>(M);

impl<V: Clone, E, B, M: WriteMap<V, usize>> Visitor<BfsEvent<'_, V, E>, B> for RecordDepths<M> {
    fn visit(&mut self, event: BfsEvent<'_, V, E>) -> ControlFlow<B> {
        if let BfsEvent::Visit(visit) = event {
            self.0.put(visit.vertex.clone(), visit.depth);
        }
        ControlFlow::Continue(())
    }
}

#[test]
fn caller_visitors_compose_with_closures_and_dense_output() {
    let graph = Lists(&[&[1, 2], &[3], &[], &[]]);
    let mut depths = [None; 4];
    let mut log = Vec::new();
    let mut marks = IndexedSeen::new(&graph);
    let result = graph
        .bfs_with_seen(0, &mut marks)
        .depth_limit(Some(1))
        .run_with_visitor(visitors(
            RecordDepths(IndexedMap::new(&graph, &mut depths)),
            visitors(
                |event: BfsEvent<'_, usize, &usize>| match event {
                    BfsEvent::Visit(visit) if visit.vertex == 1 => ControlFlow::Break(visit.depth),
                    _ => ControlFlow::Continue(()),
                },
                |event: BfsEvent<'_, usize, &usize>| {
                    if let BfsEvent::Visit(visit) = event {
                        log.push(visit.vertex);
                    }
                    ControlFlow::Continue(())
                },
            ),
        ));
    assert_eq!(result, ControlFlow::Break(1));
    assert_eq!(depths, [Some(0), Some(1), None, None]);
    assert_eq!(log, [0]);
}

#[test]
fn dijkstra_external_map_supports_vertices_without_hash() {
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    struct Key(u8);
    let graph = from_edges(|v: &Key| match v.0 {
        0 => vec![(Key(1), 2), (Key(2), 8)],
        1 => vec![(Key(2), 2)],
        _ => vec![],
    });
    let mut tentative = std::collections::BTreeMap::new();
    let outcome = graph
        .dijkstra_with(Key(0), |&cost| cost, &mut tentative)
        .run_with_visitor(|event: DijkstraEvent<'_, Key, u64>| match event {
            DijkstraEvent::Settle(visit) if visit.vertex.0 == 1 => {
                ControlFlow::Break(visit.distance)
            }
            _ => ControlFlow::Continue(()),
        });
    assert_eq!(outcome, Ok(ControlFlow::Break(2)));
    assert_eq!(tentative.get(&Key(2)), Some(&8));
}

#[test]
fn dag_accepts_reusable_dense_memo() {
    let graph = Lists(&[&[1, 1], &[]]);
    let mut slots = vec![None, Some(3)];
    let mut memo = IndexedMap::new(&graph, &mut slots);
    assert_eq!(
        graph.count_dag_paths(0, &mut memo, |&v| {
            assert_eq!(v, 0, "the preseeded child bypasses the seed");
            None
        }),
        Ok(6)
    );
    memo.clear();
    assert_eq!(
        graph.count_dag_paths(0, &mut memo, |&v| (v == 1).then_some(1)),
        Ok(2)
    );
    assert_eq!(slots, [Some(2), Some(1)]);
}

#[test]
fn dfs_external_marks_survive_an_observer_break() {
    let graph = Lists(&[&[1, 2], &[3], &[], &[]]);
    let mut marks = IndexedSeen::new(&graph);
    let mut examined = Vec::new();
    let result = graph.dfs_with_visitor(
        0,
        &mut marks,
        visitors(
            |event: DfsObservation<'_, usize, &usize>| {
                if let DfsObservation::ExamineEdge { from, to, .. } = event {
                    examined.push((*from, *to));
                }
                ControlFlow::Continue(())
            },
            |event: DfsObservation<'_, usize, &usize>| match event {
                DfsObservation::Discover(&1) => ControlFlow::Break(1),
                _ => ControlFlow::Continue(()),
            },
        ),
    );
    assert_eq!(result, ControlFlow::Break(1));
    assert_eq!(examined, [(0, 1)]);
    assert_eq!(marks.marked_indices().collect::<Vec<_>>(), [0, 1]);
}

impl Graph for Lists<'_> {
    type Vertex = usize;
}
impl<'a> OutEdges for Lists<'a> {
    type Edge<'g>
        = &'g usize
    where
        Self: 'g;
    fn out_edges<'g>(
        &'g self,
        &from: &usize,
    ) -> impl Iterator<Item = (usize, &'g usize)> + use<'g, 'a> {
        self.0[from].iter().map(|n| (*n, n))
    }
}
impl Vertices for Lists<'_> {
    fn vertices(&self) -> impl Iterator<Item = usize> {
        0..self.0.len()
    }
}
impl VertexIndex for Lists<'_> {
    fn index(&self, &vertex: &usize) -> usize {
        vertex
    }
    fn index_bound(&self) -> usize {
        self.0.len()
    }
}

struct Simple<'a>(Lists<'a>);
impl Graph for Simple<'_> {
    type Vertex = usize;
}
impl<'a> OutEdges for Simple<'a> {
    type Edge<'g>
        = &'g usize
    where
        Self: 'g;
    fn out_edges<'g>(
        &'g self,
        from: &usize,
    ) -> impl Iterator<Item = (usize, &'g usize)> + use<'g, 'a> {
        self.0.out_edges(from)
    }
}
impl Vertices for Simple<'_> {
    fn vertices(&self) -> impl Iterator<Item = usize> {
        self.0.vertices()
    }
}
impl Undirected for Simple<'_> {}

#[test]
fn bfs_does_not_expand_boundary_or_first_matching_visit() {
    let expanded = RefCell::new(Vec::new());
    let graph = from_neighbors(|&v: &usize| {
        expanded.borrow_mut().push(v);
        [v + 1, v + 2]
    });
    let reached: Vec<_> = graph.bfs(0).depth_limit(1).map(|v| v.vertex).collect();
    assert_eq!(reached, [0, 1, 2]);
    assert_eq!(*expanded.borrow(), [0]);
    expanded.borrow_mut().clear();
    assert_eq!(graph.bfs(0).find(|v| v.vertex == 1).unwrap().depth, 1);
    assert_eq!(*expanded.borrow(), [0]);
}

#[test]
fn bfs_visitors_see_parallel_edges_and_first_parent_labels() {
    let graph = from_edges(|&v| {
        match v {
            0 => &[(1, "first"), (1, "parallel"), (2, "direct")][..],
            _ => &[],
        }
        .iter()
        .copied()
    });
    let mut examines = Vec::new();
    let result = graph.bfs(0).run_with(|event| {
        match event {
            BfsEvent::ExamineEdge { edge, .. } => examines.push(*edge),
            BfsEvent::Visit(visit) if visit.vertex == 1 => return ControlFlow::Break(visit.depth),
            _ => {}
        }
        ControlFlow::Continue(())
    });
    assert_eq!(result, ControlFlow::Break(1));
    assert_eq!(examines, ["first", "parallel", "direct"]);
    let (_, parents) = bfs_to(&graph, 0, |&v| v == 1, |&label| label).unwrap();
    assert_eq!(
        parents.edges_to_root(&1).copied().collect::<Vec<_>>(),
        ["first"]
    );
}

#[test]
fn borrowed_and_indexed_views_keep_search_and_filtering_distinct() {
    let graph = Lists(&[&[1], &[2], &[], &[]]);
    let mut marks = IndexedSeen::new(&graph);
    assert_eq!(Bfs::with_seen(&graph, 0, &mut marks).count(), 3);
    marks.clear();
    assert_eq!(Bfs::with_seen(&graph, 0, &mut marks).count(), 3);
    assert_eq!(
        graph
            .bfs(0)
            .filter(|v| v.vertex != 1)
            .last()
            .unwrap()
            .vertex,
        2
    );
    assert_eq!(filter_edges(&graph, |_, &to| to != 1).bfs(0).count(), 1);
    assert_eq!(induced_on(&graph, [0, 2]).index_bound(), 4);
}

#[test]
fn dfs_is_lazy_and_finishes_shared_dependencies_once() {
    let requested = RefCell::new(Vec::new());
    let graph = from_neighbors(|&v: &usize| {
        let neighbors: &[usize] = match v {
            0 => &[1, 2],
            1 | 2 => &[3],
            _ => &[],
        };
        neighbors
            .iter()
            .copied()
            .inspect(|&n| requested.borrow_mut().push(n))
    });
    assert_eq!(graph.dfs(0).nth(1), Some(DfsEvent::Discover(1)));
    assert_eq!(*requested.borrow(), [1]);
    let finished: Vec<_> = graph
        .dfs(0)
        .filter_map(|event| match event {
            DfsEvent::Finish(v) => Some(v),
            _ => None,
        })
        .collect();
    assert_eq!(finished, [3, 1, 2, 0]);
}

#[test]
fn functional_walk_distinguishes_repeat_exit_and_goal() {
    let graph = from_successor(|&v: &usize| [Some(1), Some(2), Some(1), None][v]);
    let mut seen = Vec::new();
    assert_eq!(
        graph.walk(0, |&v| {
            seen.push(v);
            ControlFlow::Continue(())
        }),
        WalkEnd::Repeat(1)
    );
    assert_eq!(seen, [0, 1, 2]);
    assert_eq!(graph.walk(3, |_| ControlFlow::Continue(())), WalkEnd::Exit);
    assert_eq!(graph.walk(0, |_| ControlFlow::Break(())), WalkEnd::Goal(0));
}

#[test]
fn topology_checks_nonadjacent_constraints_and_keeps_isolates() {
    let graph = Lists(&[&[2], &[], &[], &[0]]);
    let subgraph = induced_on(&graph, [2, 1, 0]);
    assert!(!is_topological(&subgraph, &[2, 1, 0]));
    assert_eq!(subgraph.topological_order(|_| ()), Ok(vec![1, 0, 2]));
    assert_eq!(
        Lists(&[&[1], &[0]]).topological_order(|_| ()),
        Err(TopologyError::Cycle)
    );
}

#[test]
fn dag_counts_parallel_paths_and_reuses_completed_values() {
    let graph = Lists(&[&[1, 1, 2], &[3], &[3], &[0]]);
    let mut memo = HashMap::new();
    assert_eq!(
        graph.count_dag_paths(0, &mut memo, |&v| (v == 3).then_some(1)),
        Ok(3)
    );
    assert_eq!(memo.get(&1), Some(&1));
    assert_eq!(
        graph.count_dag_paths(1, &mut memo, |&v| (v == 3).then_some(1)),
        Ok(1)
    );
    assert_eq!(
        graph.count_dag_paths(0, &mut HashMap::new(), |_| None),
        Err(DagError::Cycle(0))
    );
}

#[test]
fn simple_paths_can_revisit_a_vertex_in_a_different_branch() {
    let graph = Lists(&[&[1, 2], &[2, 3], &[1, 3], &[0]]);
    assert_eq!(
        graph.count_simple_paths(0, |path| (path.last() == Some(&3)).then_some(1)),
        Ok(4)
    );
}

#[test]
fn shortest_path_replaces_worse_parents_and_keeps_the_whole_best_layer() {
    let graph = from_edges(|&v: &usize| {
        match v {
            0 => &[(1, 8), (2, 1), (3, 1), (5, 9)][..],
            2 | 3 => &[(1, 1)],
            1 => &[(4, 0)],
            4 => &[(1, 0)],
            _ => &[],
        }
        .iter()
        .copied()
    });
    let result = graph
        .optimal_goals(0, |&cost| cost, |&v| v == 1 || v == 4)
        .unwrap()
        .unwrap();
    assert_eq!(result.distance, 2);
    assert_eq!(result.goals, [1, 4]);
    assert_eq!(
        result
            .predecessors(&1)
            .iter()
            .copied()
            .collect::<HashSet<_>>(),
        HashSet::from([2, 3, 4])
    );
    assert_eq!(
        result
            .vertices_on_optimal_walks()
            .copied()
            .collect::<HashSet<_>>(),
        HashSet::from([0, 1, 2, 3, 4])
    );
    let settled: Vec<_> = graph
        .dijkstra(0, |&cost| cost)
        .map(|v| v.unwrap())
        .collect();
    assert_eq!(settled.iter().filter(|v| v.vertex == 1).count(), 1);
}

#[test]
fn shortest_path_overflow_is_not_unreachability() {
    let graph = from_edges(|&v: &usize| match v {
        0 => Some((1, u64::MAX)),
        1 => Some((2, 1)),
        _ => None,
    });
    let mut search = graph.dijkstra(0, |&cost| cost);
    assert_eq!(search.nth(1).unwrap().unwrap().distance, u64::MAX);
    assert_eq!(search.next(), Some(Err(DistanceOverflow)));
    assert_eq!(search.next(), None);
}

#[test]
fn edge_prefix_counts_redundant_edges_and_keeps_isolates() {
    let mut sets = DisjointSets::new(0..4);
    let edges = [(0, 1, 'a'), (1, 0, 'b'), (1, 2, 'c')];
    let outcomes: Vec<_> = sets
        .consider_edges(edges.into_iter().take(2))
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(outcomes[1], (1, 0, 'b', None));
    assert_eq!(sets.component_sizes().collect::<Vec<_>>(), [2, 1, 1]);
}

#[test]
fn peeling_uses_rounds_and_cliques_include_isolates() {
    let graph = Simple(Lists(&[&[1, 2], &[0, 2], &[0, 1, 3], &[2, 4], &[3], &[]]));
    let mut rounds: Vec<_> = graph.peel(2).collect();
    rounds.iter_mut().for_each(|r| r.sort_unstable());
    assert_eq!(rounds, [vec![4, 5], vec![3]]);
    assert_eq!(
        graph.components().map(|c| c.len()).collect::<Vec<_>>(),
        [5, 1]
    );
    let mut cliques = HashSet::new();
    let _: ControlFlow<()> = graph.maximal_cliques(|clique| {
        let mut clique = clique.to_vec();
        clique.sort_unstable();
        cliques.insert(clique);
        ControlFlow::Continue(())
    });
    assert_eq!(
        cliques,
        HashSet::from([vec![0, 1, 2], vec![2, 3], vec![3, 4], vec![5]])
    );
}

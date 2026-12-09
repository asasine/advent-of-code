# aoc-graph

Graph algorithms over borrowed or computed adjacency. Implement only the access
your algorithm needs: a reachable search does not enumerate all vertices.
Vertex handles need not be ordered or densely indexed.

```rust
use aoc_graph::{BfsExt, from_edges};

let graph = from_edges(|v: &u32| (*v < 4).then(|| (*v + 1, ())));
let depths: Vec<_> = graph.bfs(0).map(|visit| visit.depth).collect();
assert_eq!(depths, [0, 1, 2, 3, 4]);
```

Traversal iterators yield a visit before expanding it. BFS and DFS can stop on
an observer event, including incidences leading to previously discovered
vertices. BFS marks a vertex before reporting `Discover`, reports `Visit` when
it leaves the queue, and reports `Finish` after scanning its eligible outgoing
edges. `depth_limit` includes the boundary but does not expand it.

Filtering an iterator's results does not filter the graph. Use `filter_edges`
to change legal transitions, or `induced_on` to limit the visible vertices too.
Those views do not copy adjacency and retain the underlying index bound.
`IndexedSeen` uses that bound for its dense marks. Other traversal defaults
store only reached vertices; callers can borrow reusable marks or maintain
output maps in observers.

### Supplying storage and composing visitors

Implement `ReadMap` and `WriteMap` independently, or pass a standard hash or
tree map by mutable reference. `IndexedMap::new(graph, slots)` adapts owned
vectors or borrowed arrays, slices, and vectors via `Into<MapSlots>`, without
copying borrowed storage. `dijkstra_with` accepts an initially empty map for
**tentative** distances; use settle events to capture final distances instead.
`dag_fold` accepts the same map traits for completed values, including
preseeded inputs. BFS and DFS accept a separate `Seen` implementation because
testing and marking a vertex is one operation.

Closures implement `Visitor` automatically. Write a reusable visitor when an
operation should work with several storage types or traversal calls. Combine
it with other visitors using `visitors(first, second)`: the first break stops
the search and skips the rest of that event's callbacks. Ordinary `run_with`
still infers a one-off closure's event type.

```rust
use aoc_graph::{BfsEvent, BfsExt, Visitor, WriteMap, from_neighbors, visitors};
use std::{collections::BTreeMap, ops::ControlFlow};

struct Depths<M>(M);
impl<M: WriteMap<u32, usize>, E, B> Visitor<BfsEvent<'_, u32, E>, B> for Depths<M> {
    fn visit(&mut self, event: BfsEvent<'_, u32, E>) -> ControlFlow<B> {
        if let BfsEvent::Visit(visit) = event {
            self.0.put(visit.vertex, visit.depth);
        }
        ControlFlow::Continue(())
    }
}

let graph = from_neighbors(|&v: &u32| (v < 4).then_some(v + 1));
let mut depths = BTreeMap::new();
let stop_at_two = |event: BfsEvent<'_, u32, ()>| match event {
    BfsEvent::Visit(visit) if visit.vertex == 2 => ControlFlow::Break(visit.depth),
    _ => ControlFlow::Continue(()),
};
let found = graph.bfs(0).run_with_visitor(visitors(Depths(&mut depths), stop_at_two));
assert_eq!(found, ControlFlow::Break(2));
assert_eq!(depths, BTreeMap::from([(0, 0), (1, 1), (2, 2)]));
```

Use `dag_fold` for memoized, ordered dependencies, and `count_dag_paths` to sum
parallel alternatives. Reuse a memo only when the graph and evaluation rules
are unchanged. For cyclic graphs, `count_simple_paths` tracks vertices on the
active path and can take exponential time.

Dijkstra uses nonnegative `u64` costs and reports overflow. `optimal_goals`
scans the entire minimum-distance layer, including zero-cost transitions, and
returns the predecessor relation rather than materializing the paths. With
zero-cost cycles its backward traversal identifies vertices on optimal walks.

Connectivity also works directly on an edge-only stream. The caller owns its
ordering and decides when to stop:

```rust
use aoc_graph::DisjointSets;

let mut sets = DisjointSets::new(["a", "b", "c"]);
let pairs = [("a", "b", 2), ("b", "c", 3)];
for edge in sets.consider_edges(pairs.into_iter().take(1)) {
    assert!(edge.unwrap().3.is_some());
}
assert_eq!(sets.component_sizes().collect::<Vec<_>>(), [2, 1]);
```

Rooted traversal and the DAG fold inspect outgoing incidences only for reached
vertices; full-graph algorithms require `Vertices`. Degree peeling and clique
enumeration require simple undirected adjacency, with isolated vertices listed
explicitly. Peeling scans incidences a constant number of times; clique
enumeration builds a neighborhood index once and can take exponential time.

Licensed under Apache-2.0. Puzzle-specific adapters live in `solutions`, under
the repository's MIT license.

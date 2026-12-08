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

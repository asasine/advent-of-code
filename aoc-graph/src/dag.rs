use crate::{Graph, OutEdges, ReadMap, Undirected, VertexIndex, Vertices, WriteMap};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    hash::Hash,
};

pub struct Induced<'g, G: Graph + ?Sized> {
    graph: &'g G,
    order: Vec<G::Vertex>,
    members: HashSet<G::Vertex>,
}

pub fn induced_on<G: Graph + ?Sized>(
    graph: &G,
    vertices: impl IntoIterator<Item = G::Vertex>,
) -> Induced<'_, G>
where
    G::Vertex: Clone + Eq + Hash,
{
    let mut members = HashSet::new();
    let order = vertices
        .into_iter()
        .filter(|v| members.insert(v.clone()))
        .collect();
    Induced {
        graph,
        order,
        members,
    }
}

impl<G: Graph + ?Sized> Graph for Induced<'_, G> {
    type Vertex = G::Vertex;
}
impl<G: Graph + ?Sized> Vertices for Induced<'_, G>
where
    G::Vertex: Clone,
{
    fn vertices(&self) -> impl Iterator<Item = G::Vertex> {
        self.order.iter().cloned()
    }
}
impl<'s, G: OutEdges + ?Sized> OutEdges for Induced<'s, G>
where
    G::Vertex: Eq + Hash,
{
    type Edge<'g>
        = G::Edge<'g>
    where
        Self: 'g;
    fn out_edges<'g>(
        &'g self,
        from: &G::Vertex,
    ) -> impl Iterator<Item = (G::Vertex, G::Edge<'g>)> + use<'g, 's, G> {
        self.members
            .contains(from)
            .then(|| self.graph.out_edges(from))
            .into_iter()
            .flatten()
            .filter(|(to, _)| self.members.contains(to))
    }
}
impl<G: Undirected + ?Sized> Undirected for Induced<'_, G> where G::Vertex: Eq + Hash {}
impl<G: VertexIndex + ?Sized> VertexIndex for Induced<'_, G> {
    fn index(&self, vertex: &G::Vertex) -> usize {
        self.graph.index(vertex)
    }
    fn index_bound(&self) -> usize {
        self.graph.index_bound()
    }
}

/// Compare each edge whose endpoints appear in the order. Missing endpoints
/// are outside the proposed order, so first induce a view for subset semantics.
pub fn is_topological<G>(graph: &G, order: &[G::Vertex]) -> bool
where
    G: OutEdges + ?Sized,
    G::Vertex: Eq + Hash,
{
    let positions: HashMap<_, _> = order.iter().enumerate().map(|(i, v)| (v, i)).collect();
    positions.len() == order.len()
        && order.iter().enumerate().all(|(i, v)| {
            graph
                .out_edges(v)
                .all(|(to, _)| positions.get(&to).is_none_or(|&j| i < j))
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TopologyError<V> {
    Unlisted(V),
    Cycle,
}

/// Kahn's algorithm. Break equal ready priorities by vertex enumeration order.
pub fn topological_order<G, K>(
    graph: &G,
    mut priority: impl FnMut(&G::Vertex) -> K,
) -> Result<Vec<G::Vertex>, TopologyError<G::Vertex>>
where
    G: Vertices + OutEdges + ?Sized,
    G::Vertex: Clone + Eq + Hash,
    K: Ord,
{
    let vertices: Vec<_> = graph.vertices().collect();
    let index: HashMap<_, _> = vertices.iter().enumerate().map(|(i, v)| (v, i)).collect();
    let mut indegree = vec![0; vertices.len()];
    for vertex in &vertices {
        for (to, _) in graph.out_edges(vertex) {
            let i = *index.get(&to).ok_or(TopologyError::Unlisted(to))?;
            indegree[i] += 1;
        }
    }
    let mut ready = BinaryHeap::new();
    for (i, &degree) in indegree.iter().enumerate() {
        if degree == 0 {
            ready.push(Reverse((priority(&vertices[i]), i)));
        }
    }
    let mut order = Vec::new();
    while let Some(Reverse((_, i))) = ready.pop() {
        let vertex = &vertices[i];
        order.push(vertex.clone());
        for (to, _) in graph.out_edges(vertex) {
            let j = index[&to];
            indegree[j] -= 1;
            if indegree[j] == 0 {
                ready.push(Reverse((priority(&vertices[j]), j)));
            }
        }
    }
    if order.len() != vertices.len() {
        return Err(TopologyError::Cycle);
    }
    Ok(order)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DagError<V, E> {
    Cycle(V),
    Evaluate(E),
}

/// Demand-driven postorder evaluation. `seed` can override any vertex without
/// visiting its edges. Child results are ordered and include parallel edges.
/// Reuse `memo` only with the same graph, seed, and reducer.
pub fn dag_fold<'g, G, T, E>(
    graph: &'g G,
    root: G::Vertex,
    memo: &mut (impl ReadMap<G::Vertex, T> + WriteMap<G::Vertex, T> + ?Sized),
    mut seed: impl FnMut(&G::Vertex) -> Result<Option<T>, E>,
    mut reduce: impl FnMut(&G::Vertex, Vec<(G::Edge<'g>, T)>) -> Result<T, E>,
) -> Result<T, DagError<G::Vertex, E>>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone + Eq + Hash,
    T: Clone,
{
    let mut active = HashSet::new();
    let mut stack = Vec::new();
    let mut request = Some(root);
    let mut result = None;
    loop {
        if let Some(vertex) = request.take() {
            result = if let Some(value) = memo.get(&vertex) {
                Some(value.clone())
            } else if !active.insert(vertex.clone()) {
                return Err(DagError::Cycle(vertex));
            } else if let Some(value) = seed(&vertex).map_err(DagError::Evaluate)? {
                active.remove(&vertex);
                memo.put(vertex, value.clone());
                Some(value)
            } else {
                let edges = graph.out_edges(&vertex);
                stack.push((vertex, edges, Vec::new(), None));
                None
            };
        }
        let Some((vertex, edges, children, pending)) = stack.last_mut() else {
            return Ok(result.expect("the root is complete"));
        };
        if let Some(value) = result.take() {
            children.push((pending.take().expect("a child edge is pending"), value));
        }
        if let Some((child, edge)) = edges.next() {
            *pending = Some(edge);
            request = Some(child);
        } else {
            let value = reduce(vertex, std::mem::take(children)).map_err(DagError::Evaluate)?;
            active.remove(vertex);
            memo.put(vertex.clone(), value.clone());
            stack.pop();
            result = Some(value);
        }
    }
}

pub trait DagExt: OutEdges {
    fn topological_order<K: Ord>(
        &self,
        priority: impl FnMut(&Self::Vertex) -> K,
    ) -> Result<Vec<Self::Vertex>, TopologyError<Self::Vertex>>
    where
        Self: Vertices,
        Self::Vertex: Clone + Eq + Hash,
    {
        topological_order(self, priority)
    }

    fn dag_fold<'g, T: Clone, E>(
        &'g self,
        root: Self::Vertex,
        memo: &mut (impl ReadMap<Self::Vertex, T> + WriteMap<Self::Vertex, T> + ?Sized),
        seed: impl FnMut(&Self::Vertex) -> Result<Option<T>, E>,
        reduce: impl FnMut(&Self::Vertex, Vec<(Self::Edge<'g>, T)>) -> Result<T, E>,
    ) -> Result<T, DagError<Self::Vertex, E>>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        dag_fold(self, root, memo, seed, reduce)
    }
}
impl<G: OutEdges + ?Sized> DagExt for G {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountOverflow;

pub trait PathCountExt: OutEdges {
    fn count_dag_paths(
        &self,
        root: Self::Vertex,
        memo: &mut (impl ReadMap<Self::Vertex, usize> + WriteMap<Self::Vertex, usize> + ?Sized),
        mut terminal: impl FnMut(&Self::Vertex) -> Option<usize>,
    ) -> Result<usize, DagError<Self::Vertex, CountOverflow>>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        dag_fold(
            self,
            root,
            memo,
            |v| Ok(terminal(v)),
            |_, children| {
                children.into_iter().try_fold(0usize, |sum, (_, count)| {
                    sum.checked_add(count).ok_or(CountOverflow)
                })
            },
        )
    }

    /// Count vertex-simple paths, allowing distinct parallel edges to count
    /// separately. `terminal` returns the contribution for a terminal path.
    fn count_simple_paths(
        &self,
        root: Self::Vertex,
        terminal: impl FnMut(&[Self::Vertex]) -> Option<usize>,
    ) -> Result<usize, CountOverflow>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        count_simple_paths(self, root, terminal)
    }
}
impl<G: OutEdges + ?Sized> PathCountExt for G {}

pub fn count_simple_paths<G>(
    graph: &G,
    root: G::Vertex,
    mut terminal: impl FnMut(&[G::Vertex]) -> Option<usize>,
) -> Result<usize, CountOverflow>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone + Eq + Hash,
{
    let mut path = Vec::new();
    let mut active = HashSet::new();
    let mut stack = Vec::new();
    let mut next = Some(root);
    let mut count = 0usize;
    loop {
        if let Some(v) = next.take()
            && active.insert(v.clone())
        {
            path.push(v.clone());
            if let Some(value) = terminal(&path) {
                count = count.checked_add(value).ok_or(CountOverflow)?;
                path.pop();
                active.remove(&v);
            } else {
                stack.push(graph.out_edges(&v));
            }
        }
        let Some(edges) = stack.last_mut() else {
            return Ok(count);
        };
        if let Some((v, _)) = edges.next() {
            next = Some(v);
        } else {
            stack.pop();
            active.remove(&path.pop().expect("every frame has a vertex"));
        }
    }
}

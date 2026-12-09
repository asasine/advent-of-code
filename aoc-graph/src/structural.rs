use crate::{Edges, Undirected, Vertices};
use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
    ops::ControlFlow,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Merge {
    pub size: usize,
    pub components: usize,
}

/// Incremental connectivity. Every declared vertex starts as a singleton.
pub struct DisjointSets<V> {
    index: HashMap<V, usize>,
    parents: Vec<usize>,
    sizes: Vec<usize>,
    components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownVertex<V>(pub V);

impl<V: Eq + Hash> DisjointSets<V> {
    pub fn new(vertices: impl IntoIterator<Item = V>) -> Self {
        let mut index = HashMap::new();
        for v in vertices {
            let i = index.len();
            index.entry(v).or_insert(i);
        }
        let n = index.len();
        Self {
            index,
            parents: (0..n).collect(),
            sizes: vec![1; n],
            components: n,
        }
    }

    fn root(&mut self, mut i: usize) -> usize {
        while self.parents[i] != i {
            self.parents[i] = self.parents[self.parents[i]];
            i = self.parents[i];
        }
        i
    }

    pub fn consider(&mut self, a: &V, b: &V) -> Result<Option<Merge>, UnknownVertex<V>>
    where
        V: Clone,
    {
        let a = *self.index.get(a).ok_or_else(|| UnknownVertex(a.clone()))?;
        let b = *self.index.get(b).ok_or_else(|| UnknownVertex(b.clone()))?;
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            return Ok(None);
        }
        if self.sizes[a] < self.sizes[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parents[b] = a;
        self.sizes[a] += self.sizes[b];
        self.sizes[b] = 0;
        self.components -= 1;
        Ok(Some(Merge {
            size: self.sizes[a],
            components: self.components,
        }))
    }

    pub fn component_sizes(&self) -> impl Iterator<Item = usize> + '_ {
        self.sizes.iter().copied().filter(|&size| size > 0)
    }

    /// Yield one outcome per input edge, even if it did not merge components.
    pub fn consider_edges<'a, E>(
        &'a mut self,
        edges: impl IntoIterator<Item = (V, V, E)> + 'a,
    ) -> impl Iterator<Item = Result<(V, V, E, Option<Merge>), UnknownVertex<V>>> + 'a
    where
        V: Clone + 'a,
        E: 'a,
    {
        edges
            .into_iter()
            .map(move |(a, b, edge)| self.consider(&a, &b).map(|merge| (a, b, edge, merge)))
    }
}

pub trait ConnectivityExt: Vertices {
    fn disjoint_sets(&self) -> DisjointSets<Self::Vertex>
    where
        Self::Vertex: Eq + Hash,
    {
        DisjointSets::new(self.vertices())
    }

    fn edge_components(&self) -> Result<DisjointSets<Self::Vertex>, UnknownVertex<Self::Vertex>>
    where
        Self: Edges,
        Self::Vertex: Clone + Eq + Hash,
    {
        let mut sets = self.disjoint_sets();
        for result in sets.consider_edges(self.edges()) {
            result?;
        }
        Ok(sets)
    }
}
impl<G: Vertices + ?Sized> ConnectivityExt for G {}

/// Delete all vertices of live degree below `minimum` in synchronous rounds.
/// Each incidence is inspected a constant number of times.
pub fn peel<G>(graph: &G, minimum: usize) -> impl Iterator<Item = Vec<G::Vertex>>
where
    G: Vertices + Undirected + ?Sized,
    G::Vertex: Clone + Eq + Hash,
{
    let mut degrees = HashMap::new();
    let mut ready = Vec::new();
    for v in graph.vertices() {
        let degree = graph.out_edges(&v).count();
        if degree < minimum {
            ready.push(v);
        } else {
            degrees.insert(v, degree);
        }
    }
    std::iter::from_fn(move || {
        if ready.is_empty() {
            return None;
        }
        let removed = std::mem::take(&mut ready);
        for v in &removed {
            for (neighbor, _) in graph.out_edges(v) {
                if let Some(degree) = degrees.get_mut(&neighbor) {
                    *degree -= 1;
                    if *degree < minimum {
                        degrees.remove(&neighbor);
                        ready.push(neighbor);
                    }
                }
            }
        }
        Some(removed)
    })
}

pub trait PeelExt: Vertices + Undirected {
    fn peel(&self, minimum: usize) -> impl Iterator<Item = Vec<Self::Vertex>>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        peel(self, minimum)
    }
}
impl<G: Vertices + Undirected + ?Sized> PeelExt for G {}

/// Enumerate maximal cliques of a finite simple undirected graph. Vertices
/// within a clique and cliques themselves need not arrive in any fixed order.
pub fn maximal_cliques<G, B>(
    graph: &G,
    mut observe: impl FnMut(&[G::Vertex]) -> ControlFlow<B>,
) -> ControlFlow<B>
where
    G: Vertices + Undirected + ?Sized,
    G::Vertex: Clone + Eq + Hash,
{
    fn search<V: Clone + Eq + Hash, B>(
        adjacency: &HashMap<V, HashSet<V>>,
        clique: &mut Vec<V>,
        mut candidates: HashSet<V>,
        mut excluded: HashSet<V>,
        observe: &mut impl FnMut(&[V]) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if candidates.is_empty() && excluded.is_empty() {
            return observe(clique);
        }
        let pivot = candidates
            .iter()
            .chain(&excluded)
            .max_by_key(|v| adjacency[*v].intersection(&candidates).count())
            .expect("a pivot exists");
        let branches: Vec<_> = candidates.difference(&adjacency[pivot]).cloned().collect();
        for vertex in branches {
            let neighbors = &adjacency[&vertex];
            clique.push(vertex.clone());
            search(
                adjacency,
                clique,
                &candidates & neighbors,
                &excluded & neighbors,
                observe,
            )?;
            clique.pop();
            candidates.remove(&vertex);
            excluded.insert(vertex);
        }
        ControlFlow::Continue(())
    }

    let adjacency: HashMap<_, _> = graph
        .vertices()
        .map(|v| {
            let neighbors = graph.out_edges(&v).map(|(to, _)| to).collect();
            (v, neighbors)
        })
        .collect();
    if adjacency.is_empty() {
        return ControlFlow::Continue(());
    }
    search(
        &adjacency,
        &mut Vec::new(),
        adjacency.keys().cloned().collect(),
        HashSet::new(),
        &mut observe,
    )
}

pub trait CliqueExt: Vertices + Undirected {
    fn maximal_cliques<B>(
        &self,
        observe: impl FnMut(&[Self::Vertex]) -> ControlFlow<B>,
    ) -> ControlFlow<B>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        maximal_cliques(self, observe)
    }
}
impl<G: Vertices + Undirected + ?Sized> CliqueExt for G {}

#![doc = include_str!("../README.md")]

mod dag;
mod property;
mod shortest;
mod structural;
mod traversal;
mod visitor;

pub use {dag::*, property::*, shortest::*, structural::*, traversal::*, visitor::*};

pub trait Graph {
    type Vertex;
}

/// Access outgoing incidences, preserving order and parallel edges.
pub trait OutEdges: Graph {
    type Edge<'g>
    where
        Self: 'g;

    fn out_edges<'g>(
        &'g self,
        from: &Self::Vertex,
    ) -> impl Iterator<Item = (Self::Vertex, Self::Edge<'g>)> + use<'g, Self>;
}

/// Enumerate each vertex exactly once, including isolated vertices.
pub trait Vertices: Graph {
    fn vertices(&self) -> impl Iterator<Item = Self::Vertex>;
}

pub trait Edges: Graph {
    type Edge<'g>
    where
        Self: 'g;

    fn edges(&self) -> impl Iterator<Item = (Self::Vertex, Self::Vertex, Self::Edge<'_>)>;
}

/// Every adjacency has a reverse adjacency. Peeling and cliques additionally
/// require a simple graph (no parallel edges or loops).
pub trait Undirected: OutEdges {}

pub trait Successor: Graph {
    fn successor(&self, vertex: &Self::Vertex) -> Option<Self::Vertex>;
}

/// A stable, injective mapping; unused slots are allowed.
pub trait VertexIndex: Graph {
    fn index(&self, vertex: &Self::Vertex) -> usize;
    fn index_bound(&self) -> usize;
}

pub struct Adjacency<V, F, U = ()> {
    outgoing: F,
    marker: std::marker::PhantomData<fn(V) -> U>,
}

pub fn from_edges<V, F, I, E>(outgoing: F) -> Adjacency<V, F, I>
where
    F: Fn(&V) -> I,
    I: IntoIterator<Item = (V, E)>,
{
    Adjacency {
        outgoing,
        marker: std::marker::PhantomData,
    }
}

pub fn from_neighbors<V, F, I>(neighbors: F) -> Neighbors<V, F, I>
where
    F: Fn(&V) -> I,
    I: IntoIterator<Item = V>,
{
    Neighbors(neighbors, std::marker::PhantomData)
}

pub struct Neighbors<V, F, I>(F, std::marker::PhantomData<fn(V) -> I>);

impl<V, F, I> Graph for Neighbors<V, F, I> {
    type Vertex = V;
}

impl<V, F, I> OutEdges for Neighbors<V, F, I>
where
    F: Fn(&V) -> I,
    I: IntoIterator<Item = V>,
{
    type Edge<'g>
        = ()
    where
        Self: 'g;
    fn out_edges<'g>(&'g self, from: &V) -> impl Iterator<Item = (V, ())> + use<'g, V, F, I> {
        (self.0)(from).into_iter().map(|n| (n, ()))
    }
}

impl<V, F, I> Graph for Adjacency<V, F, I> {
    type Vertex = V;
}

impl<V, F, I, E> OutEdges for Adjacency<V, F, I>
where
    F: Fn(&V) -> I,
    I: IntoIterator<Item = (V, E)>,
{
    type Edge<'g>
        = E
    where
        Self: 'g;

    fn out_edges<'g>(&'g self, from: &V) -> impl Iterator<Item = (V, E)> + use<'g, V, F, I, E> {
        (self.outgoing)(from).into_iter()
    }
}

pub struct Transition<V, F>(F, std::marker::PhantomData<fn(V)>);

pub fn from_successor<V, F: Fn(&V) -> Option<V>>(next: F) -> Transition<V, F> {
    Transition(next, std::marker::PhantomData)
}

impl<V, F> Graph for Transition<V, F> {
    type Vertex = V;
}

impl<V, F: Fn(&V) -> Option<V>> Successor for Transition<V, F> {
    fn successor(&self, vertex: &V) -> Option<V> {
        (self.0)(vertex)
    }
}

impl<V, F: Fn(&V) -> Option<V>> OutEdges for Transition<V, F> {
    type Edge<'g>
        = ()
    where
        Self: 'g;
    fn out_edges<'g>(&'g self, from: &V) -> impl Iterator<Item = (V, ())> + use<'g, V, F> {
        self.successor(from).into_iter().map(|vertex| (vertex, ()))
    }
}

/// A borrowed adjacency view that retains exactly the incidences whose
/// ordered endpoints satisfy `keep`. Payloads, order, and indices are unchanged.
pub fn filter_edges<G, F>(graph: &G, keep: F) -> FilterEdges<'_, G, F>
where
    G: Graph + ?Sized,
    F: Fn(&G::Vertex, &G::Vertex) -> bool,
{
    FilterEdges { graph, keep }
}

pub struct FilterEdges<'a, G: ?Sized, F> {
    graph: &'a G,
    keep: F,
}

impl<G: Graph + ?Sized, F> Graph for FilterEdges<'_, G, F> {
    type Vertex = G::Vertex;
}
impl<'a, G, F> OutEdges for FilterEdges<'a, G, F>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone,
    F: Fn(&G::Vertex, &G::Vertex) -> bool,
{
    type Edge<'g>
        = G::Edge<'g>
    where
        Self: 'g;
    fn out_edges<'g>(
        &'g self,
        from: &G::Vertex,
    ) -> impl Iterator<Item = (G::Vertex, G::Edge<'g>)> + use<'g, 'a, G, F> {
        let from = from.clone();
        self.graph
            .out_edges(&from)
            .filter(move |(to, _)| (self.keep)(&from, to))
    }
}
impl<G: Vertices + ?Sized, F> Vertices for FilterEdges<'_, G, F> {
    fn vertices(&self) -> impl Iterator<Item = G::Vertex> {
        self.graph.vertices()
    }
}
impl<G: VertexIndex + ?Sized, F> VertexIndex for FilterEdges<'_, G, F> {
    fn index(&self, vertex: &G::Vertex) -> usize {
        self.graph.index(vertex)
    }
    fn index_bound(&self) -> usize {
        self.graph.index_bound()
    }
}

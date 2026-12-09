use crate::{Graph, OutEdges, Successor, Undirected, VertexIndex, Vertices, Visitor};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::Hash,
    ops::ControlFlow,
};

/// Marks a vertex, returning true only on its first insertion.
pub trait Seen<V> {
    fn mark(&mut self, vertex: &V) -> bool;
}

impl<V: Clone + Eq + Hash> Seen<V> for HashSet<V> {
    fn mark(&mut self, vertex: &V) -> bool {
        self.insert(vertex.clone())
    }
}

pub struct IndexedSeen<'g, G: VertexIndex + ?Sized> {
    graph: &'g G,
    marks: Vec<bool>,
}

impl<'g, G: VertexIndex + ?Sized> IndexedSeen<'g, G> {
    pub fn new(graph: &'g G) -> Self {
        Self {
            graph,
            marks: vec![false; graph.index_bound()],
        }
    }

    pub fn clear(&mut self) {
        self.marks.fill(false);
    }

    pub fn marked_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.marks
            .iter()
            .enumerate()
            .filter_map(|(i, &seen)| seen.then_some(i))
    }
}

impl<G: VertexIndex + ?Sized> Seen<G::Vertex> for IndexedSeen<'_, G> {
    fn mark(&mut self, vertex: &G::Vertex) -> bool {
        !std::mem::replace(&mut self.marks[self.graph.index(vertex)], true)
    }
}

impl<V, S: Seen<V>> Seen<V> for &mut S {
    fn mark(&mut self, vertex: &V) -> bool {
        (**self).mark(vertex)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit<V> {
    pub vertex: V,
    pub depth: usize,
}

pub enum BfsEvent<'a, V, E> {
    Discover {
        from: Option<(&'a V, &'a E)>,
        visit: &'a Visit<V>,
    },
    Visit(&'a Visit<V>),
    ExamineEdge {
        from: &'a V,
        to: &'a V,
        edge: &'a E,
    },
    Finish(&'a Visit<V>),
}

impl<V, E> Copy for BfsEvent<'_, V, E> {}
impl<V, E> Clone for BfsEvent<'_, V, E> {
    fn clone(&self) -> Self {
        *self
    }
}

pub struct Bfs<'g, G: OutEdges + ?Sized, S = HashSet<<G as Graph>::Vertex>> {
    graph: &'g G,
    source: Option<G::Vertex>,
    pending: Option<Visit<G::Vertex>>,
    queue: VecDeque<Visit<G::Vertex>>,
    limit: Option<usize>,
    seen: S,
}

pub fn bfs<G>(graph: &G, start: G::Vertex) -> Bfs<'_, G>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone + Eq + Hash,
{
    Bfs::with_seen(graph, start, HashSet::new())
}

impl<'g, G: OutEdges + ?Sized, S: Seen<G::Vertex>> Bfs<'g, G, S> {
    /// Use caller-owned marks. Clear reused scratch first for an independent search.
    pub fn with_seen(graph: &'g G, start: G::Vertex, seen: S) -> Self {
        Self {
            graph,
            source: Some(start),
            pending: None,
            queue: VecDeque::new(),
            limit: None,
            seen,
        }
    }

    /// Include vertices at this depth without expanding them. `None` removes
    /// the limit.
    pub fn depth_limit(mut self, limit: impl Into<Option<usize>>) -> Self {
        self.limit = limit.into();
        self
    }

    fn advance<B>(
        &mut self,
        observe: &mut impl FnMut(BfsEvent<'_, G::Vertex, G::Edge<'g>>) -> ControlFlow<B>,
    ) -> ControlFlow<B, Option<Visit<G::Vertex>>>
    where
        G::Vertex: Clone,
    {
        if let Some(vertex) = self.source.take()
            && self.seen.mark(&vertex)
        {
            self.queue.push_back(Visit { vertex, depth: 0 });
            observe(BfsEvent::Discover {
                from: None,
                visit: &self.queue[0],
            })?;
        }
        if let Some(visit) = self.pending.take() {
            if self.limit.is_none_or(|limit| visit.depth < limit) {
                for (vertex, edge) in self.graph.out_edges(&visit.vertex) {
                    observe(BfsEvent::ExamineEdge {
                        from: &visit.vertex,
                        to: &vertex,
                        edge: &edge,
                    })?;
                    if self.seen.mark(&vertex) {
                        self.queue.push_back(Visit {
                            vertex,
                            depth: visit.depth + 1,
                        });
                        observe(BfsEvent::Discover {
                            from: Some((&visit.vertex, &edge)),
                            visit: self.queue.back().unwrap(),
                        })?;
                    }
                }
            }
            observe(BfsEvent::Finish(&visit))?;
        }
        let visit = self.queue.pop_front();
        if let Some(visit) = &visit {
            observe(BfsEvent::Visit(visit))?;
        }
        self.pending = visit.clone();
        ControlFlow::Continue(visit)
    }

    /// Consume the search, stopping immediately on a visitor break.
    pub fn run_with<B>(
        mut self,
        mut observe: impl FnMut(BfsEvent<'_, G::Vertex, G::Edge<'g>>) -> ControlFlow<B>,
    ) -> ControlFlow<B>
    where
        G::Vertex: Clone,
    {
        while self.advance(&mut observe)?.is_some() {}
        ControlFlow::Continue(())
    }

    /// Like `run_with`, but also accepts reusable and composed visitors.
    pub fn run_with_visitor<B>(
        self,
        mut visitor: impl for<'a> Visitor<BfsEvent<'a, G::Vertex, G::Edge<'g>>, B>,
    ) -> ControlFlow<B>
    where
        G::Vertex: Clone,
    {
        self.run_with(|event| visitor.visit(event))
    }
}

impl<G: OutEdges + ?Sized, S: Seen<G::Vertex>> Iterator for Bfs<'_, G, S>
where
    G::Vertex: Clone,
{
    type Item = Visit<G::Vertex>;
    fn next(&mut self) -> Option<Self::Item> {
        match self.advance(&mut |_| ControlFlow::<std::convert::Infallible>::Continue(())) {
            ControlFlow::Continue(visit) => visit,
            ControlFlow::Break(never) => match never {},
        }
    }
}

pub trait BfsExt: OutEdges {
    fn bfs(&self, start: Self::Vertex) -> Bfs<'_, Self>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        bfs(self, start)
    }

    /// Run with caller-supplied marks instead of a hash set.
    fn bfs_with_seen<S: Seen<Self::Vertex>>(
        &self,
        start: Self::Vertex,
        seen: S,
    ) -> Bfs<'_, Self, S> {
        Bfs::with_seen(self, start, seen)
    }
}
impl<G: OutEdges + ?Sized> BfsExt for G {}

/// Record the first edge into each non-source vertex, stopping before expanding
/// the first matching visit. `label` can extract an owned edge ID.
pub fn bfs_to<'g, G, E>(
    graph: &'g G,
    start: G::Vertex,
    mut goal: impl FnMut(&G::Vertex) -> bool,
    mut label: impl FnMut(&G::Edge<'g>) -> E,
) -> Option<(Visit<G::Vertex>, Parents<G::Vertex, E>)>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone + Eq + Hash,
{
    let mut parents = Parents(HashMap::new());
    match bfs(graph, start).run_with(|event| {
        match event {
            BfsEvent::Discover {
                from: Some((from, edge)),
                visit,
            } => {
                parents
                    .0
                    .insert(visit.vertex.clone(), (from.clone(), label(edge)));
            }
            BfsEvent::Visit(visit) if goal(&visit.vertex) => {
                return ControlFlow::Break(visit.clone());
            }
            _ => {}
        }
        ControlFlow::Continue(())
    }) {
        ControlFlow::Break(goal) => Some((goal, parents)),
        ControlFlow::Continue(()) => None,
    }
}

pub struct Parents<V, E>(HashMap<V, (V, E)>);

impl<V: Eq + Hash, E> Parents<V, E> {
    /// The goal first, then parents up to and including the root.
    pub fn vertices_to_root<'a>(&'a self, goal: &'a V) -> impl Iterator<Item = &'a V> {
        std::iter::successors(Some(goal), |&v| self.0.get(v).map(|(p, _)| p))
    }

    /// Edge labels in reverse path order.
    pub fn edges_to_root<'a>(&'a self, goal: &'a V) -> impl Iterator<Item = &'a E> {
        self.vertices_to_root(goal)
            .filter_map(|v| self.0.get(v).map(|(_, e)| e))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DfsEvent<V> {
    Discover(V),
    Finish(V),
}

pub enum DfsObservation<'a, V, E> {
    Discover(&'a V),
    ExamineEdge { from: &'a V, to: &'a V, edge: &'a E },
    Finish(&'a V),
}

impl<V, E> Copy for DfsObservation<'_, V, E> {}
impl<V, E> Clone for DfsObservation<'_, V, E> {
    fn clone(&self) -> Self {
        *self
    }
}

pub fn dfs<G>(graph: &G, root: G::Vertex) -> impl Iterator<Item = DfsEvent<G::Vertex>>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone + Eq + Hash,
{
    let mut seen = HashSet::new();
    dfs_with(
        graph,
        root,
        move |v| seen.mark(v),
        |_| ControlFlow::<std::convert::Infallible>::Continue(()),
    )
    .map(|event| match event {
        Ok(event) => event,
        Err(never) => match never {},
    })
}

fn dfs_with<'g, G, B>(
    graph: &'g G,
    root: G::Vertex,
    mut mark: impl FnMut(&G::Vertex) -> bool,
    mut observe: impl FnMut(DfsObservation<'_, G::Vertex, G::Edge<'g>>) -> ControlFlow<B>,
) -> impl Iterator<Item = Result<DfsEvent<G::Vertex>, B>>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone,
{
    let mut next = Some(root);
    let mut expand: Option<G::Vertex> = None;
    let mut stack = Vec::new();
    std::iter::from_fn(move || -> Option<Result<_, B>> {
        macro_rules! emit {
            ($event:expr) => {
                if let ControlFlow::Break(value) = observe($event) {
                    stack.clear();
                    return Some(Err(value));
                }
            };
        }
        if let Some(v) = expand.take() {
            stack.push((v.clone(), graph.out_edges(&v)));
        }
        loop {
            if let Some(v) = next.take()
                && mark(&v)
            {
                emit!(DfsObservation::Discover(&v));
                expand = Some(v.clone());
                return Some(Ok(DfsEvent::Discover(v)));
            }
            let (from, edges) = stack.last_mut()?;
            match edges.next() {
                Some((to, edge)) => {
                    emit!(DfsObservation::ExamineEdge {
                        from,
                        to: &to,
                        edge: &edge
                    });
                    next = Some(to);
                }
                None => {
                    let (vertex, _) = stack.pop().unwrap();
                    emit!(DfsObservation::Finish(&vertex));
                    return Some(Ok(DfsEvent::Finish(vertex)));
                }
            }
        }
    })
}

pub fn components<G>(graph: &G) -> impl Iterator<Item = Vec<G::Vertex>>
where
    G: Vertices + Undirected + ?Sized,
    G::Vertex: Clone + Eq + Hash,
{
    let mut seen = HashSet::new();
    graph.vertices().filter_map(move |root| {
        if seen.contains(&root) {
            return None;
        }
        Some(
            dfs_with(
                graph,
                root,
                |v| seen.mark(v),
                |_| ControlFlow::<std::convert::Infallible>::Continue(()),
            )
            .filter_map(|event| match event {
                Ok(DfsEvent::Discover(v)) => Some(v),
                Ok(DfsEvent::Finish(_)) => None,
                Err(never) => match never {},
            })
            .collect(),
        )
    })
}

pub trait DfsExt: OutEdges {
    fn dfs(&self, root: Self::Vertex) -> impl Iterator<Item = DfsEvent<Self::Vertex>>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        dfs(self, root)
    }

    /// Observe all examined incidences, including edges to already seen vertices.
    fn dfs_run_with<'g, B>(
        &'g self,
        root: Self::Vertex,
        observe: impl FnMut(DfsObservation<'_, Self::Vertex, Self::Edge<'g>>) -> ControlFlow<B>,
    ) -> ControlFlow<B>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        self.dfs_with_visitor(root, HashSet::new(), observe)
    }

    /// Observe a DFS using caller-supplied marks.
    fn dfs_with_visitor<'g, B>(
        &'g self,
        root: Self::Vertex,
        mut seen: impl Seen<Self::Vertex>,
        mut visitor: impl for<'a> Visitor<DfsObservation<'a, Self::Vertex, Self::Edge<'g>>, B>,
    ) -> ControlFlow<B>
    where
        Self::Vertex: Clone,
    {
        for event in dfs_with(self, root, |v| seen.mark(v), |event| visitor.visit(event)) {
            if let Err(value) = event {
                return ControlFlow::Break(value);
            }
        }
        ControlFlow::Continue(())
    }

    fn components(&self) -> impl Iterator<Item = Vec<Self::Vertex>>
    where
        Self: Vertices + Undirected,
        Self::Vertex: Clone + Eq + Hash,
    {
        components(self)
    }
}
impl<G: OutEdges + ?Sized> DfsExt for G {}

#[derive(Debug, PartialEq, Eq)]
pub enum WalkEnd<V> {
    Exit,
    Repeat(V),
    Goal(V),
}

pub fn walk<G, S>(
    graph: &G,
    start: G::Vertex,
    mut seen: S,
    mut step: impl FnMut(&G::Vertex) -> ControlFlow<()>,
) -> WalkEnd<G::Vertex>
where
    G: Successor + ?Sized,
    S: Seen<G::Vertex>,
{
    let mut next = Some(start);
    while let Some(v) = next {
        if !seen.mark(&v) {
            return WalkEnd::Repeat(v);
        }
        if step(&v).is_break() {
            return WalkEnd::Goal(v);
        }
        next = graph.successor(&v);
    }
    WalkEnd::Exit
}

pub trait SuccessorExt: Successor {
    fn walk(
        &self,
        start: Self::Vertex,
        step: impl FnMut(&Self::Vertex) -> ControlFlow<()>,
    ) -> WalkEnd<Self::Vertex>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        walk(self, start, HashSet::new(), step)
    }
}
impl<G: Successor + ?Sized> SuccessorExt for G {}

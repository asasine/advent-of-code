use crate::{Graph, OutEdges, ReadMap, Visitor, WriteMap};
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
    ops::ControlFlow,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled<V> {
    pub vertex: V,
    pub distance: u64,
}

impl<V> PartialEq for HeapEntry<V> {
    fn eq(&self, other: &Self) -> bool {
        self.0.distance == other.0.distance
    }
}
impl<V> Eq for HeapEntry<V> {}
impl<V> Ord for HeapEntry<V> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.distance.cmp(&self.0.distance)
    }
}
impl<V> PartialOrd for HeapEntry<V> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
struct HeapEntry<V>(Settled<V>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DistanceOverflow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relaxation {
    Improved,
    Tied,
    Rejected,
}

pub enum DijkstraEvent<'a, V, E> {
    Settle(&'a Settled<V>),
    Relax {
        from: &'a V,
        to: &'a V,
        edge: &'a E,
        distance: u64,
        outcome: Relaxation,
    },
}

impl<V, E> Copy for DijkstraEvent<'_, V, E> {}
impl<V, E> Clone for DijkstraEvent<'_, V, E> {
    fn clone(&self) -> Self {
        *self
    }
}

pub struct Dijkstra<'g, G: OutEdges + ?Sized, W, M = HashMap<<G as Graph>::Vertex, u64>> {
    graph: &'g G,
    weight: W,
    queue: BinaryHeap<HeapEntry<G::Vertex>>,
    distances: M,
    pending: Option<Settled<G::Vertex>>,
    failed: bool,
}

pub fn dijkstra<'g, G, W>(graph: &'g G, start: G::Vertex, weight: W) -> Dijkstra<'g, G, W>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone + Eq + Hash,
    W: FnMut(&G::Edge<'g>) -> u64,
{
    dijkstra_with(graph, start, weight, HashMap::new())
}

/// Use caller-provided tentative distance storage, initially empty. On early
/// stop it can contain distances that have not been finalized. Clear it before
/// starting an independent search. A visitor can record `Settle` events for
/// final distances without exposing tentative entries as results.
pub fn dijkstra_with<'g, G, W, M>(
    graph: &'g G,
    start: G::Vertex,
    weight: W,
    mut distances: M,
) -> Dijkstra<'g, G, W, M>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone,
    W: FnMut(&G::Edge<'g>) -> u64,
    M: ReadMap<G::Vertex, u64> + WriteMap<G::Vertex, u64>,
{
    distances.put(start.clone(), 0);
    Dijkstra {
        graph,
        weight,
        queue: BinaryHeap::from([HeapEntry(Settled {
            vertex: start,
            distance: 0,
        })]),
        distances,
        pending: None,
        failed: false,
    }
}

impl<'g, G, W, M> Dijkstra<'g, G, W, M>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone,
    W: FnMut(&G::Edge<'g>) -> u64,
    M: ReadMap<G::Vertex, u64> + WriteMap<G::Vertex, u64>,
{
    fn advance<B>(
        &mut self,
        bound: Option<u64>,
        observe: &mut impl FnMut(DijkstraEvent<'_, G::Vertex, G::Edge<'g>>) -> ControlFlow<B>,
    ) -> Result<ControlFlow<B, Option<Settled<G::Vertex>>>, DistanceOverflow> {
        if self.failed {
            return Ok(ControlFlow::Continue(None));
        }
        if let Some(Settled {
            vertex: from,
            distance,
        }) = self.pending.take()
        {
            for (to, edge) in self.graph.out_edges(&from) {
                let weight = (self.weight)(&edge);
                if bound.is_some_and(|limit| weight > limit - distance) {
                    continue;
                }
                let Some(distance) = distance.checked_add(weight) else {
                    self.failed = true;
                    return Err(DistanceOverflow);
                };
                let outcome = match self.distances.get(&to).map(|known| distance.cmp(known)) {
                    None | Some(Ordering::Less) => {
                        self.distances.put(to.clone(), distance);
                        self.queue.push(HeapEntry(Settled {
                            vertex: to.clone(),
                            distance,
                        }));
                        Relaxation::Improved
                    }
                    Some(Ordering::Equal) => Relaxation::Tied,
                    Some(Ordering::Greater) => Relaxation::Rejected,
                };
                if let ControlFlow::Break(value) = observe(DijkstraEvent::Relax {
                    from: &from,
                    to: &to,
                    edge: &edge,
                    distance,
                    outcome,
                }) {
                    return Ok(ControlFlow::Break(value));
                }
            }
        }
        while let Some(HeapEntry(visit)) = self.queue.pop() {
            if bound.is_some_and(|limit| visit.distance > limit) {
                break;
            }
            if self.distances.get(&visit.vertex) != Some(&visit.distance) {
                continue;
            }
            if let ControlFlow::Break(value) = observe(DijkstraEvent::Settle(&visit)) {
                return Ok(ControlFlow::Break(value));
            }
            self.pending = Some(visit.clone());
            return Ok(ControlFlow::Continue(Some(visit)));
        }
        Ok(ControlFlow::Continue(None))
    }

    pub fn run_with<B>(
        mut self,
        mut observe: impl FnMut(DijkstraEvent<'_, G::Vertex, G::Edge<'g>>) -> ControlFlow<B>,
    ) -> Result<ControlFlow<B>, DistanceOverflow> {
        loop {
            match self.advance(None, &mut observe)? {
                ControlFlow::Continue(Some(_)) => {}
                ControlFlow::Continue(None) => return Ok(ControlFlow::Continue(())),
                ControlFlow::Break(value) => return Ok(ControlFlow::Break(value)),
            }
        }
    }

    /// Like `run_with`, but also accepts reusable and composed visitors.
    pub fn run_with_visitor<B>(
        self,
        mut visitor: impl for<'a> Visitor<DijkstraEvent<'a, G::Vertex, G::Edge<'g>>, B>,
    ) -> Result<ControlFlow<B>, DistanceOverflow> {
        self.run_with(|event| visitor.visit(event))
    }

    /// Find every matching vertex at the best distance and retain all tied
    /// predecessor incidences. Zero-cost cycles describe walks, not simple paths.
    fn optimal_goals(
        mut self,
        mut goal: impl FnMut(&G::Vertex) -> bool,
    ) -> Result<Option<OptimalGoals<G::Vertex>>, DistanceOverflow>
    where
        G::Vertex: Eq + Hash,
    {
        let mut distance = None;
        let mut goals = Vec::new();
        let mut parents = HashMap::<_, Vec<_>>::new();
        loop {
            let visit = self.advance(distance, &mut |event| -> ControlFlow<
                std::convert::Infallible,
            > {
                if let DijkstraEvent::Relax {
                    from, to, outcome, ..
                } = event
                {
                    match outcome {
                        Relaxation::Improved => {
                            parents.insert(to.clone(), vec![from.clone()]);
                        }
                        Relaxation::Tied => {
                            parents.entry(to.clone()).or_default().push(from.clone())
                        }
                        Relaxation::Rejected => {}
                    }
                }
                ControlFlow::Continue(())
            })?;
            match visit {
                ControlFlow::Continue(Some(visit)) => {
                    if goal(&visit.vertex) {
                        distance = Some(visit.distance);
                        goals.push(visit.vertex);
                    }
                }
                ControlFlow::Continue(None) => break,
                ControlFlow::Break(never) => match never {},
            }
        }
        Ok(distance.map(|distance| OptimalGoals {
            distance,
            goals,
            parents,
        }))
    }
}

impl<'g, G, W, M> Iterator for Dijkstra<'g, G, W, M>
where
    G: OutEdges + ?Sized,
    G::Vertex: Clone,
    W: FnMut(&G::Edge<'g>) -> u64,
    M: ReadMap<G::Vertex, u64> + WriteMap<G::Vertex, u64>,
{
    type Item = Result<Settled<G::Vertex>, DistanceOverflow>;
    fn next(&mut self) -> Option<Self::Item> {
        match self.advance(None, &mut |_| {
            ControlFlow::<std::convert::Infallible>::Continue(())
        }) {
            Ok(ControlFlow::Continue(visit)) => visit.map(Ok),
            Ok(ControlFlow::Break(never)) => match never {},
            Err(error) => Some(Err(error)),
        }
    }
}

pub struct OptimalGoals<V> {
    pub distance: u64,
    pub goals: Vec<V>,
    parents: HashMap<V, Vec<V>>,
}

impl<V: Eq + Hash> OptimalGoals<V> {
    pub fn predecessors(&self, vertex: &V) -> &[V] {
        self.parents.get(vertex).map_or(&[], Vec::as_slice)
    }

    pub fn vertices_on_optimal_walks(&self) -> impl Iterator<Item = &V> {
        let mut seen = std::collections::HashSet::new();
        let mut pending: Vec<_> = self.goals.iter().collect();
        std::iter::from_fn(move || {
            while let Some(v) = pending.pop() {
                if seen.insert(v) {
                    pending.extend(self.predecessors(v));
                    return Some(v);
                }
            }
            None
        })
    }
}

pub trait ShortestPathExt: OutEdges {
    fn dijkstra<'g, W>(&'g self, start: Self::Vertex, weight: W) -> Dijkstra<'g, Self, W>
    where
        Self::Vertex: Clone + Eq + Hash,
        W: FnMut(&Self::Edge<'g>) -> u64,
    {
        dijkstra(self, start, weight)
    }

    /// Use an initially empty caller-owned tentative distance map.
    fn dijkstra_with<'g, W, M>(
        &'g self,
        start: Self::Vertex,
        weight: W,
        distances: M,
    ) -> Dijkstra<'g, Self, W, M>
    where
        Self::Vertex: Clone,
        W: FnMut(&Self::Edge<'g>) -> u64,
        M: ReadMap<Self::Vertex, u64> + WriteMap<Self::Vertex, u64>,
    {
        dijkstra_with(self, start, weight, distances)
    }

    /// Search the full best-distance layer and collect tied predecessors.
    fn optimal_goals<'g>(
        &'g self,
        start: Self::Vertex,
        weight: impl FnMut(&Self::Edge<'g>) -> u64,
        goal: impl FnMut(&Self::Vertex) -> bool,
    ) -> Result<Option<OptimalGoals<Self::Vertex>>, DistanceOverflow>
    where
        Self::Vertex: Clone + Eq + Hash,
    {
        dijkstra(self, start, weight).optimal_goals(goal)
    }
}
impl<G: OutEdges + ?Sized> ShortestPathExt for G {}

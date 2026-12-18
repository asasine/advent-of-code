use core::{cell::Cell, hash::Hash};

use super::{Graph, OutEdges};

/// A vertex whose clone and hash operations increment caller-owned counters.
#[derive(Debug)]
pub struct TrackedVertex<'a> {
    id: usize,
    clones: &'a Cell<usize>,
    hashes: &'a Cell<usize>,
}

impl<'a> TrackedVertex<'a> {
    pub fn new(id: usize, clones: &'a Cell<usize>, hashes: &'a Cell<usize>) -> Self {
        Self { id, clones, hashes }
    }
}

impl Clone for TrackedVertex<'_> {
    fn clone(&self) -> Self {
        self.clones.set(self.clones.get() + 1);
        Self::new(self.id, self.clones, self.hashes)
    }
}

impl PartialEq for TrackedVertex<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for TrackedVertex<'_> {}

impl Hash for TrackedVertex<'_> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.hashes.set(self.hashes.get() + 1);
        self.id.hash(state);
    }
}

/// A fixture with edges from vertex 0 to vertices 0 and 1. It uses edge IDs
/// so resolving an endpoint does not itself clone a tracked vertex.
pub struct TrackedGraph<'a> {
    clones: &'a Cell<usize>,
    hashes: &'a Cell<usize>,
}

impl<'a> TrackedGraph<'a> {
    pub fn new(clones: &'a Cell<usize>, hashes: &'a Cell<usize>) -> Self {
        Self { clones, hashes }
    }

    pub fn vertex(&self, id: usize) -> TrackedVertex<'a> {
        TrackedVertex::new(id, self.clones, self.hashes)
    }
}

impl<'a> Graph for TrackedGraph<'a> {
    type Vertex = TrackedVertex<'a>;
    type Edge = usize;
}

impl OutEdges for TrackedGraph<'_> {
    fn out_edges(&self, source: &Self::Vertex) -> impl IntoIterator<Item = usize> {
        let last = if source.id == 0 { 2 } else { 0 };
        0..last
    }

    fn source(&self, _: &usize) -> Self::Vertex {
        self.vertex(0)
    }

    fn target(&self, edge: &usize) -> Self::Vertex {
        self.vertex(*edge)
    }
}

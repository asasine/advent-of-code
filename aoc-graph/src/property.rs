use crate::VertexIndex;
use std::{
    collections::{BTreeMap, HashMap},
    hash::{BuildHasher, Hash},
};

/// A borrowed lookup. Missing properties are distinct from default values.
pub trait ReadMap<K, V> {
    fn get(&self, key: &K) -> Option<&V>;
}

/// Storage for optional properties keyed by a graph handle.
pub trait WriteMap<K, V> {
    /// Set or replace the property. If the map also implements `ReadMap`,
    /// subsequent reads of this key must return the written value.
    fn put(&mut self, key: K, value: V);
}

impl<K: Eq + Hash, V, S: BuildHasher> ReadMap<K, V> for HashMap<K, V, S> {
    fn get(&self, key: &K) -> Option<&V> {
        HashMap::get(self, key)
    }
}
impl<K: Eq + Hash, V, S: BuildHasher> WriteMap<K, V> for HashMap<K, V, S> {
    fn put(&mut self, key: K, value: V) {
        self.insert(key, value);
    }
}
impl<K: Ord, V> ReadMap<K, V> for BTreeMap<K, V> {
    fn get(&self, key: &K) -> Option<&V> {
        BTreeMap::get(self, key)
    }
}
impl<K: Ord, V> WriteMap<K, V> for BTreeMap<K, V> {
    fn put(&mut self, key: K, value: V) {
        self.insert(key, value);
    }
}
impl<K, V, M: ReadMap<K, V> + ?Sized> ReadMap<K, V> for &M {
    fn get(&self, key: &K) -> Option<&V> {
        (**self).get(key)
    }
}
impl<K, V, M: ReadMap<K, V> + ?Sized> ReadMap<K, V> for &mut M {
    fn get(&self, key: &K) -> Option<&V> {
        (**self).get(key)
    }
}
impl<K, V, M: WriteMap<K, V> + ?Sized> WriteMap<K, V> for &mut M {
    fn put(&mut self, key: K, value: V) {
        (**self).put(key, value);
    }
}

/// Caller-provided dense backing storage. `None` denotes an absent property.
pub enum MapSlots<'a, V> {
    Borrowed(&'a mut [Option<V>]),
    Owned(Vec<Option<V>>),
}

impl<'a, V> From<&'a mut [Option<V>]> for MapSlots<'a, V> {
    fn from(slots: &'a mut [Option<V>]) -> Self {
        Self::Borrowed(slots)
    }
}
impl<'a, V, const N: usize> From<&'a mut [Option<V>; N]> for MapSlots<'a, V> {
    fn from(slots: &'a mut [Option<V>; N]) -> Self {
        slots.as_mut_slice().into()
    }
}
impl<'a, V> From<&'a mut Vec<Option<V>>> for MapSlots<'a, V> {
    fn from(slots: &'a mut Vec<Option<V>>) -> Self {
        slots.as_mut_slice().into()
    }
}
impl<V> From<Vec<Option<V>>> for MapSlots<'_, V> {
    fn from(slots: Vec<Option<V>>) -> Self {
        Self::Owned(slots)
    }
}

/// A property map over a graph's index space, including any unused slots.
pub struct IndexedMap<'a, G: ?Sized, V> {
    graph: &'a G,
    slots: MapSlots<'a, V>,
}

impl<'a, G: VertexIndex + ?Sized, V> IndexedMap<'a, G, V> {
    /// Existing values are preserved. Panics if storage is below the index bound.
    pub fn new(graph: &'a G, slots: impl Into<MapSlots<'a, V>>) -> Self {
        let map = Self {
            graph,
            slots: slots.into(),
        };
        assert!(
            map.slots().len() >= graph.index_bound(),
            "property storage is smaller than the graph index bound"
        );
        map
    }

    pub fn slots(&self) -> &[Option<V>] {
        match &self.slots {
            MapSlots::Borrowed(slots) => slots,
            MapSlots::Owned(slots) => slots,
        }
    }

    pub fn clear(&mut self) {
        self.slots_mut().fill_with(|| None);
    }

    fn slots_mut(&mut self) -> &mut [Option<V>] {
        match &mut self.slots {
            MapSlots::Borrowed(slots) => slots,
            MapSlots::Owned(slots) => slots,
        }
    }
}
impl<G: VertexIndex + ?Sized, V> ReadMap<G::Vertex, V> for IndexedMap<'_, G, V> {
    fn get(&self, key: &G::Vertex) -> Option<&V> {
        self.slots()[self.graph.index(key)].as_ref()
    }
}
impl<G: VertexIndex + ?Sized, V> WriteMap<G::Vertex, V> for IndexedMap<'_, G, V> {
    fn put(&mut self, key: G::Vertex, value: V) {
        let index = self.graph.index(&key);
        self.slots_mut()[index] = Some(value);
    }
}

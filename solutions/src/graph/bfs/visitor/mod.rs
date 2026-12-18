use crate::graph::IntoControlFlow;
use core::ops::ControlFlow;

mod event;
mod per_event;

pub use event::Event;
pub use per_event::{
    on_examine_edge, on_examine_vertex, on_expanded_target, on_non_tree_edge, on_pending_target,
    on_tree_edge, on_vertex_discovered, on_vertex_finished, on_vertex_initialized,
};

/// Observes BFS events and optionally stops traversal immediately.
///
/// Every method defaults to [`ControlFlow::Continue`]. A break returns the
/// current output without invoking later callbacks or generating more neighbors.
///
/// Use `()` when no event handling is needed.
///
/// Event order follows BGL: `examine_edge`, then either `tree_edge` followed by
/// `vertex_discovered`, or `non_tree_edge` followed by `pending_target` or
/// `expanded_target`. Unlike A*'s `edge_relaxed`, `tree_edge` occurs **before**
/// discovery. Breaking there leaves the target undiscovered. Discovery and finish
/// notifications occur after their associated properties/status are stored.
///
/// # Event closures
///
/// Closures and functions taking [`Event`] can return `()`, [`bool`] (`true`
/// stops), or [`ControlFlow<()>`], using [`IntoControlFlow`].
///
/// ```rust
/// # use solutions::graph::doc_support::get_graph;
/// # use solutions::graph::bfs::{search, Event};
/// search('A', get_graph(), |event: Event<'_, char, (char, char)>| {
///     matches!(event, Event::VertexDiscovered(&'C'))
/// });
/// ```
///
/// # Single-event helpers
///
/// Each event has an `on_*` adapter with the same supported return types.
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::get_graph;
/// # use solutions::graph::bfs::{search, on_vertex_discovered};
/// let mut discovered = Vec::new();
/// search('A', get_graph(), on_vertex_discovered(|&v| {
///     discovered.push(v);
///     ControlFlow::Continue(())
/// }));
/// ```
///
/// # Custom and optional visitors
///
/// Implement only the events of interest. Any `Option<T: Visitor<V, E>>` also acts
/// as a visitor; `None` continues without handling events.
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::get_graph;
/// # use solutions::graph::bfs::{search, Visitor};
/// struct StopAt(char);
/// impl<E> Visitor<char, E> for StopAt {
///     fn vertex_discovered(&mut self, vertex: &char) -> ControlFlow<()> {
///         if *vertex == self.0 {
///             ControlFlow::Break(())
///         } else {
///             ControlFlow::Continue(())
///         }
///     }
/// }
///
/// search('A', get_graph(), Some(StopAt('B')));
/// ```
#[allow(unused_variables, reason = "default method bodies")]
pub trait Visitor<V, E> {
    /// An enumerated vertex was initialized by [`super::search_all`].
    ///
    /// Not invoked by [`super::search`].
    fn vertex_initialized(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// Shortest-path properties were stored and the vertex became pending.
    ///
    /// Invoked before enqueueing. For non-start vertices, follows [`Self::tree_edge`].
    fn vertex_discovered(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// A vertex was removed from the FIFO queue for expansion.
    fn examine_vertex(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// An outgoing edge is about to be classified.
    fn examine_edge(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// The target is undiscovered, and this edge will discover it.
    ///
    /// Invoked before recording properties or changing the target's state.
    fn tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// The target has already been discovered.
    ///
    /// Followed by [`Self::pending_target`] or [`Self::expanded_target`].
    fn non_tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// A non-tree edge targets a vertex whose expansion is not finished.
    ///
    /// This includes a self-loop on the vertex currently being examined.
    fn pending_target(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// A non-tree edge targets a fully expanded vertex.
    fn expanded_target(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// All outgoing edges were examined and the vertex became expanded.
    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
}

/// A no-op visitor that always returns [`ControlFlow::Continue`].
impl<V, E> Visitor<V, E> for () {}

/// Invokes the callback with the corresponding [`Event`] and converts its return
/// value through [`IntoControlFlow`].
impl<V, E, F, R> Visitor<V, E> for F
where
    F: FnMut(Event<'_, V, E>) -> R,
    R: IntoControlFlow,
{
    fn vertex_initialized(&mut self, vertex: &V) -> ControlFlow<()> {
        (self)(Event::VertexInitialized(vertex)).into_control_flow()
    }

    fn vertex_discovered(&mut self, vertex: &V) -> ControlFlow<()> {
        (self)(Event::VertexDiscovered(vertex)).into_control_flow()
    }

    fn examine_vertex(&mut self, vertex: &V) -> ControlFlow<()> {
        (self)(Event::ExamineVertex(vertex)).into_control_flow()
    }

    fn examine_edge(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::ExamineEdge(edge)).into_control_flow()
    }

    fn tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::TreeEdge(edge)).into_control_flow()
    }

    fn non_tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::NonTreeEdge(edge)).into_control_flow()
    }

    fn pending_target(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::PendingTarget(edge)).into_control_flow()
    }

    fn expanded_target(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::ExpandedTarget(edge)).into_control_flow()
    }

    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        (self)(Event::VertexFinished(vertex)).into_control_flow()
    }
}

/// When [`Some`], calls the inner [`Visitor`]. When [`None`], returns [`ControlFlow::Continue`].
impl<V, E, T: Visitor<V, E>> Visitor<V, E> for Option<T> {
    fn vertex_initialized(&mut self, vertex: &V) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.vertex_initialized(vertex),
            None => ControlFlow::Continue(()),
        }
    }

    fn vertex_discovered(&mut self, vertex: &V) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.vertex_discovered(vertex),
            None => ControlFlow::Continue(()),
        }
    }

    fn examine_vertex(&mut self, vertex: &V) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.examine_vertex(vertex),
            None => ControlFlow::Continue(()),
        }
    }

    fn examine_edge(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.examine_edge(edge),
            None => ControlFlow::Continue(()),
        }
    }

    fn tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.tree_edge(edge),
            None => ControlFlow::Continue(()),
        }
    }

    fn non_tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.non_tree_edge(edge),
            None => ControlFlow::Continue(()),
        }
    }

    fn pending_target(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.pending_target(edge),
            None => ControlFlow::Continue(()),
        }
    }

    fn expanded_target(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.expanded_target(edge),
            None => ControlFlow::Continue(()),
        }
    }

    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.vertex_finished(vertex),
            None => ControlFlow::Continue(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_visitor_continues_at_every_event() {
        let mut visitor = None::<fn(Event<'_, _, _>)>;
        assert_eq!(
            [
                visitor.vertex_initialized(&'S'),
                visitor.vertex_discovered(&'S'),
                visitor.examine_vertex(&'S'),
                visitor.examine_edge(&1),
                visitor.tree_edge(&1),
                visitor.non_tree_edge(&1),
                visitor.pending_target(&1),
                visitor.expanded_target(&1),
                visitor.vertex_finished(&'S'),
            ],
            [ControlFlow::Continue(()); _],
        );
    }

    #[test]
    fn some_visitor_calls_inner() {
        let mut visitor =
            Some::<fn(Event<'_, _, _>) -> ControlFlow<()>>(|_| ControlFlow::Break(()));
        assert_eq!(
            [
                visitor.vertex_initialized(&'S'),
                visitor.vertex_discovered(&'S'),
                visitor.examine_vertex(&'S'),
                visitor.examine_edge(&1),
                visitor.tree_edge(&1),
                visitor.non_tree_edge(&1),
                visitor.pending_target(&1),
                visitor.expanded_target(&1),
                visitor.vertex_finished(&'S'),
            ],
            [ControlFlow::Break(()); _],
        );
    }
}

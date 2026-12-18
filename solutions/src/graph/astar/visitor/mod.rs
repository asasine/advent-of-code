use core::ops::ControlFlow;

mod event;
mod per_event;
pub use crate::graph::IntoControlFlow;
pub use event::Event;
pub use per_event::{
    on_edge_not_relaxed, on_edge_relaxed, on_examine_edge, on_examine_vertex,
    on_target_rediscovered, on_vertex_discovered, on_vertex_finished, on_vertex_initialized,
};

/// A* search extension by observing events and optionally exit the search early.
///
/// All methods have a default no-op implementation, so only methods you care about
/// need to be overridden.
///
/// Returning [`ControlFlow::Break`] stops the search immediately. All methods
/// return [`ControlFlow::Continue`] by default.
///
/// Use `()` when no event handling is needed.
///
/// # Examples
/// Visitors are highly flexible and can be created from several ergonomic types.
///
/// ## Closures and functions
/// Any closure or function that accepts [`Event`] can be a visitor:
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// // functions
/// fn on_event(event: Event<'_, char, (char, char)>) -> ControlFlow<()> {
///     if let Event::VertexDiscovered(&'C') = event {
///         eprintln!("Path to goal discovered!");
///         ControlFlow::Break(())
///     } else {
///         ControlFlow::Continue(())
///     }
/// }
///
/// search('A', get_graph(), h, w, on_event);
///
/// // closures
/// let goal = 'C';
/// search(
///     'A',
///     get_graph(),
///     h,
///     w,
///     move |event: Event<'_, char, (char, char)>| {
///         if let Event::VertexDiscovered(&c) = event && c == goal {
///             ControlFlow::Break(())
///         } else {
///             ControlFlow::Continue(())
///         }
///     },
/// );
/// ```
///
/// If you always want to [`Continue`](ControlFlow::Continue), you can return `()`
/// from the function or closure:
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// let goal = 'C';
/// search(
///     'A',
///     get_graph(),
///     h,
///     w,
///     |event: Event<'_, char, (char, char)>| eprintln!("Event: {:?}", event),
/// );
/// ```
///
/// You can also return [`bool`] to indicate when to stop:
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// fn stop_when_discovered(goal: char) -> impl Fn(Event<'_, char, (char, char)>) -> bool {
///     move |event| matches!(event, Event::VertexDiscovered(&v) if v == goal)
/// }
///
/// search(
///     'A',
///     get_graph(),
///     h,
///     w,
///     stop_when_discovered('C'),
/// );
/// ```
///
/// ## Single-event helpers
/// If you only handle a single event type, there are helpers to make a visitor.
/// They can also return anything that's [`IntoControlFlow`]. This one returns
/// [`bool`] (`true` to break):
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, on_vertex_discovered};
/// let goal = 'C';
/// search(
///     'A',
///     get_graph(),
///     h,
///     w,
///     on_vertex_discovered(move |&v| v == goal),
/// );
/// ```
///
/// ## Optional visitors
/// Any [`Option<V: Visitor>`] is also a [`Visitor`]. If [`Some`], the event is
/// handled. Otherwise, [`ControlFlow::Continue`] is returned.
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// fn log_event(event: Event<'_, char, (char, char)>) {
///     eprintln!("Event: {:?}", event);
/// }
///
/// fn condition() -> bool {
///     // --snip--
/// # true
/// }
///
/// let visitor = condition().then_some(log_event);
/// search(
///     'A',
///     get_graph(),
///     h,
///     w,
///     visitor,
/// );
/// ```
///
/// ## Custom [`Visitor`]
/// You can make a custom visitor by implementing the [`Visitor`] trait. Only the
/// methods you care about need to be overridden:
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Visitor};
/// struct MyVisitor {
///     goal: char,
/// }
///
/// impl<E> Visitor<char, E> for MyVisitor {
///     fn vertex_discovered(&mut self, v: &char) -> ControlFlow<()> {
///         if *v == self.goal {
///             ControlFlow::Break(())
///         } else {
///             ControlFlow::Continue(())
///         }
///     }
/// }
/// search(
///     'A',
///     get_graph(),
///     h,
///     w,
///     MyVisitor { goal: 'C' },
/// );
/// ```
#[allow(unused_variables, reason = "default method bodies")]
pub trait Visitor<V, E> {
    /// A `vertex` was initialized during [`super::search_all`]'s upfront enumeration.
    ///
    /// This is never invoked by [`super::search`], which initializes vertex state silently.
    fn vertex_initialized(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// A `vertex` was first discovered and added to the open list.
    ///
    /// Note that this is called *after* [`Self::edge_relaxed`].
    fn vertex_discovered(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// A `vertex` was popped from the queue (it has the lowest cost in the open list).
    ///
    /// This happens immediately before [`Self::examine_edge`] is invoked on each of its outbound edges.
    fn examine_vertex(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// An outbound `edge` of a vertex was examined.
    fn examine_edge(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// An `edge` led to a reduced distance to its target.
    ///
    /// Note that this may be called *before* [`Self::vertex_discovered`].
    fn edge_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// An `edge` was examined but did not lead to a reduced distance to its target.
    ///
    /// This is the opposite of [`Self::edge_relaxed`].
    fn edge_not_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// The `edge`'s target was on the closed list but was "rediscovered" by a lower-distance path and
    /// has been re-added to the open list.
    fn target_rediscovered(&mut self, edge: &E) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// A `vertex` has been added to the closed list after all of its outbound edges have been examined.
    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
}

/// A no-op visitor that always returns [`ControlFlow::Continue`].
impl<V, E> Visitor<V, E> for () {}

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

    fn edge_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::EdgeRelaxed(edge)).into_control_flow()
    }

    fn edge_not_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::EdgeNotRelaxed(edge)).into_control_flow()
    }

    fn target_rediscovered(&mut self, edge: &E) -> ControlFlow<()> {
        (self)(Event::TargetRediscovered(edge)).into_control_flow()
    }

    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        (self)(Event::VertexFinished(vertex)).into_control_flow()
    }
}

/// When [`Some`], calls the inner [`Visitor`]. When [`None`], returns [`ControlFlow<()>`].
impl<V, E, T> Visitor<V, E> for Option<T>
where
    T: Visitor<V, E>,
{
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

    fn edge_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.edge_relaxed(edge),
            None => ControlFlow::Continue(()),
        }
    }

    fn edge_not_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.edge_not_relaxed(edge),
            None => ControlFlow::Continue(()),
        }
    }

    fn target_rediscovered(&mut self, edge: &E) -> ControlFlow<()> {
        match self {
            Some(visitor) => visitor.target_rediscovered(edge),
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
                visitor.examine_edge(&('S', 'A')),
                visitor.edge_relaxed(&('S', 'A')),
                visitor.edge_not_relaxed(&('S', 'A')),
                visitor.target_rediscovered(&('S', 'A')),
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
                visitor.examine_edge(&('S', 'A')),
                visitor.edge_relaxed(&('S', 'A')),
                visitor.edge_not_relaxed(&('S', 'A')),
                visitor.target_rediscovered(&('S', 'A')),
                visitor.vertex_finished(&'S'),
            ],
            [ControlFlow::Break(()); _],
        );
    }
}

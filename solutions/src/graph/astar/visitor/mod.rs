use core::ops::ControlFlow;

mod into_control_flow;
mod per_event;
pub use into_control_flow::IntoControlFlow;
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
/// # Examples
/// Visitors are highly flexible and can be created from several ergonomic types.
///
/// ## Closures and functions
/// Any closure or function that accepts [`Event<'_, V>`] can be a visitor:
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::astar::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// // functions
/// fn on_event(event: Event<'_, char>) -> ControlFlow<()> {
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
///     move |event: Event<'_, char>| {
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
/// # use solutions::graph::astar::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// let goal = 'C';
/// search(
///     'A',
///     get_graph(),
///     h,
///     w,
///     |event: Event<'_, char>| eprintln!("Event: {:?}", event),
/// );
/// ```
///
/// You can also return [`bool`] to indicate when to stop:
///
/// ```rust
/// # use core::ops::ControlFlow;
/// # use solutions::graph::astar::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// fn stop_when_discovered(goal: char) -> impl Fn(Event<'_, char>) -> bool {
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
/// # use solutions::graph::astar::doc_support::{get_graph, h, w};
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
/// # use solutions::graph::astar::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Event};
/// fn log_event(event: Event<'_, char>) {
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
/// # use solutions::graph::astar::doc_support::{get_graph, h, w};
/// # use solutions::graph::astar::{search, Visitor};
/// struct MyVisitor {
///     goal: char,
/// }
///
/// impl Visitor<char> for MyVisitor {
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
pub trait Visitor<V> {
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
    fn examine_edge(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// An `edge` led to a reduced distance to its target.
    ///
    /// Note that this may be called *before* [`Self::vertex_discovered`].
    fn edge_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// An `edge` was examined but did not lead to a reduced distance to its target.
    ///
    /// This is the opposite of [`Self::edge_relaxed`].
    fn edge_not_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// The `edge`'s target was on the closed list but was "rediscovered" by a lower-distance path and
    /// has been re-added to the open list.
    fn target_rediscovered(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    /// A `vertex` has been added to the closed list after all of its outbound edges have been examined.
    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
}

/// Events that occur during an A* search.
///
/// These are 1-to-1 with the methods of [`Visitor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event<'v, V> {
    /// A vertex was first initialized.
    VertexInitialized(&'v V),

    /// A vertex was first discovered and added to the open list.
    ///
    /// Note that this is called *after* [`Self::EdgeRelaxed`].
    VertexDiscovered(&'v V),

    /// A vertex was popped from the queue (it has the lowest cost in the open list).
    ///
    /// This happens immediately before [`Self::ExamineEdge`] is invoked on each of its outbound edges.
    ExamineVertex(&'v V),

    /// An outbound edge of a vertex was examined.
    ExamineEdge((&'v V, &'v V)),

    /// An edge led to a reduced distance to its target.
    ///
    /// Note that this may be called *before* [`Self::VertexDiscovered`].
    EdgeRelaxed((&'v V, &'v V)),

    /// An edge was examined but did not lead to a reduced distance to its target.
    ///
    /// This is the opposite of [`Self::EdgeRelaxed`].
    EdgeNotRelaxed((&'v V, &'v V)),

    /// The edge's target was on the closed list but was "rediscovered" by a lower-distance path and
    /// has been re-added to the open list.
    TargetRediscovered((&'v V, &'v V)),

    /// A vertex has been added to the closed list after all of its outbound edges have been examined.
    VertexFinished(&'v V),
}

impl<V, F, R> Visitor<V> for F
where
    F: FnMut(Event<'_, V>) -> R,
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

    fn examine_edge(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self)(Event::ExamineEdge(edge)).into_control_flow()
    }

    fn edge_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self)(Event::EdgeRelaxed(edge)).into_control_flow()
    }

    fn edge_not_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self)(Event::EdgeNotRelaxed(edge)).into_control_flow()
    }

    fn target_rediscovered(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self)(Event::TargetRediscovered(edge)).into_control_flow()
    }

    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        (self)(Event::VertexFinished(vertex)).into_control_flow()
    }
}

/// When [`Some`], calls the inner [`Visitor`]. When [`None`], returns [`ControlFlow<()>`].
impl<V, T> Visitor<V> for Option<T>
where
    T: Visitor<V>,
{
    fn vertex_initialized(&mut self, vertex: &V) -> ControlFlow<()> {
        if let Some(v) = self {
            v.vertex_initialized(vertex)
        } else {
            ControlFlow::Continue(())
        }
    }

    fn vertex_discovered(&mut self, vertex: &V) -> ControlFlow<()> {
        if let Some(v) = self {
            v.vertex_discovered(vertex)
        } else {
            ControlFlow::Continue(())
        }
    }

    fn examine_vertex(&mut self, vertex: &V) -> ControlFlow<()> {
        if let Some(v) = self {
            v.examine_vertex(vertex)
        } else {
            ControlFlow::Continue(())
        }
    }

    fn examine_edge(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        if let Some(v) = self {
            v.examine_edge(edge)
        } else {
            ControlFlow::Continue(())
        }
    }

    fn edge_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        if let Some(v) = self {
            v.edge_relaxed(edge)
        } else {
            ControlFlow::Continue(())
        }
    }

    fn edge_not_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        if let Some(v) = self {
            v.edge_not_relaxed(edge)
        } else {
            ControlFlow::Continue(())
        }
    }

    fn target_rediscovered(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        if let Some(v) = self {
            v.target_rediscovered(edge)
        } else {
            ControlFlow::Continue(())
        }
    }

    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        if let Some(v) = self {
            v.vertex_finished(vertex)
        } else {
            ControlFlow::Continue(())
        }
    }
}

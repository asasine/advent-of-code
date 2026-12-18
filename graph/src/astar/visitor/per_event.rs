use core::{marker::PhantomData, ops::ControlFlow};

use super::{IntoControlFlow, Visitor};

/// A [`Visitor`] that invokes a callback on [`Visitor::vertex_initialized`].
///
/// Created by [`on_vertex_initialized`].
struct OnVertexInitialized<V, F>(F, PhantomData<V>);
impl<V, E, F, R> Visitor<V, E> for OnVertexInitialized<V, F>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    fn vertex_initialized(&mut self, vertex: &V) -> ControlFlow<()> {
        (self.0)(vertex).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::vertex_initialized`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_vertex_initialized<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexInitialized(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::vertex_discovered`].
///
/// Created by [`on_vertex_discovered`].
struct OnVertexDiscovered<V, F>(F, PhantomData<V>);
impl<V, E, F, R> Visitor<V, E> for OnVertexDiscovered<V, F>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    fn vertex_discovered(&mut self, vertex: &V) -> ControlFlow<()> {
        (self.0)(vertex).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::vertex_discovered`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_vertex_discovered<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexDiscovered(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::examine_vertex`].
///
/// Created by [`on_examine_vertex`].
struct OnExamineVertex<V, F>(F, PhantomData<V>);
impl<V, E, F, R> Visitor<V, E> for OnExamineVertex<V, F>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    fn examine_vertex(&mut self, vertex: &V) -> ControlFlow<()> {
        (self.0)(vertex).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::examine_vertex`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_examine_vertex<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnExamineVertex(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::examine_edge`].
///
/// Created by [`on_examine_edge`].
struct OnExamineEdge<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnExamineEdge<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn examine_edge(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::examine_edge`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_examine_edge<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnExamineEdge(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::edge_relaxed`].
///
/// Created by [`on_edge_relaxed`].
struct OnEdgeRelaxed<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnEdgeRelaxed<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn edge_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::edge_relaxed`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_edge_relaxed<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnEdgeRelaxed(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::edge_not_relaxed`].
///
/// Created by [`on_edge_not_relaxed`].
struct OnEdgeNotRelaxed<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnEdgeNotRelaxed<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn edge_not_relaxed(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::edge_not_relaxed`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_edge_not_relaxed<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnEdgeNotRelaxed(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::target_rediscovered`].
///
/// Created by [`on_target_rediscovered`].
struct OnTargetRediscovered<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnTargetRediscovered<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn target_rediscovered(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::target_rediscovered`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_target_rediscovered<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnTargetRediscovered(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::vertex_finished`].
///
/// Created by [`on_vertex_finished`].
struct OnVertexFinished<V, F>(F, PhantomData<V>);
impl<V, E, F, R> Visitor<V, E> for OnVertexFinished<V, F>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    fn vertex_finished(&mut self, vertex: &V) -> ControlFlow<()> {
        (self.0)(vertex).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::vertex_finished`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_vertex_finished<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexFinished(f, PhantomData)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each helper passes the matching descriptor to its callback exactly once.
    #[test]
    fn single_event_helpers_only_invoke_matching_callback() {
        macro_rules! check {
            ($constructor:ident, $expected:expr) => {{
                let mut calls = Vec::new();
                {
                    let mut visitor = $constructor(|argument| calls.push(*argument));
                    let _ = visitor.vertex_initialized(&'I');
                    let _ = visitor.vertex_discovered(&'D');
                    let _ = visitor.examine_vertex(&'X');
                    let _ = visitor.examine_edge(&1);
                    let _ = visitor.edge_relaxed(&2);
                    let _ = visitor.edge_not_relaxed(&3);
                    let _ = visitor.target_rediscovered(&4);
                    let _ = visitor.vertex_finished(&'F');
                }
                assert_eq!(calls, [$expected], stringify!($constructor));
            }};
        }

        check!(on_vertex_initialized, 'I');
        check!(on_vertex_discovered, 'D');
        check!(on_examine_vertex, 'X');
        check!(on_examine_edge, 1);
        check!(on_edge_relaxed, 2);
        check!(on_edge_not_relaxed, 3);
        check!(on_target_rediscovered, 4);
        check!(on_vertex_finished, 'F');
    }
}

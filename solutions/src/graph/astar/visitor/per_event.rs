use core::{marker::PhantomData, ops::ControlFlow};

use super::{IntoControlFlow, Visitor};

/// A [`Visitor`] that invokes a callback on [`Visitor::vertex_initialized`].
///
/// Created by [`on_vertex_initialized`].
struct OnVertexInitialized<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnVertexInitialized<V, F>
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
pub fn on_vertex_initialized<V, F, R>(f: F) -> impl Visitor<V>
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
impl<V, F, R> Visitor<V> for OnVertexDiscovered<V, F>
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
pub fn on_vertex_discovered<V, F, R>(f: F) -> impl Visitor<V>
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
impl<V, F, R> Visitor<V> for OnExamineVertex<V, F>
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
pub fn on_examine_vertex<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnExamineVertex(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::examine_edge`].
///
/// Created by [`on_examine_edge`].
struct OnExamineEdge<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnExamineEdge<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn examine_edge(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::examine_edge`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_examine_edge<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnExamineEdge(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::edge_relaxed`].
///
/// Created by [`on_edge_relaxed`].
struct OnEdgeRelaxed<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnEdgeRelaxed<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn edge_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::edge_relaxed`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_edge_relaxed<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnEdgeRelaxed(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::edge_not_relaxed`].
///
/// Created by [`on_edge_not_relaxed`].
struct OnEdgeNotRelaxed<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnEdgeNotRelaxed<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn edge_not_relaxed(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::edge_not_relaxed`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_edge_not_relaxed<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnEdgeNotRelaxed(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::target_rediscovered`].
///
/// Created by [`on_target_rediscovered`].
struct OnTargetRediscovered<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnTargetRediscovered<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn target_rediscovered(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Creates a [`Visitor`] that invokes `f` for [`Visitor::target_rediscovered`].
///
/// The call back can return any [`IntoControlFlow`] to support early termination.
pub fn on_target_rediscovered<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnTargetRediscovered(f, PhantomData)
}

/// A [`Visitor`] that invokes a callback on [`Visitor::vertex_finished`].
///
/// Created by [`on_vertex_finished`].
struct OnVertexFinished<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnVertexFinished<V, F>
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
pub fn on_vertex_finished<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexFinished(f, PhantomData)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_event_helpers_only_invoke_matching_callback_and_normalize_results() {
        macro_rules! check {
            ($constructor:ident, $index:expr, $argument:expr) => {
                check!(@case $constructor, $index, $argument, (), ControlFlow::Continue(()));
                for control in [ControlFlow::Continue(()), ControlFlow::Break(())] {
                    check!(@case $constructor, $index, $argument, control, control);
                }
            };
            (@case $constructor:ident, $index:expr, $argument:expr, $result:expr, $control:expr) => {{
                let mut calls = 0;
                let actual = {
                    let mut visitor = $constructor(|argument| {
                        assert_eq!(argument, $argument);
                        calls += 1;
                        $result
                    });
                    [
                        visitor.vertex_initialized(&'S'),
                        visitor.vertex_discovered(&'S'),
                        visitor.examine_vertex(&'S'),
                        visitor.examine_edge((&'S', &'A')),
                        visitor.edge_relaxed((&'S', &'A')),
                        visitor.edge_not_relaxed((&'S', &'A')),
                        visitor.target_rediscovered((&'S', &'A')),
                        visitor.vertex_finished(&'S'),
                    ]
                };
                let mut expected = [ControlFlow::Continue(()); 8];
                expected[$index] = $control;
                assert_eq!(actual, expected, stringify!($constructor));
                assert_eq!(calls, 1, stringify!($constructor));
            }};
        }

        check!(on_vertex_initialized, 0, &'S');
        check!(on_vertex_discovered, 1, &'S');
        check!(on_examine_vertex, 2, &'S');
        check!(on_examine_edge, 3, (&'S', &'A'));
        check!(on_edge_relaxed, 4, (&'S', &'A'));
        check!(on_edge_not_relaxed, 5, (&'S', &'A'));
        check!(on_target_rediscovered, 6, (&'S', &'A'));
        check!(on_vertex_finished, 7, &'S');
    }
}

use core::{marker::PhantomData, ops::ControlFlow};

use super::{IntoControlFlow, Visitor};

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

/// Handles [`Visitor::vertex_initialized`], returning any [`IntoControlFlow`].
pub fn on_vertex_initialized<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexInitialized(f, PhantomData)
}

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

/// Handles [`Visitor::vertex_discovered`], returning any [`IntoControlFlow`].
pub fn on_vertex_discovered<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexDiscovered(f, PhantomData)
}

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

/// Handles [`Visitor::examine_vertex`], returning any [`IntoControlFlow`].
pub fn on_examine_vertex<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnExamineVertex(f, PhantomData)
}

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

/// Handles [`Visitor::examine_edge`], returning any [`IntoControlFlow`].
pub fn on_examine_edge<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnExamineEdge(f, PhantomData)
}

struct OnTreeEdge<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnTreeEdge<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::tree_edge`], returning any [`IntoControlFlow`].
pub fn on_tree_edge<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnTreeEdge(f, PhantomData)
}

struct OnNonTreeEdge<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnNonTreeEdge<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn non_tree_edge(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::non_tree_edge`], returning any [`IntoControlFlow`].
pub fn on_non_tree_edge<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnNonTreeEdge(f, PhantomData)
}

struct OnPendingTarget<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnPendingTarget<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn pending_target(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::pending_target`], returning any [`IntoControlFlow`].
pub fn on_pending_target<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnPendingTarget(f, PhantomData)
}

struct OnExpandedTarget<E, F>(F, PhantomData<E>);
impl<V, E, F, R> Visitor<V, E> for OnExpandedTarget<E, F>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    fn expanded_target(&mut self, edge: &E) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::expanded_target`], returning any [`IntoControlFlow`].
pub fn on_expanded_target<V, E, F, R>(f: F) -> impl Visitor<V, E>
where
    F: FnMut(&E) -> R,
    R: IntoControlFlow,
{
    OnExpandedTarget(f, PhantomData)
}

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

/// Handles [`Visitor::vertex_finished`], returning any [`IntoControlFlow`].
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
                    let _ = visitor.tree_edge(&2);
                    let _ = visitor.non_tree_edge(&3);
                    let _ = visitor.pending_target(&4);
                    let _ = visitor.expanded_target(&5);
                    let _ = visitor.vertex_finished(&'F');
                }
                assert_eq!(calls, [$expected], stringify!($constructor));
            }};
        }

        check!(on_vertex_initialized, 'I');
        check!(on_vertex_discovered, 'D');
        check!(on_examine_vertex, 'X');
        check!(on_examine_edge, 1);
        check!(on_tree_edge, 2);
        check!(on_non_tree_edge, 3);
        check!(on_pending_target, 4);
        check!(on_expanded_target, 5);
        check!(on_vertex_finished, 'F');
    }
}

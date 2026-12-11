use core::{marker::PhantomData, ops::ControlFlow};

use super::{IntoControlFlow, Visitor};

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

/// Handles [`Visitor::vertex_initialized`], returning any [`IntoControlFlow`].
pub fn on_vertex_initialized<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexInitialized(f, PhantomData)
}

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

/// Handles [`Visitor::vertex_discovered`], returning any [`IntoControlFlow`].
pub fn on_vertex_discovered<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnVertexDiscovered(f, PhantomData)
}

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

/// Handles [`Visitor::examine_vertex`], returning any [`IntoControlFlow`].
pub fn on_examine_vertex<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut(&V) -> R,
    R: IntoControlFlow,
{
    OnExamineVertex(f, PhantomData)
}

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

/// Handles [`Visitor::examine_edge`], returning any [`IntoControlFlow`].
pub fn on_examine_edge<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnExamineEdge(f, PhantomData)
}

struct OnTreeEdge<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnTreeEdge<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn tree_edge(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::tree_edge`], returning any [`IntoControlFlow`].
pub fn on_tree_edge<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnTreeEdge(f, PhantomData)
}

struct OnNonTreeEdge<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnNonTreeEdge<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn non_tree_edge(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::non_tree_edge`], returning any [`IntoControlFlow`].
pub fn on_non_tree_edge<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnNonTreeEdge(f, PhantomData)
}

struct OnPendingTarget<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnPendingTarget<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn pending_target(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::pending_target`], returning any [`IntoControlFlow`].
pub fn on_pending_target<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnPendingTarget(f, PhantomData)
}

struct OnExpandedTarget<V, F>(F, PhantomData<V>);
impl<V, F, R> Visitor<V> for OnExpandedTarget<V, F>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    fn expanded_target(&mut self, edge: (&V, &V)) -> ControlFlow<()> {
        (self.0)(edge).into_control_flow()
    }
}

/// Handles [`Visitor::expanded_target`], returning any [`IntoControlFlow`].
pub fn on_expanded_target<V, F, R>(f: F) -> impl Visitor<V>
where
    F: FnMut((&V, &V)) -> R,
    R: IntoControlFlow,
{
    OnExpandedTarget(f, PhantomData)
}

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

/// Handles [`Visitor::vertex_finished`], returning any [`IntoControlFlow`].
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
    fn helpers_and_optional_visitors_forward_only_the_matching_event() {
        macro_rules! check {
            ($constructor:ident, $index:expr, $argument:expr) => {
                check!(@case $constructor, $index, $argument, (), ControlFlow::Continue(()));
                check!(@case $constructor, $index, $argument, false, ControlFlow::Continue(()));
                check!(@case $constructor, $index, $argument, true, ControlFlow::Break(()));
                for control in [ControlFlow::Continue(()), ControlFlow::Break(())] {
                    check!(@case $constructor, $index, $argument, control, control);
                }
            };
            (@case $constructor:ident, $index:expr, $argument:expr, $result:expr, $control:expr) => {{
                let mut calls = 0;
                let actual = {
                    let mut visitor = Some($constructor(|argument| {
                        assert_eq!(argument, $argument);
                        calls += 1;
                        $result
                    }));
                    [
                        visitor.vertex_initialized(&'S'),
                        visitor.vertex_discovered(&'S'),
                        visitor.examine_vertex(&'S'),
                        visitor.examine_edge((&'S', &'A')),
                        visitor.tree_edge((&'S', &'A')),
                        visitor.non_tree_edge((&'S', &'A')),
                        visitor.pending_target((&'S', &'A')),
                        visitor.expanded_target((&'S', &'A')),
                        visitor.vertex_finished(&'S'),
                    ]
                };
                let mut expected = [ControlFlow::Continue(()); 9];
                expected[$index] = $control;
                assert_eq!(actual, expected, stringify!($constructor));
                assert_eq!(calls, 1, stringify!($constructor));
            }};
        }

        check!(on_vertex_initialized, 0, &'S');
        check!(on_vertex_discovered, 1, &'S');
        check!(on_examine_vertex, 2, &'S');
        check!(on_examine_edge, 3, (&'S', &'A'));
        check!(on_tree_edge, 4, (&'S', &'A'));
        check!(on_non_tree_edge, 5, (&'S', &'A'));
        check!(on_pending_target, 6, (&'S', &'A'));
        check!(on_expanded_target, 7, (&'S', &'A'));
        check!(on_vertex_finished, 8, &'S');
    }

    #[test]
    fn absent_visitor_continues_at_every_event() {
        let mut visitor = None::<fn(super::super::Event<'_, char>)>;
        assert_eq!(
            [
                visitor.vertex_initialized(&'S'),
                visitor.vertex_discovered(&'S'),
                visitor.examine_vertex(&'S'),
                visitor.examine_edge((&'S', &'A')),
                visitor.tree_edge((&'S', &'A')),
                visitor.non_tree_edge((&'S', &'A')),
                visitor.pending_target((&'S', &'A')),
                visitor.expanded_target((&'S', &'A')),
                visitor.vertex_finished(&'S'),
            ],
            [ControlFlow::Continue(()); 9],
        );
    }
}

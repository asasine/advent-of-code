use core::ops::ControlFlow;

/// Converts a [`Visitor`](super::Visitor)'s callback's return value into search control flow.
///
/// - [`ControlFlow<()>`] is always passed through.
/// - `()` always continues.
/// - [`bool`] indicates when to stop: `true` breaks and `false` continues.
pub trait IntoControlFlow {
    /// Convert a value into a [`ControlFlow<()>`].
    fn into_control_flow(self) -> ControlFlow<()>;
}

/// Returns `self` unchanged.
impl IntoControlFlow for ControlFlow<()> {
    fn into_control_flow(self) -> ControlFlow<()> {
        self
    }
}

/// Returns [`ControlFlow<()>`].
impl IntoControlFlow for () {
    fn into_control_flow(self) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
}

/// `true` to [`ControlFlow::Break`], `false` to [`ControlFlow::Continue`].
impl IntoControlFlow for bool {
    fn into_control_flow(self) -> ControlFlow<()> {
        if self {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }
}

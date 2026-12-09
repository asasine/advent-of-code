use std::ops::ControlFlow;

/// Receives one algorithm event. Closures returning `ControlFlow` implement
/// this automatically. An observer that cannot stop can continue for any `B`.
pub trait Visitor<Event, B> {
    fn visit(&mut self, event: Event) -> ControlFlow<B>;
}

impl<Event, B, F: FnMut(Event) -> ControlFlow<B>> Visitor<Event, B> for F {
    fn visit(&mut self, event: Event) -> ControlFlow<B> {
        self(event)
    }
}

pub struct Visitors<A, C>(A, C);

/// Run two visitors in order. A break skips any remaining visitors for that
/// event and stops the search. Pairs can be nested.
pub fn visitors<A, C>(first: A, second: C) -> Visitors<A, C> {
    Visitors(first, second)
}

impl<Event: Copy, B, A: Visitor<Event, B>, C: Visitor<Event, B>> Visitor<Event, B>
    for Visitors<A, C>
{
    fn visit(&mut self, event: Event) -> ControlFlow<B> {
        self.0.visit(event)?;
        self.1.visit(event)
    }
}

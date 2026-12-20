use std::cell::RefCell;

use engine::components::{CompCell, Component, chanels::{Chanel, CompName, Event, EventName, Handler, Method}, datatype::Data};

#[derive(Debug)]
struct Counter(isize);
impl Counter {
    fn init() -> Component<Self> {
        Component::new(Self(0), "Counter")
        .add_method("incr", |s, _d| {s.0 += 1; vec![Event::new("changed", s.0.into())]})
    }
}
#[derive(Debug)]
struct Debuger;
impl Debuger {
    fn init() -> Component<Self> {
        Component::new(Self, "Debug")
        .add_method("print", |_, d| {println!("{:?}", d); vec![]})
    }
}
fn main() {
    let counter: &mut dyn CompCell = &mut Counter::init();
    let debug: &mut dyn CompCell = &mut Debuger::init();
    let components = &mut [counter, debug];
    let mut chanel = Chanel::new(components.as_mut_slice())
        .add_handler(Handler(|es| if !es.is_empty() {vec![Method::new("print", Data::Nil).sign(CompName("Debug"))]} else {vec![Method::new("print", es.len().into()).sign(CompName("Debug"))]}));
    let mut events = chanel.receive_methods(vec![Method::new("incr", Data::Nil).sign(CompName("Counter"))]);
    let mut methods = chanel.receive_events(events);
    loop{
       events = chanel.receive_methods(methods);
       methods = chanel.receive_events(events);
    }
}
use std::{cell::RefCell, io::stdin};

use engine::components::{CompCell, Component, chanels::{Chanel, CompName, Event, EventName, Handler, Method}, datatype::Data::{self, Nil}, scripts::Runtime};

#[derive(Debug)]
struct Counter(isize);
impl Counter {
    fn init() -> Component<Self> {
        Component::new(Self(0), "Counter")
        .add_method("incr", |s, _d| {s.0 += 1; vec![Event::new("Changed", s.0.into())]})
    }
}
#[derive(Debug)]
struct Input(String); 
impl Input {
    fn init() -> Component<Self> {
        Component::new(Self(String::new()), "Input")
        .add_method("ask", |s, _| {_ = stdin().read_line(&mut s.0); vec![Event::new("Incerted", Nil)]})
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
    let counter = &mut Counter::init();
    let debuger = &mut Debuger::init();
    let input = &mut Input::init();
    let mut runtime = Runtime::new().create_chanel("main", &mut [counter, debuger]);
}
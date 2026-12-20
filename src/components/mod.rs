use std::{cell::RefCell, collections::HashMap, fmt::Debug};

use crate::components::{chanels::{CompName, Chanel, EventName, Event, MethodName, Method}, datatype::Data};

pub mod chanels;
pub mod datatype;
pub mod scripts;
pub trait CompCell: Debug {
    fn apply(&mut self, n: MethodName, d: Data) -> Vec<Event>;
    fn name(&self) -> CompName;
}
#[derive(Debug)]
pub struct Component<T> {
    state: T,
    name: CompName,
    methods: HashMap<MethodName, fn(&mut T, Data) -> Vec<Event>>,
}

impl<T> Component<T> {
    pub fn new(state: T, name: &'static str) -> Self {
        Self { state, name: CompName(name), methods: HashMap::new()}
    }
    pub fn add_method(self, n: &'static str, f: fn(&mut T, Data) -> Vec<Event>) -> Self {
        let Self { state: core, name, mut methods} = self;
        methods.insert(MethodName(n), f);
        Self { state: core, name, methods}
    }
}
impl<T: Debug> CompCell for Component<T> {
    fn apply(&mut self, n: MethodName, d: Data) -> Vec<Event> {
        match self.methods.get(&n) {
            Some(f) => f(&mut self.state, d),
            None => vec![Event::undefined_method(n)]
        }.into_iter().map(|n| 
            n.sign(self.name))
            .collect()
    }
    fn name(&self) -> CompName {
        self.name
    }
}
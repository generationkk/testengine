use std::{any::Any, collections::HashMap, sync::Mutex, usize};

use crate::components::{CompCell, Component, datatype::Data};

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq, PartialOrd, Ord)]
pub struct ChanelName(pub &'static str);
#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq, PartialOrd, Ord)]
pub struct CompName(pub &'static str);
#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq, PartialOrd, Ord)]
pub struct EventName(pub &'static str);
#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq, PartialOrd, Ord)]
pub struct MethodName(pub &'static str);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    sender: CompName,
    name: EventName,
    data: Data,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method {
    receiver: CompName,
    name: MethodName,
    data: Data,
}
#[derive(Debug)]
pub struct Chanel<'a> {
    name: ChanelName,
    components: &'a mut[&'a mut dyn CompCell],
    compnames: Vec<CompName>,
    handlers: Vec<Handler>,
    related: HashMap<&'static str, Mutex<Self>>,
    inbox: Vec<Event>
}
#[derive(Debug)]
pub struct Handler(pub fn(&Vec<Event>) -> Vec<Method>); 

impl Method {
    pub fn new(n: &'static str, data: Data) -> Self {
        Self { receiver: CompName(""), name: MethodName(n), data }
    }
    pub fn sign(self, receiver: CompName) -> Self {
        Self { receiver, name: self.name, data: self.data }
    }
}

impl Event {
    pub fn new(n: &'static str, data: Data) -> Self {
        Self { sender: CompName(""), name: EventName(n), data}
    }
    pub fn undefined_method(n: MethodName) -> Self {
        Self { sender: CompName(""), name: EventName("Error!"), data: Data::Set(vec![
            Data::Str("undefined method"), Data::Str(n.0)
        ])}
    }
    pub fn sign(self, sender: CompName) -> Self {
        Self { sender, name: self.name, data: self.data }
    }
}

impl<'a> Chanel<'a> {
    pub fn new(n: &'static str, components: &'a mut[&'a mut dyn CompCell]) -> Self {
        let compnames = components.iter().map(|c| c.name()).collect();
        Self {name: ChanelName(n), components, compnames, handlers: vec![], related: HashMap::new(), inbox: vec![]}
    }
    pub fn add_handler(self, handler: Handler) -> Self {
        let mut s = self;
        s.handlers.push(handler);
        s
    }
    pub fn relate(self, mut other: Mutex<Self>) -> Self {
        let mut s = self;
        let k = other.get_mut().unwrap().name.0;
        s.related.insert(k,other);
        s
    }
    pub fn receive_events(&mut self, events: Vec<Event>) -> Vec<Method> {
        self.handlers.iter().flat_map(|Handler(f)| f(&events)).collect()
    }
    pub fn receive_methods(&mut self, methods: Vec<Method>) -> Vec<Event> {
        let mut method_groups: Vec<Vec<(MethodName, Data)>> = self.compnames.iter().map(|_| Vec::new()).collect();
        for Method { receiver, name, data } in methods {
            if receiver.0 == "Send" && let Some(mut ch) = self.related.get_mut(&name.0){
                ch.get_mut().unwrap().inbox.push(data.into());
                continue;
            }
            if let Some(i) = self.get_comp_index(receiver) {
                method_groups[i].push((name, data));
            }
        }
        method_groups.into_iter()
            .enumerate()
            .flat_map(|(i, methods)| self.process_methods(i, methods))
            .collect()
    }
    pub fn get_comp_index(&self, cname: CompName) -> Option<usize> {
        for c in self.compnames.iter().enumerate() {
            if *c.1 == cname {return Some(c.0)}
        } None
    }
    fn process_methods(&mut self, i: usize, methods: Vec<(MethodName, Data)>) -> Vec<Event> {
        methods.into_iter().flat_map(|(n, d)| 
            self.components[i].apply(n, d))
            .collect()
    }
}
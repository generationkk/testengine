use crate::components::chanels::{CompName, Event};


#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DynError {
    MismatchedTyeps(String, String)
}
#[derive(Debug, Clone)]
pub enum Data {
    Int(isize),
    Float(f64),
    Index(usize),
    Str(&'static str),
    Atom(&'static str),
    Set(Vec<Data>),
    Nil,
}
impl PartialEq for Data {
    fn eq(&self, other: &Self) -> bool {
        use Data::*;
        match (self, other) {
            (Int(a), Int(b)) => a == b,
            (Index(a), Index(b)) => a == b,
            (Str(a), Str(b)) => a == b,
            (Atom(a), Atom(b)) => a == b,
            (Float(a), Float(b)) if a.is_normal() && b.is_normal() => a == b,
            (Float(0.0), Float(0.0)) => true,
            (Nil, Nil) => true,
            (Set(a), Set(b)) => 
                !a.into_iter().zip(b.into_iter()).any(|(x, y)| x != y),
            (..) => false
        }
    }
}
impl Eq for Data{}

impl From<isize> for Data {
    fn from(value: isize) -> Self {
        Self::Int(value)
    }
}
impl From<usize> for Data {
    fn from(value: usize) -> Self {
        Self::Index(value)
    }
}
impl From<f64> for Data {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}
impl From<&'static str> for Data {
    fn from(value: &'static str) -> Self {
        Self::Str(value)
    }
}
impl From<()> for Data {
    fn from(_value: ()) -> Self {
        Self::Nil
    }
}
impl From<Vec<Data>> for Data {
    fn from(value: Vec<Data>) -> Self {
        Self::Set(value)
    }
}
impl Into<Event> for Data {
    fn into(self) -> Event {
        match self {
            Self::Set(x) => match x.as_slice() {
                [Self::Str(sender), Self::Str(n), data] => 
                    Event::new(n, data.clone()).sign(CompName(sender)),                             // remove clone
                _ => Event::new("invalid event", Self::Nil).sign(CompName("error"))
            },
            _ => Event::new("invalid event", Self::Nil).sign(CompName("error"))
        }
    }
}
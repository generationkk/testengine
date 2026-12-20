use std::cell::RefCell;

pub trait Component {
    fn new() -> Self;
}
pub trait Apply<M, E = ()> where Self: Component {
    fn apply(&mut self, method: M) -> Option<E>;
    fn apply_in(&mut self, chanel: &mut Chanel<E>, method: M) {
        if let Some(e) = self.apply(method) {
            chanel.0.get_mut().push(Event(e));
        }
    }
}

#[derive(Debug)]
pub struct Event<T>(T);
#[derive(Debug)]
pub struct Chanel<E>(RefCell<Vec<Event<E>>>);
impl<E> Chanel<E> {
    pub fn new() -> Self {Self(RefCell::new(Vec::new()))}
}

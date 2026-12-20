use std::sync::Mutex;

use crate::components::{CompCell, chanels::Chanel};

pub struct Runtime<'a> {
    components: Vec<&'a mut dyn CompCell>,
    chanels: Vec<Chanel<'a>>
}

impl<'a, 'b> Runtime<'a> where 'a: 'b {
    pub fn new() -> Self {
        Self { components: vec![], chanels: vec![] }
    }
    pub fn create_chanel(self,name: &'static str, components: &'a mut[&'a mut dyn CompCell]) -> Self {
        let mut s = self;
        s.chanels.push(Chanel::new(name, components));
        s
    }
}
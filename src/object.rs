use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::ast::Statement;

#[derive(Debug, Default)]
pub struct Environment {
    store: HashMap<String, ObjectType>,
    outer: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    pub fn new() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self::default()))
    }

    pub fn new_enclosed(outer: Rc<RefCell<Environment>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            store: HashMap::new(),
            outer: Some(outer),
        }))
    }

    pub fn get(&self, name: &str) -> Option<ObjectType> {
        if let Some(val) = self.store.get(name) {
            return Some(val.clone());
        }
        self.outer.as_ref().and_then(|o| o.borrow().get(name))
    }

    pub fn set(&mut self, name: String, value: ObjectType) {
        self.store.insert(name, value);
    }
}

#[derive(Clone, Debug)]
pub enum ObjectType {
    Number(i64),
    Boolean(bool),
    Function {
        name: String,
        parameters: Vec<String>,
        body: Vec<Statement>,
        env: Rc<RefCell<Environment>>,
    },
    Null,
}

impl PartialEq for ObjectType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ObjectType::Number(a), ObjectType::Number(b)) => a == b,
            (ObjectType::Boolean(a), ObjectType::Boolean(b)) => a == b,
            (ObjectType::Null, ObjectType::Null) => true,
            (
                ObjectType::Function {
                    name: n1,
                    parameters: p1,
                    body: b1,
                    ..
                },
                ObjectType::Function {
                    name: n2,
                    parameters: p2,
                    body: b2,
                    ..
                },
            ) => n1 == n2 && p1 == p2 && b1 == b2,
            _ => false,
        }
    }
}

impl Eq for ObjectType {}

impl ObjectType {
    pub fn inspect(&self) -> String {
        match self {
            ObjectType::Number(int) => int.to_string(),
            ObjectType::Boolean(b) => b.to_string(),
            ObjectType::Function {
                name, parameters, ..
            } => format!("fun {name}({})", parameters.join(", ")),
            ObjectType::Null => "null".to_string(),
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            ObjectType::Number(_) => "Number",
            ObjectType::Boolean(_) => "Boolean",
            ObjectType::Function { .. } => "Function",
            ObjectType::Null => "Null",
        }
    }
}

impl fmt::Display for ObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.inspect())
    }
}

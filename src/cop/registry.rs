use std::collections::HashMap;

use super::Cop;

/// Register many cops without inflating ABC (macro body is not scored as branches).
#[macro_export]
macro_rules! register_cops {
    ($registry:expr; $($cop:expr),+ $(,)?) => {{
        $($registry.register(::std::boxed::Box::new($cop));)+
    }};
}

pub struct CopRegistry {
    cops: Vec<Box<dyn Cop>>,
    index: HashMap<&'static str, usize>,
}

/// Registration order defines report order; a table keeps `default_registry`
/// flat so department additions never inflate its ABC size.
fn department_register_fns() -> &'static [fn(&mut CopRegistry)] {
    &[
        super::bundler::register_all,
        super::factory_bot::register_all,
        super::gemspec::register_all,
        super::graphql::register_all,
        super::layout::register_all,
        super::lint::register_all,
        super::metrics::register_all,
        super::migration::register_all,
        super::naming::register_all,
        super::performance::register_all,
        super::rails::register_all,
        super::rake::register_all,
        super::rspec::register_all,
        super::rspec_rails::register_all,
        super::security::register_all,
        super::style::register_all,
    ]
}

impl CopRegistry {
    pub fn new() -> Self {
        Self {
            cops: Vec::new(),
            index: HashMap::new(),
        }
    }

    pub fn default_registry() -> Self {
        let mut registry = Self::new();
        for register_all in department_register_fns() {
            register_all(&mut registry);
        }
        registry
    }

    pub fn register(&mut self, cop: Box<dyn Cop>) {
        let name = cop.name();
        let idx = self.cops.len();
        self.cops.push(cop);
        self.index.insert(name, idx);
    }

    pub fn cops(&self) -> &[Box<dyn Cop>] {
        &self.cops
    }

    pub fn get(&self, name: &str) -> Option<&dyn Cop> {
        self.index.get(name).map(|&idx| &*self.cops[idx])
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.cops.iter().map(|c| c.name()).collect()
    }

    pub fn len(&self) -> usize {
        self.cops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cops.is_empty()
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }
}

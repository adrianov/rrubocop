mod eval;
mod io_methods;
mod json_load;
mod open;

// Parity pass: newly wired cops (stubs ahead of implementations)
mod compound_hash;
mod marshal_load;
mod yaml_load;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    registry.register(Box::new(eval::Eval));
    registry.register(Box::new(io_methods::IoMethods));
    registry.register(Box::new(json_load::JsonLoad));
    registry.register(Box::new(open::Open));
    registry.register(Box::new(compound_hash::CompoundHash));
    registry.register(Box::new(marshal_load::MarshalLoad));
    registry.register(Box::new(yaml_load::YamlLoad));
}

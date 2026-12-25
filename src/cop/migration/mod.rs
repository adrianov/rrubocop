//! Migration department (rubocop core `Migration/*`).

mod department_name;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        department_name::DepartmentName,
    );
}

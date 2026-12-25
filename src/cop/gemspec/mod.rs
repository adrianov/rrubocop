//! Gemspec department cops (*.gemspec).

mod deprecated_attribute_assignment;
mod duplicated_assignment;
mod ordered_dependencies;
mod ordered_dependencies_group;
mod ruby_version_globals_usage;

mod add_runtime_dependency;
mod attribute_assignment;
mod development_dependencies;
mod require_mfa;
mod required_ruby_version;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        add_runtime_dependency::AddRuntimeDependency,
        attribute_assignment::AttributeAssignment,
        deprecated_attribute_assignment::DeprecatedAttributeAssignment,
        development_dependencies::DevelopmentDependencies,
        duplicated_assignment::DuplicatedAssignment,
        ordered_dependencies::OrderedDependencies,
        require_mfa::RequireMfa,
        required_ruby_version::RequiredRubyVersion,
        ruby_version_globals_usage::RubyVersionGlobalsUsage,
    );
}

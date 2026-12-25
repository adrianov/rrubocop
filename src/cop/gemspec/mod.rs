//! Gemspec department cops (*.gemspec).

mod deprecated_attribute_assignment;
mod duplicated_assignment;
mod ordered_dependencies;
mod ordered_dependencies_group;
mod ruby_version_globals_usage;

// Parity pass: newly wired cops (stubs ahead of implementations)
mod add_runtime_dependency;
mod attribute_assignment;
mod development_dependencies;
mod require_mfa;
mod required_ruby_version;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        deprecated_attribute_assignment::DeprecatedAttributeAssignment,
        duplicated_assignment::DuplicatedAssignment,
        ordered_dependencies::OrderedDependencies,
        ruby_version_globals_usage::RubyVersionGlobalsUsage,
        add_runtime_dependency::AddRuntimeDependency,
        attribute_assignment::AttributeAssignment,
        development_dependencies::DevelopmentDependencies,
        require_mfa::RequireMfa,
        required_ruby_version::RequiredRubyVersion,
    );
}

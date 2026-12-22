mod association_style;
mod attribute_defined_statically;
mod consistent_parentheses_style;
mod create_list;
mod excessive_create_list;
mod factory_association_with_strategy;
mod factory_class_name;
mod factory_name_style;
mod id_sequence;
mod redundant_factory_option;
mod support;
mod syntax_methods;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        association_style::AssociationStyle,
        attribute_defined_statically::AttributeDefinedStatically,
        consistent_parentheses_style::ConsistentParenthesesStyle,
        create_list::CreateList,
        excessive_create_list::ExcessiveCreateList,
        factory_association_with_strategy::FactoryAssociationWithStrategy,
        factory_class_name::FactoryClassName,
        factory_name_style::FactoryNameStyle,
        id_sequence::IdSequence,
        redundant_factory_option::RedundantFactoryOption,
        syntax_methods::SyntaxMethods,
    );
}

mod accessor_method_name;
mod ascii_identifiers;
mod binary_operator_parameter_name;
mod block_forwarding;
mod class_and_module_camel_case;
mod constant_name;
mod file_name;
mod method_name;
mod predicate_method;
mod predicate_prefix;
mod variable_name;

// Parity pass: newly wired cops (stubs ahead of implementations)
mod block_parameter_name;
mod heredoc_delimiter_case;
mod heredoc_delimiter_naming;
mod memoized_instance_variable_name;
mod method_parameter_name;
mod rescued_exceptions_variable_name;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        accessor_method_name::AccessorMethodName,
        ascii_identifiers::AsciiIdentifiers,
        binary_operator_parameter_name::BinaryOperatorParameterName,
        block_forwarding::BlockForwarding,
        class_and_module_camel_case::ClassAndModuleCamelCase,
        constant_name::ConstantName,
        file_name::FileName,
        method_name::MethodName,
        predicate_method::PredicateMethod,
        predicate_prefix::PredicatePrefix,
        variable_name::VariableName,
        block_parameter_name::BlockParameterName,
        heredoc_delimiter_case::HeredocDelimiterCase,
        heredoc_delimiter_naming::HeredocDelimiterNaming,
        memoized_instance_variable_name::MemoizedInstanceVariableName,
        method_parameter_name::MethodParameterName,
        rescued_exceptions_variable_name::RescuedExceptionsVariableName,
    );
}

mod ambiguous_block_association;
mod ambiguous_operator;
mod ambiguous_regexp_literal;
mod assignment_in_condition;
mod big_decimal_new;
mod binary_operator_with_identical_operands;
mod circular_argument_reference;
mod constant_definition_in_block;
mod constant_overwritten_in_rescue;
mod debugger;
mod deprecated_class_methods;
mod deprecated_open_ssl_constant;
mod duplicate_hash_key;
mod duplicate_magic_comment;
mod duplicate_match_pattern;
mod duplicate_methods;
mod each_with_object_argument;
mod else_layout;
mod empty_block;
mod empty_ensure;
mod empty_file;
mod empty_interpolation;
mod ensure_return;
mod flip_flop;
mod float_out_of_range;
mod format_parameter_mismatch;
mod implicit_string_concatenation;
mod ineffective_access_modifier;
mod inherit_exception;
mod it_without_arguments_in_block;
mod literal_as_condition;
mod literal_assignment_in_condition;
mod literal_in_interpolation;
mod loop_cop;
mod missing_cop_enable_directive;
mod missing_super;
mod mixed_case_range;
mod nested_method_definition;
mod next_without_accumulator;
mod no_return_in_begin_end_blocks;
mod non_local_exit_from_iterator;
mod ordered_magic_comments;
mod parentheses_as_grouped_expression;
mod percent_string_array;
mod percent_symbol_array;
mod rand_one;
mod redundant_cop_disable_directive;
mod redundant_cop_enable_directive;
mod redundant_regexp_quantifiers;
mod redundant_require_statement;
mod redundant_splat_expansion;
mod redundant_string_coercion;
mod require_parentheses;
mod require_range_parentheses;
mod require_relative_self_path;
mod rescue_exception;
mod safe_navigation_chain;
mod script_permission;
mod shadowed_exception;
mod suppressed_exception;
pub(crate) mod syntax;
pub use syntax::{Syntax, has_syntax_fatals};
mod underscore_prefixed_variable_name;
mod unified_integer;
mod unreachable_code;
mod unused_block_argument;
mod unused_method_argument;
mod useless_access_modifier;
mod useless_assignment;
mod useless_else_without_rescue;
mod useless_rescue;
mod useless_ruby2_keywords;
mod useless_setter_call;
mod void;

mod ambiguous_assignment;
mod ambiguous_operator_precedence;
mod ambiguous_range;
mod array_literal_in_regexp;
mod boolean_symbol;
mod constant_reassignment;
mod cop_directive_syntax;
mod deprecated_constants;
mod disjunctive_assignment_in_constructor;
mod duplicate_branch;
mod duplicate_case_condition;
mod duplicate_elsif_condition;
mod duplicate_regexp_character_class_element;
mod duplicate_require;
mod duplicate_rescue_exception;
mod duplicate_set_element;
mod empty_class;
mod empty_conditional_body;
mod empty_expression;
mod empty_in_pattern;
mod empty_when;
mod erb_new_arguments;
mod float_comparison;
mod hash_compare_by_identity;
mod hash_new_with_keyword_arguments_as_default;
mod identity_comparison;
mod incompatible_io_select_with_fiber_scheduler;
mod interpolation_check;
mod lambda_without_literal_block;
mod mixed_regexp_capture_types;
mod multiple_comparison;
mod nested_percent_literal;
mod non_atomic_file_operation;
mod non_deterministic_require_order;
mod numbered_parameter_assignment;
mod numeric_operation_with_constant_result;
mod or_assignment_to_constant;
mod out_of_range_regexp_ref;
mod raise_exception;
mod redundant_dir_glob_sort;
mod redundant_safe_navigation;
mod redundant_type_conversion;
mod redundant_with_index;
mod redundant_with_object;
mod refinement_import_methods;
mod regexp_as_condition;
mod rescue_type;
mod return_in_void_context;
mod safe_navigation_consistency;
mod safe_navigation_with_empty;
mod self_assignment;
mod send_with_mixin_argument;
mod shadowed_argument;
mod shared_mutable_default;
mod struct_new_override;
mod suppressed_exception_in_number_conversion;
mod symbol_conversion;
mod to_enum_arguments;
mod to_json;
mod top_level_return_with_argument;
mod trailing_comma_in_attribute_declaration;
mod triple_quotes;
mod unescaped_bracket_in_regexp;
mod unexpected_block_arity;
mod unmodified_reduce_accumulator;
mod unreachable_loop;
mod uri_escape_unescape;
mod uri_regexp;
mod useless_default_value_argument;
mod useless_defined;
mod useless_method_definition;
mod useless_numeric_operation;
mod useless_or;
mod useless_times;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        ambiguous_assignment::AmbiguousAssignment,
        ambiguous_block_association::AmbiguousBlockAssociation,
        ambiguous_operator::AmbiguousOperator,
        ambiguous_operator_precedence::AmbiguousOperatorPrecedence,
        ambiguous_range::AmbiguousRange,
        ambiguous_regexp_literal::AmbiguousRegexpLiteral,
        array_literal_in_regexp::ArrayLiteralInRegexp,
        assignment_in_condition::AssignmentInCondition,
        big_decimal_new::BigDecimalNew,
        binary_operator_with_identical_operands::BinaryOperatorWithIdenticalOperands,
        boolean_symbol::BooleanSymbol,
        circular_argument_reference::CircularArgumentReference,
        constant_definition_in_block::ConstantDefinitionInBlock,
        constant_overwritten_in_rescue::ConstantOverwrittenInRescue,
        constant_reassignment::ConstantReassignment,
        cop_directive_syntax::CopDirectiveSyntax,
        debugger::Debugger,
        deprecated_class_methods::DeprecatedClassMethods,
        deprecated_constants::DeprecatedConstants,
        deprecated_open_ssl_constant::DeprecatedOpenSSLConstant,
        disjunctive_assignment_in_constructor::DisjunctiveAssignmentInConstructor,
        duplicate_branch::DuplicateBranch,
        duplicate_case_condition::DuplicateCaseCondition,
        duplicate_elsif_condition::DuplicateElsifCondition,
        duplicate_hash_key::DuplicateHashKey,
        duplicate_magic_comment::DuplicateMagicComment,
        duplicate_match_pattern::DuplicateMatchPattern,
        duplicate_methods::DuplicateMethods,
        duplicate_regexp_character_class_element::DuplicateRegexpCharacterClassElement,
        duplicate_require::DuplicateRequire,
        duplicate_rescue_exception::DuplicateRescueException,
        duplicate_set_element::DuplicateSetElement,
        each_with_object_argument::EachWithObjectArgument,
        else_layout::ElseLayout,
        empty_block::EmptyBlock,
        empty_class::EmptyClass,
        empty_conditional_body::EmptyConditionalBody,
        empty_ensure::EmptyEnsure,
        empty_expression::EmptyExpression,
        empty_file::EmptyFile,
        empty_in_pattern::EmptyInPattern,
        empty_interpolation::EmptyInterpolation,
        empty_when::EmptyWhen,
        ensure_return::EnsureReturn,
        erb_new_arguments::ErbNewArguments,
        flip_flop::FlipFlop,
        float_comparison::FloatComparison,
        float_out_of_range::FloatOutOfRange,
        format_parameter_mismatch::FormatParameterMismatch,
        hash_compare_by_identity::HashCompareByIdentity,
        hash_new_with_keyword_arguments_as_default::HashNewWithKeywordArgumentsAsDefault,
        identity_comparison::IdentityComparison,
        implicit_string_concatenation::ImplicitStringConcatenation,
        incompatible_io_select_with_fiber_scheduler::IncompatibleIoSelectWithFiberScheduler,
        ineffective_access_modifier::IneffectiveAccessModifier,
        inherit_exception::InheritException,
        interpolation_check::InterpolationCheck,
        it_without_arguments_in_block::ItWithoutArgumentsInBlock,
        lambda_without_literal_block::LambdaWithoutLiteralBlock,
        literal_as_condition::LiteralAsCondition,
        literal_assignment_in_condition::LiteralAssignmentInCondition,
        literal_in_interpolation::LiteralInInterpolation,
        loop_cop::Loop,
        missing_cop_enable_directive::MissingCopEnableDirective,
        missing_super::MissingSuper,
        mixed_case_range::MixedCaseRange,
        mixed_regexp_capture_types::MixedRegexpCaptureTypes,
        multiple_comparison::MultipleComparison,
        nested_method_definition::NestedMethodDefinition,
        nested_percent_literal::NestedPercentLiteral,
        next_without_accumulator::NextWithoutAccumulator,
        no_return_in_begin_end_blocks::NoReturnInBeginEndBlocks,
        non_atomic_file_operation::NonAtomicFileOperation,
        non_deterministic_require_order::NonDeterministicRequireOrder,
        non_local_exit_from_iterator::NonLocalExitFromIterator,
        numbered_parameter_assignment::NumberedParameterAssignment,
        numeric_operation_with_constant_result::NumericOperationWithConstantResult,
        or_assignment_to_constant::OrAssignmentToConstant,
        ordered_magic_comments::OrderedMagicComments,
        out_of_range_regexp_ref::OutOfRangeRegexpRef,
        parentheses_as_grouped_expression::ParenthesesAsGroupedExpression,
        percent_string_array::PercentStringArray,
        percent_symbol_array::PercentSymbolArray,
        raise_exception::RaiseException,
        rand_one::RandOne,
        redundant_cop_disable_directive::RedundantCopDisableDirective,
        redundant_cop_enable_directive::RedundantCopEnableDirective,
        redundant_dir_glob_sort::RedundantDirGlobSort,
        redundant_regexp_quantifiers::RedundantRegexpQuantifiers,
        redundant_require_statement::RedundantRequireStatement,
        redundant_safe_navigation::RedundantSafeNavigation,
        redundant_splat_expansion::RedundantSplatExpansion,
        redundant_string_coercion::RedundantStringCoercion,
        redundant_type_conversion::RedundantTypeConversion,
        redundant_with_index::RedundantWithIndex,
        redundant_with_object::RedundantWithObject,
        refinement_import_methods::RefinementImportMethods,
        regexp_as_condition::RegexpAsCondition,
        require_parentheses::RequireParentheses,
        require_range_parentheses::RequireRangeParentheses,
        require_relative_self_path::RequireRelativeSelfPath,
        rescue_exception::RescueException,
        rescue_type::RescueType,
        return_in_void_context::ReturnInVoidContext,
        safe_navigation_chain::SafeNavigationChain,
        safe_navigation_consistency::SafeNavigationConsistency,
        safe_navigation_with_empty::SafeNavigationWithEmpty,
        script_permission::ScriptPermission,
        self_assignment::SelfAssignment,
        send_with_mixin_argument::SendWithMixinArgument,
        shadowed_argument::ShadowedArgument,
        shadowed_exception::ShadowedException,
        shared_mutable_default::SharedMutableDefault,
        struct_new_override::StructNewOverride,
        suppressed_exception::SuppressedException,
        suppressed_exception_in_number_conversion::SuppressedExceptionInNumberConversion,
        symbol_conversion::SymbolConversion,
        syntax::Syntax,
        to_enum_arguments::ToEnumArguments,
        to_json::ToJson,
        top_level_return_with_argument::TopLevelReturnWithArgument,
        trailing_comma_in_attribute_declaration::TrailingCommaInAttributeDeclaration,
        triple_quotes::TripleQuotes,
        underscore_prefixed_variable_name::UnderscorePrefixedVariableName,
        unescaped_bracket_in_regexp::UnescapedBracketInRegexp,
        unexpected_block_arity::UnexpectedBlockArity,
        unified_integer::UnifiedInteger,
        unmodified_reduce_accumulator::UnmodifiedReduceAccumulator,
        unreachable_code::UnreachableCode,
        unreachable_loop::UnreachableLoop,
        unused_block_argument::UnusedBlockArgument,
        unused_method_argument::UnusedMethodArgument,
        uri_escape_unescape::UriEscapeUnescape,
        uri_regexp::UriRegexp,
        useless_access_modifier::UselessAccessModifier,
        useless_assignment::UselessAssignment,
        useless_default_value_argument::UselessDefaultValueArgument,
        useless_defined::UselessDefined,
        useless_else_without_rescue::UselessElseWithoutRescue,
        useless_method_definition::UselessMethodDefinition,
        useless_numeric_operation::UselessNumericOperation,
        useless_or::UselessOr,
        useless_rescue::UselessRescue,
        useless_ruby2_keywords::UselessRuby2Keywords,
        useless_setter_call::UselessSetterCall,
        useless_times::UselessTimes,
        void::Void,
    );
}

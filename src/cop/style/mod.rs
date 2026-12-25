mod alias;
mod and_or;
mod arguments_forwarding;
mod array_intersect;
mod array_join;
mod attr;
mod bare_percent_literals;
mod begin_block;
mod block_comments;
mod block_delimiters;
mod case_equality;
mod case_like_if;
mod character_literal;
mod class_and_module_children;
mod class_check;
mod class_methods;
mod class_methods_definitions;
mod class_vars;
mod colon_method_call;
mod command_literal;
mod comment_annotation;
mod comparable_clamp;
mod concat_array_literals;
mod conditional_assignment;
mod data_inheritance;
mod date_time;
mod def_with_parentheses;
mod dir_empty;
mod each_for_simple_loop;
mod each_with_object;
mod empty_case_condition;
mod empty_else;
mod empty_heredoc;
mod empty_lambda_parameter;
mod empty_literal;
mod end_block;
mod endless_method;
mod even_odd;
mod exact_regexp_match;
mod explicit_block_argument;
mod file_empty;
mod for_cop;
mod format_string;
mod frozen_string_literal_comment;
mod global_std_stream;
mod global_vars;
mod hash_syntax;
pub(crate) mod heuristics;
mod identical_conditional_branches;
mod if_inside_else;
mod if_unless_modifier_of_if_unless;
mod if_with_boolean_literal_branches;
mod if_with_semicolon;
mod in_pattern_then;
mod infinite_loop;
mod invertible_unless_condition;
mod it_block_parameter;
mod keyword_arguments_merging;
mod lambda;
mod lambda_call;
mod line_end_concatenation;
mod magic_comment_format;
mod method_call_with_args_parentheses;
mod method_call_without_args_parentheses;
mod method_def_parentheses;
mod min_max_comparison;
mod missing_respond_to_missing;
mod module_function;
mod multiline_if_modifier;
mod multiline_if_then;
mod multiline_memoization;
mod multiline_ternary_operator;
mod negated_if;
mod negated_while;
mod nested_file_dirname;
mod nested_modifier;
mod nested_parenthesized_calls;
mod nested_ternary_operator;
mod next;
mod nil_comparison;
mod non_nil_check;
mod not;
mod numeric_literal_prefix;
mod one_line_conditional;
mod open_struct_use;
mod operator_method_call;
mod optional_arguments;
mod parallel_assignment;
mod parentheses_around_condition;
mod percent_literal_delimiters;
mod percent_q_literals;
mod perl_backrefs;
mod preferred_hash_methods;
mod proc;
mod quoted_symbols;
mod raise_args;
mod redundant_array_constructor;
mod redundant_begin;
mod redundant_capital_w;
mod redundant_constant_base;
mod redundant_current_directory_in_path;
mod redundant_double_splat_hash_braces;
mod redundant_each;
mod redundant_exception;
mod redundant_filter_chain;
mod redundant_freeze;
mod redundant_heredoc_delimiter_quotes;
mod redundant_interpolation;
mod redundant_line_continuation;
mod redundant_parentheses;
mod redundant_percent_q;
mod redundant_regexp_argument;
mod redundant_regexp_constructor;
mod redundant_return;
mod redundant_self;
mod redundant_sort_by;
mod redundant_string_escape;
mod regexp_literal;
mod rescue_modifier;
mod rescue_standard_error;
mod return_nil;
mod return_nil_in_predicate_method_definition;
mod safe_navigation;
mod sample;
mod self_assignment;
mod semicolon;
mod signal_exception;
mod single_line_do_end_block;
mod single_line_methods;
mod special_global_vars;
mod stabby_lambda_parentheses;
mod string_literals;
mod string_literals_in_interpolation;
mod strip;
mod super_with_args_parentheses;
mod symbol_array;
mod symbol_literal;
mod symbol_proc;
mod ternary_parentheses;
mod trailing_body_on_class;
mod trailing_body_on_module;
mod trailing_comma_args;
mod trailing_comma_in_arguments;
mod trailing_comma_in_array_literal;
mod trailing_comma_in_hash_literal;
mod trivial_accessors;
mod unless_else;
mod variable_interpolation;
mod when_then;
mod while_until_do;
mod while_until_modifier;
mod word_array;
mod yaml_file_read;
mod zero_length_predicate;

// Parity pass: newly wired cops (stubs ahead of implementations)
mod access_modifier_declarations;
mod accessor_grouping;
mod ambiguous_endless_method_definition;
mod bisected_attr_accessor;
mod bitwise_predicate;
mod class_equality_comparison;
mod collection_compact;
mod collection_querying;
mod colon_method_definition;
mod combinable_defined;
mod combinable_loops;
mod commented_keyword;
mod comparable_between;
mod dig_chain;
mod dir;
mod document_dynamic_eval_definition;
mod double_cop_disable_directive;
mod double_negation;
mod empty_block_parameter;
mod empty_method;
mod empty_string_inside_interpolation;
mod encoding;
mod env_home;
mod eval_with_location;
mod expand_path_arguments;
mod exponential_notation;
mod fetch_env_var;
mod file_null;
mod file_read;
mod file_touch;
mod file_write;
mod float_division;
mod format_string_token;
mod hash_as_last_array_item;
mod hash_conversion;
mod hash_each_methods;
mod hash_except;
mod hash_fetch_chain;
mod hash_like_case;
mod hash_slice;
mod hash_transform_keys;
mod hash_transform_values;
mod inverse_methods;
mod it_assignment;
mod keyword_parameters_order;
mod map_compact_with_conditional_block;
mod map_into_array;
mod map_to_hash;
mod map_to_set;
mod min_max;
mod mixin_grouping;
mod mixin_usage;
mod multiline_block_chain;
mod multiline_in_pattern_then;
mod multiline_when_then;
mod multiple_comparison;
mod mutable_constant;
mod negated_if_else_condition;
mod negated_unless;
mod nil_lambda;
mod numbered_parameters;
mod numbered_parameters_limit;
mod numeric_literals;
mod numeric_predicate;
mod object_then;
mod optional_boolean_parameter;
mod or_assignment;
mod random_with_offset;
mod redundant_argument;
mod redundant_array_flatten;
mod redundant_assignment;
mod redundant_condition;
mod redundant_conditional;
mod redundant_fetch_block;
mod redundant_file_extension_in_require;
mod redundant_format;
mod redundant_initialize;
mod redundant_interpolation_unfreeze;
mod redundant_regexp_character_class;
mod redundant_regexp_escape;
mod redundant_self_assignment;
mod redundant_self_assignment_branch;
mod redundant_sort;
mod safe_navigation_chain_length;
mod select_by_regexp;
mod send_with_literal_method_name;
mod single_argument_dig;
mod slicing_with_range;
mod sole_nested_conditional;
mod stderr_puts;
mod string_chars;
mod string_concatenation;
mod struct_inheritance;
mod super_arguments;
mod swap_values;
mod trailing_body_on_method_definition;
mod trailing_method_end_statement;
mod trailing_underscore_variable;
mod unpack_first;
mod yoda_condition;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        alias::Alias,
        and_or::AndOr,
        arguments_forwarding::ArgumentsForwarding,
        array_intersect::ArrayIntersect,
        array_join::ArrayJoin,
        attr::Attr,
        bare_percent_literals::BarePercentLiterals,
        begin_block::BeginBlock,
        block_comments::BlockComments,
        block_delimiters::BlockDelimiters,
        case_equality::CaseEquality,
        case_like_if::CaseLikeIf,
        character_literal::CharacterLiteral,
        class_and_module_children::ClassAndModuleChildren,
        class_check::ClassCheck,
        class_methods::ClassMethods,
        class_methods_definitions::ClassMethodsDefinitions,
        class_vars::ClassVars,
        colon_method_call::ColonMethodCall,
        command_literal::CommandLiteral,
        comment_annotation::CommentAnnotation,
        comparable_clamp::ComparableClamp,
        concat_array_literals::ConcatArrayLiterals,
        conditional_assignment::ConditionalAssignment,
        data_inheritance::DataInheritance,
        date_time::DateTime,
        def_with_parentheses::DefWithParentheses,
        dir_empty::DirEmpty,
        each_for_simple_loop::EachForSimpleLoop,
        each_with_object::EachWithObject,
        empty_case_condition::EmptyCaseCondition,
        empty_else::EmptyElse,
        empty_heredoc::EmptyHeredoc,
        empty_lambda_parameter::EmptyLambdaParameter,
        empty_literal::EmptyLiteral,
        end_block::EndBlock,
        endless_method::EndlessMethod,
        even_odd::EvenOdd,
        exact_regexp_match::ExactRegexpMatch,
        explicit_block_argument::ExplicitBlockArgument,
        file_empty::FileEmpty,
        for_cop::For,
        format_string::FormatString,
        frozen_string_literal_comment::FrozenStringLiteralComment,
        global_std_stream::GlobalStdStream,
        global_vars::GlobalVars,
        hash_syntax::HashSyntax,
        identical_conditional_branches::IdenticalConditionalBranches,
        if_inside_else::IfInsideElse,
        if_unless_modifier_of_if_unless::IfUnlessModifierOfIfUnless,
        if_with_boolean_literal_branches::IfWithBooleanLiteralBranches,
        if_with_semicolon::IfWithSemicolon,
        in_pattern_then::InPatternThen,
        infinite_loop::InfiniteLoop,
        invertible_unless_condition::InvertibleUnlessCondition,
        it_block_parameter::ItBlockParameter,
        keyword_arguments_merging::KeywordArgumentsMerging,
        lambda::Lambda,
        lambda_call::LambdaCall,
        line_end_concatenation::LineEndConcatenation,
        magic_comment_format::MagicCommentFormat,
        method_call_with_args_parentheses::MethodCallWithArgsParentheses,
        method_call_without_args_parentheses::MethodCallWithoutArgsParentheses,
        method_def_parentheses::MethodDefParentheses,
        min_max_comparison::MinMaxComparison,
        missing_respond_to_missing::MissingRespondToMissing,
        module_function::ModuleFunction,
        multiline_if_modifier::MultilineIfModifier,
        multiline_if_then::MultilineIfThen,
        multiline_memoization::MultilineMemoization,
        multiline_ternary_operator::MultilineTernaryOperator,
        negated_if::NegatedIf,
        negated_while::NegatedWhile,
        nested_file_dirname::NestedFileDirname,
        nested_modifier::NestedModifier,
        nested_parenthesized_calls::NestedParenthesizedCalls,
        nested_ternary_operator::NestedTernaryOperator,
        next::Next,
        nil_comparison::NilComparison,
        non_nil_check::NonNilCheck,
        not::Not,
        numeric_literal_prefix::NumericLiteralPrefix,
        one_line_conditional::OneLineConditional,
        open_struct_use::OpenStructUse,
        operator_method_call::OperatorMethodCall,
        optional_arguments::OptionalArguments,
        parallel_assignment::ParallelAssignment,
        parentheses_around_condition::ParenthesesAroundCondition,
        percent_literal_delimiters::PercentLiteralDelimiters,
        percent_q_literals::PercentQLiterals,
        perl_backrefs::PerlBackrefs,
        preferred_hash_methods::PreferredHashMethods,
        proc::Proc,
        quoted_symbols::QuotedSymbols,
        raise_args::RaiseArgs,
        redundant_array_constructor::RedundantArrayConstructor,
        redundant_begin::RedundantBegin,
        redundant_capital_w::RedundantCapitalW,
        redundant_constant_base::RedundantConstantBase,
        redundant_current_directory_in_path::RedundantCurrentDirectoryInPath,
        redundant_double_splat_hash_braces::RedundantDoubleSplatHashBraces,
        redundant_each::RedundantEach,
        redundant_exception::RedundantException,
        redundant_filter_chain::RedundantFilterChain,
        redundant_freeze::RedundantFreeze,
        redundant_heredoc_delimiter_quotes::RedundantHeredocDelimiterQuotes,
        redundant_interpolation::RedundantInterpolation,
        redundant_line_continuation::RedundantLineContinuation,
        redundant_parentheses::RedundantParentheses,
        redundant_percent_q::RedundantPercentQ,
        redundant_regexp_argument::RedundantRegexpArgument,
        redundant_regexp_constructor::RedundantRegexpConstructor,
        redundant_return::RedundantReturn,
        redundant_self::RedundantSelf,
        redundant_sort_by::RedundantSortBy,
        redundant_string_escape::RedundantStringEscape,
        regexp_literal::RegexpLiteral,
        rescue_modifier::RescueModifier,
        rescue_standard_error::RescueStandardError,
        return_nil::ReturnNil,
        return_nil_in_predicate_method_definition::ReturnNilInPredicateMethodDefinition,
        safe_navigation::SafeNavigation,
        sample::Sample,
        self_assignment::SelfAssignment,
        semicolon::Semicolon,
        signal_exception::SignalException,
        single_line_do_end_block::SingleLineDoEndBlock,
        single_line_methods::SingleLineMethods,
        special_global_vars::SpecialGlobalVars,
        stabby_lambda_parentheses::StabbyLambdaParentheses,
        string_literals::StringLiterals,
        string_literals_in_interpolation::StringLiteralsInInterpolation,
        strip::Strip,
        super_with_args_parentheses::SuperWithArgsParentheses,
        symbol_array::SymbolArray,
        symbol_literal::SymbolLiteral,
        symbol_proc::SymbolProc,
        ternary_parentheses::TernaryParentheses,
        trailing_body_on_class::TrailingBodyOnClass,
        trailing_body_on_module::TrailingBodyOnModule,
        trailing_comma_in_arguments::TrailingCommaInArguments,
        trailing_comma_in_array_literal::TrailingCommaInArrayLiteral,
        trailing_comma_in_hash_literal::TrailingCommaInHashLiteral,
        trivial_accessors::TrivialAccessors,
        unless_else::UnlessElse,
        variable_interpolation::VariableInterpolation,
        when_then::WhenThen,
        while_until_do::WhileUntilDo,
        while_until_modifier::WhileUntilModifier,
        word_array::WordArray,
        yaml_file_read::YAMLFileRead,
        zero_length_predicate::ZeroLengthPredicate,
        access_modifier_declarations::AccessModifierDeclarations,
        accessor_grouping::AccessorGrouping,
        ambiguous_endless_method_definition::AmbiguousEndlessMethodDefinition,
        bisected_attr_accessor::BisectedAttrAccessor,
        bitwise_predicate::BitwisePredicate,
        class_equality_comparison::ClassEqualityComparison,
        collection_compact::CollectionCompact,
        collection_querying::CollectionQuerying,
        colon_method_definition::ColonMethodDefinition,
        combinable_defined::CombinableDefined,
        combinable_loops::CombinableLoops,
        commented_keyword::CommentedKeyword,
        comparable_between::ComparableBetween,
        dig_chain::DigChain,
        dir::Dir,
        document_dynamic_eval_definition::DocumentDynamicEvalDefinition,
        double_cop_disable_directive::DoubleCopDisableDirective,
        double_negation::DoubleNegation,
        empty_block_parameter::EmptyBlockParameter,
        empty_method::EmptyMethod,
        empty_string_inside_interpolation::EmptyStringInsideInterpolation,
        encoding::Encoding,
        env_home::EnvHome,
        eval_with_location::EvalWithLocation,
        expand_path_arguments::ExpandPathArguments,
        exponential_notation::ExponentialNotation,
        fetch_env_var::FetchEnvVar,
        file_null::FileNull,
        file_read::FileRead,
        file_touch::FileTouch,
        file_write::FileWrite,
        float_division::FloatDivision,
        format_string_token::FormatStringToken,
        hash_as_last_array_item::HashAsLastArrayItem,
        hash_conversion::HashConversion,
        hash_each_methods::HashEachMethods,
        hash_except::HashExcept,
        hash_fetch_chain::HashFetchChain,
        hash_like_case::HashLikeCase,
        hash_slice::HashSlice,
        hash_transform_keys::HashTransformKeys,
        hash_transform_values::HashTransformValues,
        inverse_methods::InverseMethods,
        it_assignment::ItAssignment,
        keyword_parameters_order::KeywordParametersOrder,
        map_compact_with_conditional_block::MapCompactWithConditionalBlock,
        map_into_array::MapIntoArray,
        map_to_hash::MapToHash,
        map_to_set::MapToSet,
        min_max::MinMax,
        mixin_grouping::MixinGrouping,
        mixin_usage::MixinUsage,
        multiline_block_chain::MultilineBlockChain,
        multiline_in_pattern_then::MultilineInPatternThen,
        multiline_when_then::MultilineWhenThen,
        multiple_comparison::MultipleComparison,
        mutable_constant::MutableConstant,
        negated_if_else_condition::NegatedIfElseCondition,
        negated_unless::NegatedUnless,
        nil_lambda::NilLambda,
        numbered_parameters::NumberedParameters,
        numbered_parameters_limit::NumberedParametersLimit,
        numeric_literals::NumericLiterals,
        numeric_predicate::NumericPredicate,
        object_then::ObjectThen,
        optional_boolean_parameter::OptionalBooleanParameter,
        or_assignment::OrAssignment,
        random_with_offset::RandomWithOffset,
        redundant_argument::RedundantArgument,
        redundant_array_flatten::RedundantArrayFlatten,
        redundant_assignment::RedundantAssignment,
        redundant_condition::RedundantCondition,
        redundant_conditional::RedundantConditional,
        redundant_fetch_block::RedundantFetchBlock,
        redundant_file_extension_in_require::RedundantFileExtensionInRequire,
        redundant_format::RedundantFormat,
        redundant_initialize::RedundantInitialize,
        redundant_interpolation_unfreeze::RedundantInterpolationUnfreeze,
        redundant_regexp_character_class::RedundantRegexpCharacterClass,
        redundant_regexp_escape::RedundantRegexpEscape,
        redundant_self_assignment::RedundantSelfAssignment,
        redundant_self_assignment_branch::RedundantSelfAssignmentBranch,
        redundant_sort::RedundantSort,
        safe_navigation_chain_length::SafeNavigationChainLength,
        select_by_regexp::SelectByRegexp,
        send_with_literal_method_name::SendWithLiteralMethodName,
        single_argument_dig::SingleArgumentDig,
        slicing_with_range::SlicingWithRange,
        sole_nested_conditional::SoleNestedConditional,
        stderr_puts::StderrPuts,
        string_chars::StringChars,
        string_concatenation::StringConcatenation,
        struct_inheritance::StructInheritance,
        super_arguments::SuperArguments,
        swap_values::SwapValues,
        trailing_body_on_method_definition::TrailingBodyOnMethodDefinition,
        trailing_method_end_statement::TrailingMethodEndStatement,
        trailing_underscore_variable::TrailingUnderscoreVariable,
        unpack_first::UnpackFirst,
        yoda_condition::YodaCondition,
    );
}

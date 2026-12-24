mod ancestors_include;
mod big_decimal_with_numeric_argument;
mod bind_call;
mod caller;
mod collection_literal_in_loop;
mod compare_with_block;
mod concurrent_monotonic_time;
mod constant_regexp;
mod count;
mod delete_affix;
mod delete_prefix;
mod delete_suffix;
mod detect;
mod double_start_end_with;
mod end_with;
mod fixed_size;
mod flat_map;
mod inefficient_hash_search;
mod map_compact;
mod map_method_chain;
mod method_object_as_block;
mod node_facts;
mod range_include;
mod redundant_block_call;
mod redundant_equality_comparison_block;
mod redundant_match;
mod redundant_merge;
mod redundant_sort_block;
mod redundant_split_regexp_argument;
mod redundant_string_chars;
mod regex_meta;
mod regexp_match;
mod reverse_each;
mod reverse_first;
mod size;
mod sort_cmp;
mod sort_reverse;
mod squeeze;
mod start_end;
mod start_with;
mod string_bytesize;
mod string_identifier_argument;
mod string_include;
mod string_replacement;
mod sum;
mod times_map;
mod unfreeze_string;
mod uri_default_parser;
mod util;
mod zip_without_block;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        ancestors_include::AncestorsInclude,
        big_decimal_with_numeric_argument::BigDecimalWithNumericArgument,
        bind_call::BindCall,
        caller::Caller,
        collection_literal_in_loop::CollectionLiteralInLoop,
        compare_with_block::CompareWithBlock,
        concurrent_monotonic_time::ConcurrentMonotonicTime,
        constant_regexp::ConstantRegexp,
        count::Count,
        delete_prefix::DeletePrefix,
        delete_suffix::DeleteSuffix,
        detect::Detect,
        double_start_end_with::DoubleStartEndWith,
        end_with::EndWith,
        fixed_size::FixedSize,
        flat_map::FlatMap,
        inefficient_hash_search::InefficientHashSearch,
        map_compact::MapCompact,
        map_method_chain::MapMethodChain,
        method_object_as_block::MethodObjectAsBlock,
        range_include::RangeInclude,
        redundant_block_call::RedundantBlockCall,
        redundant_equality_comparison_block::RedundantEqualityComparisonBlock,
        redundant_match::RedundantMatch,
        redundant_merge::RedundantMerge,
        redundant_sort_block::RedundantSortBlock,
        redundant_split_regexp_argument::RedundantSplitRegexpArgument,
        redundant_string_chars::RedundantStringChars,
        regexp_match::RegexpMatch,
        reverse_each::ReverseEach,
        reverse_first::ReverseFirst,
        size::Size,
        sort_reverse::SortReverse,
        squeeze::Squeeze,
        start_with::StartWith,
        string_bytesize::StringBytesize,
        string_identifier_argument::StringIdentifierArgument,
        string_include::StringInclude,
        string_replacement::StringReplacement,
        sum::Sum,
        times_map::TimesMap,
        unfreeze_string::UnfreezeString,
        uri_default_parser::UriDefaultParser,
        zip_without_block::ZipWithoutBlock,
    );
}

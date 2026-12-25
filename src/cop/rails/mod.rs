mod util;

mod active_record_aliases;
mod active_record_callbacks_order;
mod active_record_override;
mod active_support_aliases;
mod application_controller;
mod application_job;
mod application_mailer;
mod application_record;
mod arel_star;
mod assert_not;
mod belongs_to;
mod blank;
mod bulk_change_table;
mod content_tag;
mod create_table_with_timestamps;
mod date;
mod delegate;
mod delegate_allow_blank;
mod dynamic_find_by;
mod eager_evaluation_log_message;
mod enforce_superclass;
mod enum_hash;
mod enum_uniqueness;
mod environment_comparison;
mod exit;
mod file_path;
mod find_by;
mod find_each;
mod has_and_belongs_to_many;
mod has_many_or_has_one_dependent;
mod helper_instance_variable;
mod http_positional_arguments;
mod http_status;
mod ignored_skip_action_filter_option;
mod index_by;
mod index_with;
mod inverse_of;
mod lexically_scoped_action_filter;
mod link_to_blank;
mod not_null_column;
mod output;
mod output_safety;
mod pick;
mod pluralization_grammar;
mod presence;
mod present;
mod rake_environment;
mod read_write_attribute;
mod redundant_active_record_all_method;
mod redundant_allow_nil;
mod redundant_foreign_key;
mod redundant_receiver_in_with_options;
mod reflection_class_name;
mod refute_methods;
mod relative_date_constant;
mod request_referer;
mod reversible_migration;
mod root_pathname_methods;
mod safe_navigation;
mod safe_navigation_with_blank;
mod scope_args;
mod skips_model_validations;
mod time_zone;
mod uniq_before_pluck;
mod unique_validation_without_index;
mod unknown_env;
mod validation;

// Parity pass: newly wired cops (stubs ahead of implementations)
mod action_controller_flash_before_render;
mod action_controller_test_case;
mod action_order;
mod active_support_on_load;
mod add_column_index;
mod after_commit_override;
mod attribute_default_block_value;
mod compact_blank;
mod dangerous_column_names;
mod deprecated_active_model_errors_methods;
mod dot_separated_keys;
mod duplicate_association;
mod duplicate_scope;
mod duration_arithmetic;
mod enum_syntax;
mod env_local;
mod expanded_date_range;
mod find_by_id;
mod freeze_time;
mod i18n_lazy_lookup;
mod i18n_locale_assignment;
mod ignored_columns_assignment;
mod inquiry;
mod mailer_name;
mod match_route;
mod migration_class_name;
mod multiple_route_paths;
mod negate_include;
mod pluck;
mod pluck_in_where;
mod redundant_presence_validation_on_belongs_to;
mod redundant_travel_back;
mod render_inline;
mod render_plain_text;
mod response_parsed_body;
mod root_join_chain;
mod root_public_path;
mod select_map;
mod short_i18n;
mod squished_sql_heredocs;
mod strip_heredoc;
mod strong_parameters_expect;
mod three_state_boolean_column;
mod time_zone_assignment;
mod to_formatted_s;
mod to_s_with_argument;
mod top_level_hash_with_indifferent_access;
mod transaction_exit_statement;
mod unused_render_content;
mod where_equals;
mod where_exists;
mod where_missing;
mod where_not;
mod where_not_with_multiple_conditions;
mod where_range;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        active_record_aliases::ActiveRecordAliases,
        active_record_callbacks_order::ActiveRecordCallbacksOrder,
        active_record_override::ActiveRecordOverride,
        active_support_aliases::ActiveSupportAliases,
        application_controller::ApplicationController,
        application_job::ApplicationJob,
        application_mailer::ApplicationMailer,
        application_record::ApplicationRecord,
        arel_star::ArelStar,
        assert_not::AssertNot,
        belongs_to::BelongsTo,
        blank::Blank,
        bulk_change_table::BulkChangeTable,
        content_tag::ContentTag,
        create_table_with_timestamps::CreateTableWithTimestamps,
        date::Date,
        delegate::Delegate,
        delegate_allow_blank::DelegateAllowBlank,
        dynamic_find_by::DynamicFindBy,
        eager_evaluation_log_message::EagerEvaluationLogMessage,
        enum_hash::EnumHash,
        enum_uniqueness::EnumUniqueness,
        environment_comparison::EnvironmentComparison,
        exit::Exit,
        file_path::FilePath,
        find_by::FindBy,
        find_each::FindEach,
        has_and_belongs_to_many::HasAndBelongsToMany,
        has_many_or_has_one_dependent::HasManyOrHasOneDependent,
        helper_instance_variable::HelperInstanceVariable,
        http_positional_arguments::HttpPositionalArguments,
        http_status::HttpStatus,
        ignored_skip_action_filter_option::IgnoredSkipActionFilterOption,
        index_by::IndexBy,
        index_with::IndexWith,
        inverse_of::InverseOf,
        lexically_scoped_action_filter::LexicallyScopedActionFilter,
        link_to_blank::LinkToBlank,
        not_null_column::NotNullColumn,
        output::Output,
        output_safety::OutputSafety,
        pick::Pick,
        pluralization_grammar::PluralizationGrammar,
        presence::Presence,
        present::Present,
        rake_environment::RakeEnvironment,
        read_write_attribute::ReadWriteAttribute,
        redundant_active_record_all_method::RedundantActiveRecordAllMethod,
        redundant_allow_nil::RedundantAllowNil,
        redundant_foreign_key::RedundantForeignKey,
        redundant_receiver_in_with_options::RedundantReceiverInWithOptions,
        reflection_class_name::ReflectionClassName,
        refute_methods::RefuteMethods,
        relative_date_constant::RelativeDateConstant,
        request_referer::RequestReferer,
        reversible_migration::ReversibleMigration,
        root_pathname_methods::RootPathnameMethods,
        safe_navigation::SafeNavigation,
        safe_navigation_with_blank::SafeNavigationWithBlank,
        scope_args::ScopeArgs,
        skips_model_validations::SkipsModelValidations,
        time_zone::TimeZone,
        uniq_before_pluck::UniqBeforePluck,
        unique_validation_without_index::UniqueValidationWithoutIndex,
        unknown_env::UnknownEnv,
        validation::Validation,
        action_controller_flash_before_render::ActionControllerFlashBeforeRender,
        action_controller_test_case::ActionControllerTestCase,
        action_order::ActionOrder,
        active_support_on_load::ActiveSupportOnLoad,
        add_column_index::AddColumnIndex,
        after_commit_override::AfterCommitOverride,
        attribute_default_block_value::AttributeDefaultBlockValue,
        compact_blank::CompactBlank,
        dangerous_column_names::DangerousColumnNames,
        deprecated_active_model_errors_methods::DeprecatedActiveModelErrorsMethods,
        dot_separated_keys::DotSeparatedKeys,
        duplicate_association::DuplicateAssociation,
        duplicate_scope::DuplicateScope,
        duration_arithmetic::DurationArithmetic,
        enum_syntax::EnumSyntax,
        env_local::EnvLocal,
        expanded_date_range::ExpandedDateRange,
        find_by_id::FindById,
        freeze_time::FreezeTime,
        i18n_lazy_lookup::I18nLazyLookup,
        i18n_locale_assignment::I18nLocaleAssignment,
        ignored_columns_assignment::IgnoredColumnsAssignment,
        inquiry::Inquiry,
        mailer_name::MailerName,
        match_route::MatchRoute,
        migration_class_name::MigrationClassName,
        multiple_route_paths::MultipleRoutePaths,
        negate_include::NegateInclude,
        pluck::Pluck,
        pluck_in_where::PluckInWhere,
        redundant_presence_validation_on_belongs_to::RedundantPresenceValidationOnBelongsTo,
        redundant_travel_back::RedundantTravelBack,
        render_inline::RenderInline,
        render_plain_text::RenderPlainText,
        response_parsed_body::ResponseParsedBody,
        root_join_chain::RootJoinChain,
        root_public_path::RootPublicPath,
        select_map::SelectMap,
        short_i18n::ShortI18n,
        squished_sql_heredocs::SquishedSqlHeredocs,
        strip_heredoc::StripHeredoc,
        strong_parameters_expect::StrongParametersExpect,
        three_state_boolean_column::ThreeStateBooleanColumn,
        time_zone_assignment::TimeZoneAssignment,
        to_formatted_s::ToFormattedS,
        to_s_with_argument::ToSWithArgument,
        top_level_hash_with_indifferent_access::TopLevelHashWithIndifferentAccess,
        transaction_exit_statement::TransactionExitStatement,
        unused_render_content::UnusedRenderContent,
        where_equals::WhereEquals,
        where_exists::WhereExists,
        where_missing::WhereMissing,
        where_not::WhereNot,
        where_not_with_multiple_conditions::WhereNotWithMultipleConditions,
        where_range::WhereRange,
    );
}

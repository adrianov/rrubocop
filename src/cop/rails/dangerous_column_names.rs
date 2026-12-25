//! Rails/DangerousColumnNames — avoid ActiveRecord method-clobbering columns.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct DangerousColumnNames;

const MSG: &str = "Avoid dangerous column names.";

const COLUMN_TYPE_METHOD_NAMES: &[&[u8]] = &[
    b"bigint", b"binary", b"blob", b"boolean", b"date", b"datetime", b"decimal",
    b"float", b"integer", b"numeric", b"primary_key", b"string", b"text", b"time",
];

/// Generated from `ActiveRecord::AttributeMethods.dangerous_attribute_methods`
/// on activerecord 7.1.3 (verbatim from rubocop-rails 2.32.0).
const DANGEROUS_COLUMN_NAMES: &[&[u8]] = &[
    b"__callbacks",
    b"__id__",
    b"_assign_attribute",
    b"_assign_attributes",
    b"_before_commit_callbacks",
    b"_commit_callbacks",
    b"_committed_already_called",
    b"_create_callbacks",
    b"_create_record",
    b"_delete_row",
    b"_destroy",
    b"_destroy_callbacks",
    b"_ensure_no_duplicate_errors",
    b"_find_callbacks",
    b"_find_record",
    b"_has_attribute",
    b"_initialize_callbacks",
    b"_lock_value_for_database",
    b"_merge_attributes",
    b"_primary_key_constraints_hash",
    b"_raise_readonly_record_error",
    b"_raise_record_not_destroyed",
    b"_raise_record_not_touched_error",
    b"_read_attribute",
    b"_record_changed",
    b"_reflections",
    b"_rollback_callbacks",
    b"_run_before_commit_callbacks",
    b"_run_commit_callbacks",
    b"_run_create_callbacks",
    b"_run_destroy_callbacks",
    b"_run_find_callbacks",
    b"_run_initialize_callbacks",
    b"_run_rollback_callbacks",
    b"_run_save_callbacks",
    b"_run_touch_callbacks",
    b"_run_update_callbacks",
    b"_run_validate_callbacks",
    b"_run_validation_callbacks",
    b"_save_callbacks",
    b"_touch_callbacks",
    b"_touch_row",
    b"_trigger_destroy_callback",
    b"_trigger_update_callback",
    b"_update_callbacks",
    b"_update_record",
    b"_update_row",
    b"_validate_callbacks",
    b"_validation_callbacks",
    b"_validators",
    b"_write_attribute",
    b"[]",
    b"[]=",
    b"accessed_fields",
    b"add_to_transaction",
    b"aggregate_reflections",
    b"all_timestamp_attributes_in_model",
    b"allow_destroy",
    b"apply_scoping",
    b"around_save_collection_association",
    b"assign_attributes",
    b"assign_multiparameter_attributes",
    b"assign_nested_attributes_for_collection_association",
    b"assign_nested_attributes_for_one_to_one_association",
    b"assign_nested_parameter_attributes",
    b"assign_to_or_mark_for_destruction",
    b"associated_records_to_validate_or_save",
    b"association",
    b"association_cached",
    b"association_foreign_key_changed",
    b"association_instance_get",
    b"association_instance_set",
    b"association_valid",
    b"attachment_changes",
    b"attachment_reflections",
    b"attribute",
    b"attribute_aliases",
    b"attribute_before_last_save",
    b"attribute_before_type_cast",
    b"attribute_came_from_user",
    b"attribute_change",
    b"attribute_change_to_be_saved",
    b"attribute_changed",
    b"attribute_changed_in_place",
    b"attribute_for_database",
    b"attribute_for_inspect",
    b"attribute_in_database",
    b"attribute_method",
    b"attribute_method_matchers",
    b"attribute_missing",
    b"attribute_names",
    b"attribute_names_for_partial_inserts",
    b"attribute_names_for_partial_updates",
    b"attribute_names_for_serialization",
    b"attribute_present",
    b"attribute_previous_change",
    b"attribute_previously_changed",
    b"attribute_previously_was",
    b"attribute_was",
    b"attribute_will_change",
    /* attribute= */
    b"attributes",
    b"attributes_before_type_cast",
    b"attributes_for_create",
    b"attributes_for_database",
    b"attributes_for_update",
    b"attributes_in_database",
    b"attributes_with_values",
    /* attributes= */
    b"automatic_scope_inversing",
    b"becomes",
    b"before_committed",
    b"belongs_to_touch_method",
    b"broadcast_action",
    b"broadcast_action_later",
    b"broadcast_action_later_to",
    b"broadcast_action_to",
    b"broadcast_after_to",
    b"broadcast_append",
    b"broadcast_append_later",
    b"broadcast_append_later_to",
    b"broadcast_append_to",
    b"broadcast_before_to",
    b"broadcast_prepend",
    b"broadcast_prepend_later",
    b"broadcast_prepend_later_to",
    b"broadcast_prepend_to",
    b"broadcast_remove",
    b"broadcast_remove_to",
    b"broadcast_render",
    b"broadcast_render_later",
    b"broadcast_render_later_to",
    b"broadcast_render_to",
    b"broadcast_rendering_with_defaults",
    b"broadcast_replace",
    b"broadcast_replace_later",
    b"broadcast_replace_later_to",
    b"broadcast_replace_to",
    b"broadcast_target_default",
    b"broadcast_update",
    b"broadcast_update_later",
    b"broadcast_update_later_to",
    b"broadcast_update_to",
    b"build_decrypt_attribute_assignments",
    b"build_encrypt_attribute_assignments",
    b"cache_key",
    b"cache_key_with_version",
    b"cache_timestamp_format",
    b"cache_version",
    b"cache_versioning",
    b"call_reject_if",
    b"can_use_fast_cache_version",
    b"cant_modify_encrypted_attributes_when_frozen",
    b"changed",
    b"changed_attribute_names_to_save",
    b"changed_attributes",
    b"changed_for_autosave",
    b"changes",
    b"changes_applied",
    b"changes_to_save",
    b"check_record_limit",
    b"ciphertext_for",
    b"class",
    b"clear_attribute_change",
    b"clear_attribute_changes",
    b"clear_changes_information",
    b"clear_timestamp_attributes",
    b"clear_transaction_record_state",
    b"clone",
    b"collection_cache_versioning",
    b"column_for_attribute",
    b"committed",
    b"connection_handler",
    b"create_or_update",
    b"current_time_from_proper_timezone",
    b"custom_inspect_method_defined",
    b"custom_validation_context",
    b"decrement",
    b"decrypt",
    b"decrypt_attributes",
    b"decrypt_rich_texts",
    b"default_connection_handler",
    b"default_role",
    b"default_scope_override",
    b"default_scopes",
    b"default_shard",
    b"default_validation_context",
    b"defined_enums",
    b"delete",
    b"destroy",
    b"destroy_association_async_job",
    b"destroy_associations",
    b"destroy_row",
    b"destroyed",
    b"destroyed_by_association",
    /* destroyed_by_association= */
    b"dup",
    b"each_counter_cached_associations",
    b"encode_with",
    b"encrypt",
    b"encrypt_attributes",
    b"encrypt_rich_texts",
    b"encryptable_rich_texts",
    b"encrypted_attribute",
    b"encrypted_attributes",
    /* encrypted_attributes= */
    b"ensure_proper_type",
    b"errors",
    b"execute_callstack_for_multiparameter_attributes",
    b"extract_callstack_for_multiparameter_attributes",
    b"find_parameter_position",
    b"forget_attribute_assignments",
    b"format_for_inspect",
    b"freeze",
    b"from_json",
    /* frozen? */
    b"halted_callback_hook",
    b"has_attribute",
    b"has_changes_to_save",
    b"has_defer_touch_attrs",
    b"has_destroy_flag",
    b"has_encrypted_attributes",
    b"has_encrypted_rich_texts",
    b"has_transactional_callbacks",
    b"hash",
    b"id",
    b"id_before_type_cast",
    b"id_for_database",
    b"id_in_database",
    b"id_was",
    /* id= */
    b"include_root_in_json",
    b"increment",
    b"init_internals",
    b"init_with",
    b"init_with_attributes",
    b"initialize_internals_callback",
    b"inspection_filter",
    b"invalid",
    b"lock",
    b"lock_optimistically",
    b"locking_enabled",
    b"logger",
    b"mark_for_destruction",
    b"marked_for_destruction",
    b"matched_attribute_method",
    b"max_updated_column_timestamp",
    b"missing_attribute",
    b"model_name",
    b"mutations_before_last_save",
    b"mutations_from_database",
    b"nested_attributes_options",
    b"nested_records_changed_for_autosave",
    b"new_record",
    b"no_touching",
    b"normalize_reflection_attribute",
    b"partial_inserts",
    b"partial_updates",
    b"perform_validations",
    b"persisted",
    b"pk_attribute",
    b"pluralize_table_names",
    b"populate_with_current_scope_attributes",
    b"previous_changes",
    b"previously_new_record",
    b"previously_persisted",
    b"primary_key_prefix_type",
    b"query_attribute",
    b"raise_nested_attributes_record_not_found",
    b"raise_validation_error",
    b"raw_timestamp_to_cache_version",
    b"read_attribute",
    b"read_attribute_before_type_cast",
    b"read_attribute_for_serialization",
    b"read_attribute_for_validation",
    b"read_store_attribute",
    b"readonly",
    b"record_timestamps",
    /* record_timestamps= */
    b"reject_new_record",
    b"reload",
    b"remember_transaction_record_state",
    b"respond_to_without_attributes",
    b"restore_attribute",
    b"restore_attributes",
    b"restore_transaction_record_state",
    b"rolledback",
    b"run_callbacks",
    b"run_validations",
    b"sanitize_for_mass_assignment",
    b"sanitize_forbidden_attributes",
    b"save",
    b"save_belongs_to_association",
    b"save_collection_association",
    b"save_has_one_association",
    b"saved_change_to_attribute",
    b"saved_changes",
    b"serializable_add_includes",
    b"serializable_attributes",
    b"serializable_hash",
    b"should_record_timestamps",
    b"signed_id",
    b"signed_id_verifier_secret",
    b"skip_time_zone_conversion_for_attributes",
    b"slice",
    b"store_accessor_for",
    b"store_full_class_name",
    b"store_full_sti_class",
    b"strict_loaded_associations",
    b"strict_loading",
    b"strict_loading_mode",
    b"strict_loading_n_plus_one_only",
    b"surreptitiously_touch",
    b"table_name_prefix",
    b"table_name_suffix",
    b"time_zone_aware_attributes",
    b"time_zone_aware_types",
    b"timestamp_attributes_for_create_in_model",
    b"timestamp_attributes_for_update_in_model",
    b"to_ary",
    b"to_gid",
    b"to_gid_param",
    b"to_global_id",
    b"to_key",
    b"to_model",
    b"to_partial_path",
    b"to_sgid",
    b"to_sgid_param",
    b"to_signed_global_id",
    b"toggle",
    b"touch",
    b"touch_deferred_attributes",
    b"touch_later",
    b"transaction",
    b"transaction_include_any_action",
    b"trigger_transactional_callbacks",
    b"type_cast_attribute_value",
    b"type_for_attribute",
    b"update",
    b"update_attribute",
    b"update_column",
    b"update_columns",
    b"valid",
    b"validate",
    b"validate_collection_association",
    b"validate_encryption_allowed",
    b"validate_single_association",
    b"validates_absence_of",
    b"validates_acceptance_of",
    b"validates_comparison_of",
    b"validates_confirmation_of",
    b"validates_exclusion_of",
    b"validates_format_of",
    b"validates_inclusion_of",
    b"validates_length_of",
    b"validates_numericality_of",
    b"validates_presence_of",
    b"validates_size_of",
    b"validates_with",
    b"validation_context",
    /* validation_context= */
    b"values_at",
    b"verify_readonly_attribute",
    b"will_be_destroyed",
    b"will_save_change_to_attribute",
    b"with_lock",
    b"with_transaction_returning_status",
    b"write_attribute",
    b"write_store_attribute",
];

fn literal_column_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => {
            let bytes = node_bytes(source, node);
            Some(
                String::from_utf8_lossy(bytes.strip_prefix(b":").unwrap_or(bytes))
                    .into_owned(),
            )
        }
        "string" => {
            let mut cur = node.walk();
            let content = node
                .named_children(&mut cur)
                .find(|c| c.kind() == "string_content")?;
            Some(String::from_utf8_lossy(node_bytes(source, content)).into_owned())
        }
        _ => None,
    }
}

fn column_name_node<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let Some(method) = call_method_name(source, node) else {
        return None;
    };
    let args = argument_nodes(node);
    if method == b"add_column" || method == b"rename" {
        args.get(1).copied()
    } else if method == b"rename_column" {
        args.get(2).copied()
    } else if COLUMN_TYPE_METHOD_NAMES.contains(&method) {
        args.first().copied()
    } else {
        None
    }
}

fn check_send(
    cop: &DangerousColumnNames,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(name_node) = column_name_node(source, node) else {
        return;
    };
    let Some(name) = literal_column_name(source, name_node) else {
        return;
    };
    if DANGEROUS_COLUMN_NAMES.contains(&name.as_bytes()) {
        emit_opt(
            cop,
            source,
            Some(Hit::node(name_node, MSG.to_string())),
            diagnostics,
            corrections,
        );
    }
}

impl Cop for DangerousColumnNames {
    fn name(&self) -> &'static str {
        "Rails/DangerousColumnNames"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["db/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[
            b"add_column",
            b"rename",
            b"rename_column",
            b"bigint",
            b"binary",
            b"blob",
            b"boolean",
            b"date",
            b"datetime",
            b"decimal",
            b"float",
            b"integer",
            b"numeric",
            b"primary_key",
            b"string",
            b"text",
            b"time",
        ]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_send(
            self,
            source,
            node,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DangerousColumnNames, "cops/rails/dangerous_column_names");
}

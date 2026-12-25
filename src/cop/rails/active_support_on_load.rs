//! Rails/ActiveSupportOnLoad — patch Rails classes via `ActiveSupport.on_load`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ActiveSupportOnLoad;

const RESTRICT: &[&[u8]] = &[b"prepend", b"include", b"extend"];

const LOAD_HOOKS: &[(&str, &str)] = &[
    ("ActionCable", "action_cable"),
    ("ActionCable::Channel::Base", "action_cable_channel"),
    ("ActionCable::Connection::Base", "action_cable_connection"),
    (
        "ActionCable::Connection::TestCase",
        "action_cable_connection_test_case",
    ),
    ("ActionController::API", "action_controller"),
    ("ActionController::Base", "action_controller"),
    ("ActionController::TestCase", "action_controller_test_case"),
    (
        "ActionDispatch::IntegrationTest",
        "action_dispatch_integration_test",
    ),
    ("ActionDispatch::Request", "action_dispatch_request"),
    ("ActionDispatch::Response", "action_dispatch_response"),
    (
        "ActionDispatch::SystemTestCase",
        "action_dispatch_system_test_case",
    ),
    ("ActionMailbox::Base", "action_mailbox"),
    ("ActionMailbox::InboundEmail", "action_mailbox_inbound_email"),
    ("ActionMailbox::Record", "action_mailbox_record"),
    ("ActionMailbox::TestCase", "action_mailbox_test_case"),
    ("ActionMailer::Base", "action_mailer"),
    ("ActionMailer::TestCase", "action_mailer_test_case"),
    ("ActionText::Content", "action_text_content"),
    ("ActionText::Record", "action_text_record"),
    ("ActionText::RichText", "action_text_rich_text"),
    ("ActionView::Base", "action_view"),
    ("ActionView::TestCase", "action_view_test_case"),
    ("ActiveJob::Base", "active_job"),
    ("ActiveJob::TestCase", "active_job_test_case"),
    ("ActiveRecord::Base", "active_record"),
    ("ActiveStorage::Attachment", "active_storage_attachment"),
    ("ActiveStorage::Blob", "active_storage_blob"),
    ("ActiveStorage::Record", "active_storage_record"),
    ("ActiveStorage::VariantRecord", "active_storage_variant_record"),
    ("ActiveSupport::TestCase", "active_support_test_case"),
    (
        "ActiveRecord::ConnectionAdapters::SQLite3Adapter",
        "active_record_sqlite3adapter",
    ),
    ("ActiveRecord::TestFixtures", "active_record_fixtures"),
    ("ActiveModel::Model", "active_model"),
    ("ActionText::EncryptedRichText", "action_text_encrypted_rich_text"),
    (
        "ActiveRecord::ConnectionAdapters::PostgreSQLAdapter",
        "active_record_postgresqladapter",
    ),
    (
        "ActiveRecord::ConnectionAdapters::Mysql2Adapter",
        "active_record_mysql2adapter",
    ),
    (
        "ActiveRecord::ConnectionAdapters::TrilogyAdapter",
        "active_record_trilogyadapter",
    ),
];

fn hook_for_const(source: &SourceFile, receiver: Node<'_>) -> Option<&'static str> {
    let text = node_text(source, receiver);
    let trimmed = text.trim_start_matches("::");
    LOAD_HOOKS
        .iter()
        .find(|(path, _)| *path == trimmed)
        .map(|(_, hook)| *hook)
}

fn check_send(
    cop: &ActiveSupportOnLoad,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(method) = call_method_name(source, node) else {
        return;
    };
    if !RESTRICT.contains(&method) {
        return;
    }
    let args = argument_nodes(node);
    let Some(receiver) = node.child_by_field_name("receiver") else {
        return;
    };
    let Some(first_arg) = args.first() else {
        return;
    };
    let Some(hook) = hook_for_const(source, receiver) else {
        return;
    };
    let preferred = format!(
        "ActiveSupport.on_load(:{}) {{ {} {} }}",
        hook,
        String::from_utf8_lossy(method),
        node_text(source, *first_arg),
    );
    let msg = format!(
        "Use `{preferred}` instead of `{}`.",
        node_text(source, node)
    );
    emit_opt(
        cop,
        source,
        Some(
            Hit::node(node, msg)
                .edit(node.start_byte(), node.end_byte(), preferred),
        ),
        diagnostics,
        corrections,
    );
}

impl Cop for ActiveSupportOnLoad {
    fn name(&self) -> &'static str {
        "Rails/ActiveSupportOnLoad"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        RESTRICT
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
    crate::cop_fixture_tests!(ActiveSupportOnLoad, "cops/rails/active_support_on_load");
}

//! Metadata fingerprint strings for duplicate detection.

use tree_sitter::Node;

use crate::cop::rspec::metadata_args;
use crate::parse::source::SourceFile;

use super::dupes::metadata_symbols_key;

pub fn from_call(source: &SourceFile, call: Node<'_>) -> String {
    metadata_args::from_call(source, call)
        .map(|m| metadata_symbols_key(source, &m.symbols))
        .unwrap_or_default()
}
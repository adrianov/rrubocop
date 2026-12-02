//! Detect File/Dir/… calls whose path arg is `Rails.root` / `.join`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes,
};
use crate::parse::source::SourceFile;

const DIR_GLOB: &[&[u8]] = &[b"[]", b"glob"];
const DIR_NON_GLOB: &[&[u8]] = &[
    b"children",
    b"delete",
    b"each_child",
    b"empty?",
    b"entries",
    b"exist?",
    b"mkdir",
    b"open",
    b"rmdir",
    b"unlink",
];
const FILE_METHODS: &[&[u8]] = &[
    b"atime",
    b"basename",
    b"binread",
    b"binwrite",
    b"birthtime",
    b"blockdev?",
    b"chardev?",
    b"chmod",
    b"chown",
    b"ctime",
    b"delete",
    b"directory?",
    b"dirname",
    b"empty?",
    b"executable?",
    b"executable_real?",
    b"exist?",
    b"expand_path",
    b"extname",
    b"file?",
    b"fnmatch",
    b"fnmatch?",
    b"ftype",
    b"grpowned?",
    b"join",
    b"lchmod",
    b"lchown",
    b"lstat",
    b"mtime",
    b"open",
    b"owned?",
    b"pipe?",
    b"read",
    b"readable?",
    b"readable_real?",
    b"readlines",
    b"readlink",
    b"realdirpath",
    b"realpath",
    b"rename",
    b"setgid?",
    b"setuid?",
    b"size",
    b"size?",
    b"socket?",
    b"split",
    b"stat",
    b"sticky?",
    b"symlink?",
    b"sysopen",
    b"truncate",
    b"unlink",
    b"utime",
    b"world_readable?",
    b"world_writable?",
    b"writable?",
    b"writable_real?",
    b"write",
    b"zero?",
];
const FILE_TEST: &[&[u8]] = &[
    b"blockdev?",
    b"chardev?",
    b"directory?",
    b"empty?",
    b"executable?",
    b"executable_real?",
    b"exist?",
    b"file?",
    b"grpowned?",
    b"owned?",
    b"pipe?",
    b"readable?",
    b"readable_real?",
    b"setgid?",
    b"setuid?",
    b"size",
    b"size?",
    b"socket?",
    b"sticky?",
    b"symlink?",
    b"world_readable?",
    b"world_writable?",
    b"writable?",
    b"writable_real?",
    b"zero?",
];
const FILE_UTILS: &[&[u8]] = &[b"chmod", b"chown", b"mkdir", b"mkpath", b"rmdir", b"rmtree"];

fn has_method(set: &[&[u8]], name: &[u8]) -> bool {
    set.iter().any(|&m| m == name)
}

/// Bare `File` / cbase `::File` only — not `Foo::File` (RuboCop `receiver.cbase_type?`).
fn top_level_const<'a>(source: &'a SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    let const_node = match node.kind() {
        "constant" => node,
        "scope_resolution" if node.child_by_field_name("scope").is_none() => {
            match node.child_by_field_name("name") {
                Some(n) => n,
                None => return false,
            }
        }
        _ => return false,
    };
    node_bytes(source, const_node) == name
}

fn const_recv<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let recv = call_receiver(node)?;
    ["Dir", "File", "IO", "FileTest", "FileUtils"]
        .into_iter()
        .map(|n| n.as_bytes())
        .find(|&n| top_level_const(source, recv, n))
}

pub(super) fn dir_elem_recv(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "element_reference"
        && node
            .named_child(0)
            .is_some_and(|c| top_level_const(source, c, b"Dir"))
}

fn rails_root_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !matches!(node.kind(), "call" | "command") {
        return None;
    }
    let recv = call_receiver(node)?;
    if !top_level_const(source, recv, b"Rails") {
        return None;
    }
    let meth = call_method_name(source, node)?;
    (meth == b"root" || meth == b"public_path").then_some(node)
}

pub(super) fn rails_root_pathname<'a>(
    source: &SourceFile,
    path: Node<'a>,
) -> Option<Node<'a>> {
    if let Some(root) = rails_root_call(source, path) {
        return Some(root);
    }
    if !matches!(path.kind(), "call" | "command") || call_method_name(source, path) != Some(b"join")
    {
        return None;
    }
    rails_root_call(source, call_receiver(path)?)
}

pub(super) fn open_chained(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"open")
        && node.parent().is_some_and(|p| {
            matches!(p.kind(), "call" | "command" | "command_call")
                && call_receiver(p).is_some_and(|r| r.id() == node.id())
        })
}

fn dir_method_ok(name: &[u8], ruby: f64) -> bool {
    has_method(DIR_NON_GLOB, name) || (ruby >= 2.5 && has_method(DIR_GLOB, name))
}

fn method_allowed(recv: &[u8], method: &[u8], ruby: f64) -> bool {
    match recv {
        b"Dir" => dir_method_ok(method, ruby),
        b"File" | b"IO" => has_method(FILE_METHODS, method),
        b"FileTest" => has_method(FILE_TEST, method),
        b"FileUtils" => has_method(FILE_UTILS, method),
        _ => false,
    }
}

pub(super) fn pathname_method<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    ruby: f64,
) -> Option<(&'a [u8], Node<'a>, Vec<Node<'a>>)> {
    if dir_elem_recv(source, node) {
        return Some((b"[]", node.named_child(1)?, Vec::new()));
    }
    let recv = const_recv(source, node)?;
    let method = call_method_name(source, node)?;
    let mut args = argument_nodes(node);
    if args.is_empty() || !method_allowed(recv, method, ruby) {
        return None;
    }
    Some((method, args.remove(0), args))
}

pub(super) fn is_dir_glob(source: &SourceFile, node: Node<'_>) -> bool {
    dir_elem_recv(source, node)
        || (const_recv(source, node) == Some(b"Dir")
            && call_method_name(source, node).is_some_and(|m| has_method(DIR_GLOB, m)))
}

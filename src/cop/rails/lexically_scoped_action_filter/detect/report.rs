//! Message formatting for missing action filter methods.

pub(super) fn missing_msg(missing: &[String], is_module: bool) -> String {
    let type_name = if is_module { "module" } else { "class" };
    if missing.len() == 1 {
        format!("`{}` is not explicitly defined on the {type_name}.", missing[0])
    } else {
        format!(
            "`{}` are not explicitly defined on the {type_name}.",
            missing.join("`, `")
        )
    }
}

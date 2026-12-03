//! Build `delegate` replacement lines.

fn to_sym(to: &str) -> String {
    if to.starts_with('@') || to.contains('.') || to == "self" {
        format!(":{to}")
    } else {
        format!(":{to}")
    }
}

pub(super) fn delegate_line(method: &str, to: &str, prefix: bool) -> String {
    let to_sym = to_sym(to);
    if prefix {
        format!("delegate :{method}, to: {to_sym}, prefix: true")
    } else {
        format!("delegate :{method}, to: {to_sym}")
    }
}

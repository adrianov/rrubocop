//! Edit-distance suggestions for unknown env names.

fn step(prev: &[usize], j: usize, same: bool, left: usize) -> usize {
    let sub = prev[j] + usize::from(!same);
    (prev[j + 1] + 1).min(left + 1).min(sub)
}

fn fill_row(prev: &[usize], cur: &mut [usize], ac: char, b: &[char]) {
    for (j, &bc) in b.iter().enumerate() {
        cur[j + 1] = step(prev, j, ac == bc, cur[j]);
    }
}

pub(super) fn edit_dist(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, &ac) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        fill_row(&prev, &mut cur, ac, &b);
        prev = cur;
    }
    prev[b.len()]
}

fn similar(name: &str, envs: &[String]) -> Option<String> {
    let mut best: Vec<&str> = Vec::new();
    for e in envs {
        if (e.len() as isize - name.len() as isize).abs() > 2 {
            continue;
        }
        if edit_dist(name, e) <= 2 {
            best.push(e);
        }
    }
    (!best.is_empty()).then(|| best.join(", "))
}

pub(super) fn message(name: &str, envs: &[String]) -> String {
    let name = name.trim_end_matches('?');
    if let Some(sim) = similar(name, envs) {
        format!("Unknown environment `{name}`. Did you mean `{sim}`?")
    } else {
        format!("Unknown environment `{name}`.")
    }
}

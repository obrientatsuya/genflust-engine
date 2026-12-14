//! "Did you mean" determinístico para entidades, assets, funções, eventos e
//! presets (§4.13/ENG-04-02-S04): distância de Levenshtein limitada.

pub fn closest<'a>(input: &str, candidates: &[&'a str]) -> Option<&'a str> {
    let max = if input.chars().count() <= 4 { 1 } else { 2 };
    candidates
        .iter()
        .map(|candidate| (*candidate, distance(input, candidate)))
        .filter(|(_, dist)| *dist <= max)
        .min_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)))
        .map(|(name, _)| name)
}

pub fn suggestion(input: &str, candidates: &[&str]) -> String {
    match closest(input, candidates) {
        Some(name) => format!("você quis dizer '{name}'?"),
        None => String::new(),
    }
}

pub fn suggestion_owned(input: &str, candidates: &[String]) -> String {
    let refs: Vec<&str> = candidates.iter().map(String::as_str).collect();
    suggestion(input, &refs)
}

fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_nearest_name() {
        let list = ["player", "enemy_1", "enemy_2"];
        assert_eq!(closest("playr", &list), Some("player"));
        assert_eq!(closest("enemy1", &list), Some("enemy_1"));
        assert_eq!(closest("zzzzzz", &list), None);
    }
}

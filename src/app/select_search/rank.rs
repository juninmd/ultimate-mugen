use crate::data::search_text;

#[derive(Clone, Copy)]
pub(crate) struct Entry<'a> {
    pub name: &'a str,
    pub id: &'a str,
    pub author: &'a str,
    pub series: &'a str,
}

pub(crate) fn matches(e: Entry, q: &str, also: impl Fn(&str) -> bool) -> bool {
    search_text::matches(
        &[e.name, search_text::own_id(e.id), e.author, e.series],
        q,
        also,
    )
}

fn other_rank(fields: &[&str], q: &str) -> u8 {
    let q = search_text::fold(q);
    let q = q.trim();
    let folded: Vec<String> = fields
        .iter()
        .map(|field| search_text::fold(field))
        .collect();
    if folded.iter().any(|field| field.starts_with(q)) {
        3
    } else if folded
        .iter()
        .any(|field| field.split_whitespace().any(|word| word.starts_with(q)))
    {
        4
    } else if folded.iter().any(|field| field.contains(q)) {
        5
    } else {
        6
    }
}

pub(crate) fn rank_key(e: Entry, q: &str) -> u8 {
    match search_text::rank(e.name, q) {
        search_text::Rank::NameStart => 0,
        search_text::Rank::WordStart => 1,
        search_text::Rank::InName => 2,
        search_text::Rank::Elsewhere => {
            other_rank(&[search_text::own_id(e.id), e.author, e.series], q)
        }
    }
}

pub(crate) fn ranked_hits<'a>(
    count: usize,
    q: &str,
    entry: impl Fn(usize) -> Entry<'a>,
    category_ok: impl Fn(usize) -> bool,
    profile_ok: impl Fn(usize, &str) -> bool,
) -> Vec<usize> {
    let q = q.trim();
    let mut hits: Vec<usize> = (0..count)
        .filter(|&i| category_ok(i))
        .filter(|&i| q.is_empty() || matches(entry(i), q, |word| profile_ok(i, word)))
        .collect();
    if !q.is_empty() {
        hits.sort_by_cached_key(|&i| rank_key(entry(i), q));
    }
    hits
}

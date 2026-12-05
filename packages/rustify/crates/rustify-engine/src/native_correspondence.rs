
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
    pub identity: String,
    pub architecture: Option<String>,
    pub range_lengths: Option<Vec<usize>>,
    pub observed: Option<Vec<Vec<u8>>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Matched,
    OnlyLeft,
    OnlyRight,
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Relation {
    pub state: State,
    pub left: Vec<String>,
    pub right: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchError {
    EmptyIdentity,
    DuplicateIdentity,
    InvalidBody,
}

type BodyKey<'a> = (&'a str, &'a [usize], &'a [Vec<u8>]);

fn key(body: &Body) -> Result<Option<BodyKey<'_>>, MatchError> {
    let (Some(arch), Some(lengths), Some(chunks)) =
        (&body.architecture, &body.range_lengths, &body.observed)
    else {
        return Ok(None);
    };
    if arch.is_empty() || lengths.is_empty() || lengths.contains(&0) {
        return Err(MatchError::InvalidBody);
    }
    if !lengths.iter().copied().eq(chunks.iter().map(Vec::len)) {
        return Ok(None);
    }
    Ok(Some((arch, lengths, chunks)))
}

fn one_sided(side: usize, identity: String) -> Relation {
    if side == 0 {
        Relation {
            state: State::OnlyLeft,
            left: vec![identity],
            right: vec![],
        }
    } else {
        Relation {
            state: State::OnlyRight,
            left: vec![],
            right: vec![identity],
        }
    }
}

pub fn match_bodies(left: &[Body], right: &[Body]) -> Result<Vec<Relation>, MatchError> {
    let mut buckets: BTreeMap<BodyKey<'_>, [Vec<String>; 2]> = BTreeMap::new();
    let mut result = Vec::new();
    for (side, rows) in [left, right].into_iter().enumerate() {
        let mut seen = BTreeSet::new();
        for body in rows {
            if body.identity.is_empty() {
                return Err(MatchError::EmptyIdentity);
            }
            if !seen.insert(&body.identity) {
                return Err(MatchError::DuplicateIdentity);
            }
            if let Some(key) = key(body)? {
                buckets.entry(key).or_default()[side].push(body.identity.clone());
            } else {
                result.push(one_sided(side, body.identity.clone()));
            }
        }
    }
    for [mut left, mut right] in buckets.into_values() {
        if left.is_empty() || right.is_empty() {
            result.extend(left.into_iter().map(|id| one_sided(0, id)));
            result.extend(right.into_iter().map(|id| one_sided(1, id)));
        } else {
            let state = if left.len() == 1 && right.len() == 1 {
                State::Matched
            } else {
                State::Unresolved
            };
            left.sort();
            right.sort();
            result.push(Relation { state, left, right });
        }
    }
    result.sort();
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(id: &str, bytes: &[u8]) -> Body {
        Body {
            identity: id.into(),
            architecture: Some("x86_64".into()),
            range_lengths: Some(vec![bytes.len()]),
            observed: Some(vec![bytes.to_vec()]),
        }
    }

    #[test]
    fn unique_and_repeated_bodies() {
        let left = [body("old", b"abc"), body("a", b"x"), body("b", b"x")];
        let right = [body("new", b"abc"), body("c", b"x"), body("d", b"x")];
        let rows = match_bodies(&left, &right).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].state, State::Matched);
        assert_eq!(rows[0].left, ["old"]);
        assert_eq!(rows[0].right, ["new"]);
        assert_eq!(rows[1].state, State::Unresolved);
        assert_eq!(rows[1].left, ["a", "b"]);
        assert_eq!(rows[1].right, ["c", "d"]);
        let mut reversed = left.clone();
        reversed.reverse();
        assert_eq!(match_bodies(&reversed, &right).unwrap(), rows);
    }

    #[test]
    fn incomplete_architecture_range_and_changed_bytes_stay_unpaired() {
        let left = [body("a", b"abc")];
        let mut variants = vec![body("b", b"abd"), body("b", b"abc")];
        variants[1].architecture = None;
        let mut partial = body("b", b"ab");
        partial.range_lengths = Some(vec![3]);
        variants.push(partial);
        let mut other_arch = body("b", b"abc");
        other_arch.architecture = Some("aarch64".into());
        variants.push(other_arch);
        let mut split = body("b", b"abc");
        split.range_lengths = Some(vec![1, 2]);
        split.observed = Some(vec![b"a".to_vec(), b"bc".to_vec()]);
        variants.push(split);
        for right in variants {
            let rows = match_bodies(&left, &[right]).unwrap();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].state, State::OnlyLeft);
            assert_eq!(rows[1].state, State::OnlyRight);
        }
    }

    #[test]
    fn invalid_or_duplicate_identity_is_refused() {
        let left = [body("a", b"a"), body("a", b"b")];
        assert_eq!(match_bodies(&left, &[]), Err(MatchError::DuplicateIdentity));
        assert_eq!(
            match_bodies(&[body("", b"a")], &[]),
            Err(MatchError::EmptyIdentity)
        );
        assert_eq!(
            match_bodies(&[body("a", b"")], &[]),
            Err(MatchError::InvalidBody)
        );
    }
}

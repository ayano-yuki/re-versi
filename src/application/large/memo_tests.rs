use super::memo::Memo;

#[test]
fn hash_collisions_never_prune_different_positions() {
    let mut memo = Memo::new(2, 8);
    memo.record(7, &[10, 20], 2, true);
    assert_eq!(memo.lookup(7, &[10, 20], 2), Some(true));
    assert_eq!(memo.lookup(7, &[10, 20], 3), None);
    assert_eq!(memo.lookup(7, &[20, 10], 1), None);
    memo.record(7, &[20, 10], 100, false);
    assert_eq!(memo.lookup(7, &[20, 10], 1), None);
    memo.record(7, &[10, 20], 2, false);
    assert_eq!(memo.lookup(7, &[10, 20], 1000), Some(false));
}

#[test]
fn cache_capacity_is_bounded() {
    let mut memo = Memo::new(1, 2);
    for key in 0..3 {
        memo.record(key, &[key], 0, false);
    }
    assert_eq!(memo.lookup(0, &[0], 0), Some(false));
    assert_eq!(memo.lookup(1, &[1], 0), Some(false));
    assert_eq!(memo.lookup(2, &[2], 0), None);
}

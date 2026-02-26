#[test]
fn test_store_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let store = pearity_core::LocalStore::new(dir.path());
    let data = b"hello world";
    let hash = pearity_core::Store::put(&store, data).unwrap();
    let retrieved = pearity_core::Store::get(&store, &hash).unwrap().unwrap();
    assert_eq!(data.as_slice(), retrieved.as_slice());
    // Dedup: putting same data returns same hash
    let hash2 = pearity_core::Store::put(&store, data).unwrap();
    assert_eq!(hash, hash2);
}

#[test]
fn test_ref_store() {
    let dir = tempfile::tempdir().unwrap();
    let refs = pearity_core::RefStore::new(dir.path());
    let fake_id = pearity_core::ContentHash("abc123".repeat(5) + "ab");
    refs.set_branch("main", &fake_id).unwrap();
    let got = refs.get_branch("main").unwrap().unwrap();
    assert_eq!(fake_id, got);
}

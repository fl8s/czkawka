use std::fs;

use filetime::set_file_times;
use tempfile::tempdir;

use super::core::{PhotoEntry, PhotoManager};

#[test]
fn test_move_unique_files_to_collection() {
    let dir = tempdir().unwrap();
    let src_dir = dir.path().join("src");
    let dest_dir = dir.path().join("dest");
    fs::create_dir_all(&src_dir).unwrap();

    let file1 = src_dir.join("photo1.jpg");
    fs::write(&file1, "dummy data 1").unwrap();
    let file1_time = 1609459200; // 2021-01-01 00:00:00 UTC
    set_file_times(&file1, filetime::FileTime::from_unix_time(file1_time, 0), filetime::FileTime::from_unix_time(file1_time, 0)).unwrap();

    let mut manager = PhotoManager::new();
    manager.photos_grouped.push(vec![PhotoEntry {
        path: file1.clone(),
        size: 12,
        modified_date: file1_time as u64,
        hash: "hash1".to_string(),
    }]);

    manager.move_unique_files_to_collection(&dest_dir);

    let dest_file1 = dest_dir.join("2021/01/01/photo1.jpg");
    assert!(dest_file1.exists());
    assert!(!file1.exists());
}

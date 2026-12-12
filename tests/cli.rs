use assert_cmd::Command;
use predicates::prelude::*;
use std::io;
use std::env;
use std::path::{Path, PathBuf};

mod shared;
use shared::{TestSetup, compute_hash, create_simple_test_setup, create_test_setup_no_destination, create_test_setup_no_source, remove_dirs, validate_setup};

fn fresh_sibling(base: &Path, suffix: &str) -> PathBuf {
    let parent = base.parent().unwrap();
    let name = base.file_name().unwrap().to_string_lossy();
    let mut candidate = parent.join(format!("{}{}", name, suffix));
    let mut post_num = 1;
    while candidate.exists() {
        candidate = parent.join(format!("{}{}_{}", name, suffix, post_num));
        post_num += 1;
    }
    return candidate;
}

#[test]
fn test_move_except_single_file() {
    println!("Testing test_move_except_single_file");
    let setup : io::Result<TestSetup> = create_simple_test_setup(vec!["file1"]);
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), files} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());
    //assert!(env::current_dir().unwrap() == *source_dir, "{} , {}", env::current_dir().unwrap().display(), source_dir.display());
 
    let mut cmd  = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("file1")
        .arg(&dest_dir);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains(format!("{} Already Present!", dest_dir.display())));

    //file1 was moved from source to dest
    let file_moved = dest_dir.join("file1");
    assert!(file_moved.exists());

    let orig_hash: &String = &files[0].1;
    let current_hash: &String = &compute_hash(file_moved).unwrap();
    assert_eq!(orig_hash, current_hash);

    remove_dirs(&[source_dir, dest_dir]);
}

#[test]
fn test_multiple_files() {
    println!("Testing test_multiple_files");
    let setup : io::Result<TestSetup> = create_simple_test_setup(vec!["file1", "file2", "file3"]);
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), files} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());
    //assert!(env::current_dir().unwrap() == *source_dir, "{} , {}", env::current_dir().unwrap().display(), source_dir.display());

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));

    cmd.current_dir(&source_dir)
        .arg("file1")
        .arg("file2")
        .arg("file3")
        .arg(&dest_dir);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains(format!("{} Already Present!", dest_dir.display())));

    for (original_path, original_hash) in &files {
        let file_name = original_path.file_name().unwrap();
        let moved_path = dest_dir.join(file_name);
        
        assert!(moved_path.exists(), "File {} should exist in destination", file_name.to_string_lossy());
        assert!(!original_path.exists(), "File {} should not exist in source", file_name.to_string_lossy());

        let current_hash = compute_hash(&moved_path).expect("Failed to compute hash of moved file");
        assert_eq!(original_hash, &current_hash, "Hash mismatch for file {}", file_name.to_string_lossy());
    }

    remove_dirs(&[source_dir, dest_dir]);
}

#[test]
fn test_glob_patterns() {
    println!("Testing test_glob_patterns");
    let setup : io::Result<TestSetup> = create_simple_test_setup(vec!["file1", "file2", "file3"]);
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), files} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());
    //assert!(env::current_dir().unwrap() == *source_dir, "{} , {}", env::current_dir().unwrap().display(), source_dir.display());

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("file*")
        .arg(&dest_dir);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains(format!("{} Already Present!", dest_dir.display())));

    for (original_path, original_hash) in &files {
        let file_name = original_path.file_name().unwrap();
        let moved_path = dest_dir.join(file_name);
        
        assert!(moved_path.exists(), "File {} should exist in destination", file_name.to_string_lossy());
        assert!(!original_path.exists(), "File {} should not exist in source", file_name.to_string_lossy());

        let current_hash = compute_hash(&moved_path).expect("Failed to compute hash of moved file");
        assert_eq!(original_hash, &current_hash, "Hash mismatch for file {}", file_name.to_string_lossy());
    }

    remove_dirs(&[source_dir, dest_dir]);
}

#[test]
fn test_exclusions() {
    println!("Testing test_exclusions");
    let file_names = vec![
        "file1", 
        "file2", 
        "file3", 
        "file4.txt", 
        "file5.txt", 
        "file6.txt"
    ];
    let setup : io::Result<TestSetup> = create_simple_test_setup(file_names.clone());
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), files} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());
    //assert!(env::current_dir().unwrap() == *source_dir, "{} , {}", env::current_dir().unwrap().display(), source_dir.display());

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("file*")
        .arg(&dest_dir)
        .arg("-e")
        .arg("*.txt");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains(format!("{} Already Present!", dest_dir.display())));

    // Check that non-txt files were moved
    for i in 0..3 {
        let file_name = file_names[i];
        let moved_path = dest_dir.join(file_name);
        let source_path = source_dir.join(file_name);

        assert!(moved_path.exists(), "File {} should have been moved to destination", file_name);
        assert!(!source_path.exists(), "File {} should no longer exist in source", file_name);

        let orig_hash = &files[i].1;
        let current_hash = compute_hash(&moved_path).unwrap();
        assert_eq!(orig_hash, &current_hash, "Hash mismatch for moved file {}", file_name);
    }

    // Check that .txt files were NOT moved
    for i in 3..6 {
        let file_name = file_names[i];
        let moved_path = dest_dir.join(file_name);
        let source_path = source_dir.join(file_name);

        assert!(!moved_path.exists(), "File {} should NOT have been moved to destination", file_name);
        assert!(source_path.exists(), "File {} should still exist in source", file_name);

        let orig_hash = &files[i].1;
        let current_hash = compute_hash(&source_path).unwrap();
        assert_eq!(orig_hash, &current_hash, "Hash mismatch for excluded file {}", file_name);
    }

    remove_dirs(&[source_dir, dest_dir]);
}

#[test]
fn test_new_directory_creation() {
    println!("Testing test_new_directory_creation");
    let setup : io::Result<TestSetup> = create_simple_test_setup(vec!["file1"]);
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), files} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());
    //assert!(env::current_dir().unwrap() == *source_dir, "{} , {}", env::current_dir().unwrap().display(), source_dir.display());
    
    // Create a new destination path by suffixing the existing one, ensuring it doesn't exist
    let mut new_dest_dir = dest_dir.clone();
    new_dest_dir.set_file_name(format!("{}_new", dest_dir.file_name().unwrap().to_str().unwrap()));
    
    let mut post_num = 1;
    while new_dest_dir.exists() && post_num < 100 {
        new_dest_dir.set_file_name(format!("{}_new_{}", dest_dir.file_name().unwrap().to_str().unwrap(), post_num));
        post_num += 1;
    }

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("file1")
        .arg(&new_dest_dir);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains(format!("{} Created!", new_dest_dir.display())));

    assert!(new_dest_dir.exists(), "New destination directory should have been created");

    // Verify file1 was moved from source to the new destination
    let file_moved = new_dest_dir.join("file1");
    assert!(file_moved.exists(), "File should exist in the new destination");
    assert!(!source_dir.join("file1").exists(), "File should no longer exist in source");

    let orig_hash: &String = &files[0].1;
    let current_hash: &String = &compute_hash(file_moved).unwrap();
    assert_eq!(orig_hash, current_hash);

    remove_dirs(&[source_dir, dest_dir, new_dest_dir]);
}

#[test]
fn test_copy_only() {
    println!("Testing test_copy_only with specific globs and exclusions");
    let file_names = vec![
        "a.txt", 
        "b.txt", 
        "c.rs", 
        "d.rs", 
        "e.md"
    ];
    let setup : io::Result<TestSetup> = create_simple_test_setup(file_names.clone());
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), files} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());
    //assert!(env::current_dir().unwrap() == *source_dir, "{} , {}", env::current_dir().unwrap().display(), source_dir.display());
    
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("-c")       // Copy mode
        .arg("*.txt")    // Match txt files
        .arg("*.rs")     // Match rs files
        .arg(&dest_dir)  // Destination
        .arg("-e")       // Exclude flag
        .arg("b.txt");   // Exclude specific file

    cmd.assert()
        .success()
        .stdout(predicate::str::contains(format!("{} Already Present!", dest_dir.display())));

    // Helper to check if file exists in dir
    let check_exists = |dir: &std::path::PathBuf, file: &str| dir.join(file).exists();

    // 1. Files that should be COPIED
    let copied_files = vec!["a.txt", "c.rs", "d.rs"];
    for name in &copied_files {
        assert!(check_exists(&dest_dir, name), "File {} should be in destination", name);
        assert!(check_exists(&source_dir, name), "File {} should still be in source", name);
        
        // Check hash
        let src_hash = &files.iter().find(|(p, _)| p.file_name().unwrap() == *name).unwrap().1;
        let dest_path = dest_dir.join(name);
        let dest_hash = compute_hash(&dest_path).unwrap();
        assert_eq!(src_hash, &dest_hash, "Hash mismatch for {}", name);
    }

    // 2. Files that should NOT be copied (Excluded or didn't match)
    let not_copied_files = vec!["b.txt", "e.md"];
    for name in &not_copied_files {
        assert!(!check_exists(&dest_dir, name), "File {} should NOT be in destination", name);
        assert!(check_exists(&source_dir, name), "File {} should still be in source", name);
    }

    remove_dirs(&[source_dir, dest_dir]);
}

#[test]
fn test_verbose_mode() {
    println!("Testing test_verbose_mode");
    let file_names = vec![
        "a.txt", 
        "b.txt", 
        "c.rs", 
        "d.rs", 
        "e.md"
    ];
    let setup : io::Result<TestSetup> = create_simple_test_setup(file_names.clone());
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), ..} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());
    //assert!(env::current_dir().unwrap() == *source_dir, "{} , {}", env::current_dir().unwrap().display(), source_dir.display());
    
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("-c")       // Copy mode
        .arg("-v")       // Verbose mode
        .arg("*.txt")    // Match txt files
        .arg("*.rs")     // Match rs files
        .arg(&dest_dir)  // Destination
        .arg("-e")       // Exclude flag
        .arg("b.txt");   // Exclude specific file

    let output = cmd.output().expect("Failed to execute command");
    assert!(output.status.success());

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    //println!("Stdout: {}", stdout_str);

    assert!(stdout_str.contains(&format!("{} Already Present!", dest_dir.display())));

    let copied_files = vec!["a.txt", "c.rs", "d.rs"];
    let not_copied_files = vec!["b.txt", "e.md"];

    // 1. Files that should be COPIED and LOGGED
    for name in &copied_files {
        let source_path = source_dir.join(name);
        let dest_path = dest_dir.join(name);
        
        // "Copied file <source> -> <dest>"
        // Note: The format string is constructed to match the `logging.rs` output
        let expected_log = format!("Copied file {} -> {}", source_path.display(), dest_path.display());
        
        assert!(stdout_str.contains(&expected_log), "Stdout should contain log: {}", expected_log);
        assert!(dest_path.exists(), "File {} should exist in destination", name);
    }

    // 2. Files that should NOT be copied (Excluded or didn't match)
    for name in &not_copied_files {
        let source_path = source_dir.join(name);
        let dest_path = dest_dir.join(name);
        
        let log = format!("Copied file {} -> {}", source_path.display(), dest_path.display());
        assert!(!stdout_str.contains(&log), "Stdout should NOT contain log: {}", log);
        assert!(!dest_path.exists(), "File {} should NOT exist in destination", name);
    }

    remove_dirs(&[source_dir, dest_dir]);
}

#[test]
fn test_no_source_path() {
    println!("Testing test_no_source_path");
    let input_files = vec!["aaa.txt", "aab.txt", "aac.txt"];
    let setup: io::Result<TestSetup> = create_test_setup_no_source("no_source_dest".to_string(), input_files.clone());
    validate_setup(&setup);

    let TestSetup { source_dir, dest_dir: Some(dest_dir), files } = setup.unwrap() else {
        panic!("Expected a destination directory");
    };
    assert!(source_dir.is_none(), "No source directory should have been created");
    assert!(files.is_empty(), "Input files should have no effect without a source directory");

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&dest_dir)
        .arg("does_not_exist_*")
        .arg(&dest_dir);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("There are no files to move check the input parameters"));

    assert!(dest_dir.exists(), "Destination should still exist");
    assert_eq!(std::fs::read_dir(&dest_dir).unwrap().count(), 0, "Destination should remain empty");

    remove_dirs(&[dest_dir]);
}

#[test]
fn test_no_destination_path() {
    println!("Testing test_no_destination_path");
    let input_files = vec!["aaa.txt", "aab.txt", "aac.txt"];
    let setup: io::Result<TestSetup> = create_test_setup_no_destination("no_dest_source".to_string(), input_files.clone());
    validate_setup(&setup);

    let TestSetup { source_dir: Some(source_dir), dest_dir, files } = setup.unwrap() else {
        panic!("Expected a source directory");
    };
    assert!(dest_dir.is_none(), "No destination directory should have been created");
    assert_eq!(files.len(), input_files.len());

    let new_dest = fresh_sibling(&source_dir, "_out");
    assert!(!new_dest.exists(), "Chosen destination should not exist before the run");

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("aa*")
        .arg(&new_dest);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains(format!("{} Created!", new_dest.display())));

    assert!(new_dest.exists(), "Destination should have been created");
    for (original_path, original_hash) in &files {
        let file_name = original_path.file_name().unwrap();
        let moved_path = new_dest.join(file_name);
        assert!(moved_path.exists(), "File {} should exist in destination", file_name.to_string_lossy());
        assert!(!original_path.exists(), "File {} should no longer exist in source", file_name.to_string_lossy());
        let current_hash = compute_hash(&moved_path).unwrap();
        assert_eq!(original_hash, &current_hash, "Hash mismatch for file {}", file_name.to_string_lossy());
    }

    remove_dirs(&[source_dir, new_dest]);
}

#[test]
fn test_no_glob_match_does_not_create_dest() {
    println!("The input glob shouldn't match with any input");
    let input_files = vec!["aaa.txt", "aab.txt", "aac.txt"];
    let setup: io::Result<TestSetup> = create_test_setup_no_destination("no_match_source".to_string(), input_files.clone());
    validate_setup(&setup);

    let TestSetup { source_dir: Some(source_dir), dest_dir, files } = setup.unwrap() else {
        panic!("Expected a source directory");
    };
    assert!(dest_dir.is_none(), "No destination directory should have been created");
    assert_eq!(files.len(), input_files.len());

    let new_dest = fresh_sibling(&source_dir, "_out");
    assert!(!new_dest.exists(), "Chosen destination should not exist before the run");

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("aa")
        .arg(&new_dest);


    assert!(!new_dest.exists(), "Destination should not be created when no files match");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("There are no files to move check the input parameters"));


    for (original_path, original_hash) in &files {
        assert!(original_path.exists(), "File {} should still exist in source", original_path.display());
        let current_hash = compute_hash(original_path).expect("Failed to compute hash of source file");
        assert_eq!(original_hash, &current_hash, "Hash mismatch for file {}", original_path.display());
    }

    remove_dirs(&[source_dir]);
    if new_dest.exists() {
        remove_dirs(&[new_dest]);
    }
}

#[test]
fn test_empty_move_list() {
    println!("Testing the case when the file is empty, nothing should be done");
    let file_names = vec!["aaa.txt","aab.txt", "aac.txt"];

    let setup : io::Result<TestSetup> = create_simple_test_setup(file_names.clone());
    validate_setup(&setup);

    let TestSetup{source_dir: Some(source_dir), dest_dir: Some(dest_dir), files} = setup.unwrap() else {
        panic!("Expected both source and destination directories");
    };
    println!("source_dir: {}, source: {}", env::current_dir().unwrap().display(), source_dir.display());

    // Remove the destination so we can verify that it is NOT re-created when there is nothing to move
    std::fs::remove_dir_all(&dest_dir).expect("Failed to remove destination dir for the test");

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin!("mve"));
    cmd.current_dir(&source_dir)
        .arg("aa") // User forgets the `*` glob, so no file matches
        .arg(&dest_dir);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("There are no files to move check the input parameters"));

    // No file matched, so the destination should not be created
    assert!(!dest_dir.exists(), "Destination should not be created when there are no files to move");

    // And none of the source files should have been touched
    for (original_path, original_hash) in &files {
        assert!(original_path.exists(), "File {} should still exist in source", original_path.display());
        let current_hash = compute_hash(original_path).expect("Failed to compute hash of source file");
        assert_eq!(original_hash, &current_hash, "Hash mismatch for file {}", original_path.display());
    }

    remove_dirs(&[source_dir, dest_dir]);
}

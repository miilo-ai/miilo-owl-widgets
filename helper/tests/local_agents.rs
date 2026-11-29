use miilo_owl::local_agents::detect;
use std::{fs, os::unix::fs::PermissionsExt};
#[test]
fn detects_known_folders_and_executable_commands_without_reading_contents() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("home");
    let bin = temp.path().join("bin");
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::create_dir_all(home.join(".config/devin")).unwrap();
    fs::create_dir_all(home.join(".local/share/opencode")).unwrap();
    fs::create_dir_all(&bin).unwrap();
    fs::write(
        home.join(".codex/auth.json"),
        "not JSON; must never be opened",
    )
    .unwrap();
    fs::set_permissions(
        home.join(".codex/auth.json"),
        fs::Permissions::from_mode(0o0),
    )
    .unwrap();
    let executable = bin.join("cursor");
    fs::write(&executable, "not a runnable program; must never execute").unwrap();
    fs::set_permissions(executable, fs::Permissions::from_mode(0o755)).unwrap();
    let result = detect(&home, &[bin]);
    let agents = result["agents"].as_array().unwrap();
    let agent = |id: &str| agents.iter().find(|a| a["id"] == id).unwrap();
    assert_eq!(agent("codex")["configFound"], true);
    assert_eq!(agent("cursor")["commandFound"], true);
    assert_eq!(agent("devin")["found"], true);
    assert_eq!(agent("devin")["observationSupported"], true);
    assert_eq!(agent("claude")["observationSupported"], true);
    assert_eq!(agent("opencode")["found"], true);
    assert_eq!(agent("opencode")["observationSupported"], true);
    assert_eq!(agent("grok")["observationSupported"], true);
    assert_eq!(agent("hermes")["observationSupported"], true);
    assert_eq!(agent("claude")["found"], false);
    assert_eq!(result["metadataOnly"], true);
    assert!(!result.to_string().contains("auth.json"));
}

#[test]
fn detects_antigravity_stores_and_agy_without_running_or_reading_account_files() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("home");
    let bin = temp.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&home).unwrap();
    let executable = bin.join("agy");
    fs::write(&executable, "must never be executed").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let result = detect(&home, std::slice::from_ref(&bin));
    let agent = result["agents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == "antigravity")
        .expect("Antigravity must be detected");
    assert_eq!(agent["commandFound"], true);
    assert_eq!(agent["observationSupported"], true);
    fs::remove_file(&executable).unwrap();
    for name in ["antigravity-cli", "antigravity", "antigravity-ide"] {
        let root = home.join(".gemini").join(name);
        fs::create_dir_all(&root).unwrap();
        let secret = root.join("auth.json");
        fs::write(&secret, "PRIVATE_ACCOUNT_DATA").unwrap();
        fs::set_permissions(secret, fs::Permissions::from_mode(0o0)).unwrap();
        let result = detect(&home, std::slice::from_ref(&bin));
        let agent = result["agents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == "antigravity")
            .unwrap();
        assert_eq!(agent["configFound"], true);
        assert!(!result.to_string().contains("PRIVATE_ACCOUNT_DATA"));
        assert!(!result.to_string().contains("auth.json"));
    }
}

use super::*;

fn agent(id: &str) -> Agent {
    let (command, args) = match id {
        "pi" => ("pi-acp", vec![]),
        "cline" => ("cline", vec!["--acp"]),
        "omp" => ("omp", vec!["acp"]),
        "hermes" => ("hermes", vec!["acp"]),
        "kimi" => ("kimi", vec!["acp"]),
        "kimi-code" => ("kimi", vec!["acp"]),
        _ => unreachable!(),
    };
    serde_json::from_value(
        json!({"id":id,"name":id,"command":command,"args":args,"protocol":"acp"}),
    )
    .unwrap()
}

#[test]
fn only_unmodified_builtin_launches_can_reuse_a_desktop_runtime() {
    for id in [
        "pi",
        "omp",
        "hermes",
        "cline",
        "kimi",
        "kimi-code",
    ] {
        let original = agent(id);
        assert!(default_agent(&original));
        let mut custom = original.clone();
        custom.command = "/custom/agent".into();
        assert!(!default_agent(&custom));
        let mut custom = original.clone();
        custom.args.push("--custom".into());
        assert!(!default_agent(&custom));
        let mut custom = original.clone();
        custom.protocol = "zcode".into();
        assert!(!default_agent(&custom));
        let mut custom = original.clone();
        custom.instance_id = Some(uuid::Uuid::new_v4().to_string());
        assert!(!default_agent(&custom));
        let mut custom = original;
        custom.env.insert("CUSTOM_HOME".into(), "/account".into());
        assert!(default_agent(&custom));
        assert!(guide(&custom).contains("安装管理"));
    }
}

#[tokio::test]
async fn standalone_cli_precedes_installed_desktop_and_custom_commands_never_fall_back() {
    let temp =
        crate::data_paths::scratch(&format!("desktop-cli-priority-{}", uuid::Uuid::new_v4()))
            .unwrap();
    let path = temp.path().to_str().unwrap();
    for id in ["pi", "omp", "hermes", "cline", "kimi-code"] {
        let mut a = agent(id);
        let file = temp.path().join(format!(
            "{}{}",
            a.command,
            if cfg!(windows) { ".cmd" } else { "" }
        ));
        std::fs::write(&file, "path resolution fixture").unwrap();
        let original_args = a.args.clone();
        crate::prepare_agent_launch(&mut a, path).await.unwrap();
        assert_eq!(
            dunce::canonicalize(a.command).unwrap(),
            dunce::canonicalize(file).unwrap()
        );
        assert_eq!(a.args, original_args);

        let mut a = agent(id);
        a.command = temp
            .path()
            .join("missing-custom-agent")
            .to_str()
            .unwrap()
            .into();
        assert!(crate::prepare_agent_launch(&mut a, path).await.is_err());
    }
}

#[test]
fn gui_only_installations_fail_and_later_complete_installations_can_be_used() {
    let temp =
        crate::data_paths::scratch(&format!("desktop-agents-{}", uuid::Uuid::new_v4())).unwrap();
    let candidates: Vec<_> = ["用户 安装", "system"]
        .map(|folder| Candidate {
            root: temp.path().join(folder),
            entry: "native-agent",
            marker: "desktop-app",
        })
        .into();
    let mut a = agent("cline");
    assert_eq!(locate_in(&a, &candidates).unwrap(), None);
    for c in &candidates {
        std::fs::create_dir_all(&c.root).unwrap();
        std::fs::write(c.root.join(c.marker), "GUI").unwrap();
    }
    assert!(locate_in(&a, &candidates).unwrap_err().contains("独立 CLI"));
    let runtime = candidates[1].root.join(candidates[1].entry);
    std::fs::write(&runtime, "test runtime").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert!(entry(&candidates[1]).is_none());
        std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let found = locate_in(&a, &candidates).unwrap().unwrap();
    assert_eq!(
        dunce::canonicalize(found).unwrap(),
        dunce::canonicalize(runtime).unwrap()
    );
    a.command = "/configured/cline".into();
    assert_eq!(locate_in(&a, &candidates).unwrap(), None);
}

#[cfg(unix)]
#[test]
fn private_entry_cannot_escape_its_app_bundle() {
    let temp = crate::data_paths::scratch(&format!("desktop-agent-link-{}", uuid::Uuid::new_v4()))
        .unwrap();
    let c = Candidate {
        root: temp.path().join("app"),
        entry: "agent",
        marker: "gui",
    };
    std::fs::create_dir(&c.root).unwrap();
    std::fs::write(c.root.join(c.marker), "GUI").unwrap();
    std::os::unix::fs::symlink("/bin/sh", c.root.join(c.entry)).unwrap();
    assert!(entry(&c).is_none());
}

#[cfg(unix)]
#[tokio::test]
async fn bundled_acp_probe_preserves_flags_and_environment_without_creating_sessions() {
    use std::os::unix::fs::PermissionsExt;
    let temp =
        crate::data_paths::scratch(&format!("desktop-agent-acp-{}", uuid::Uuid::new_v4())).unwrap();
    let script = temp.path().join("内置 Agent");
    std::fs::write(&script, "#!/bin/sh\n[ \"$1\" = --acp ] && [ \"$CUSTOM_ACCOUNT\" = existing ] || exit 4\nread request\ncase \"$request\" in *'\"method\":\"initialize\"'*) ;; *) exit 5 ;; esac\nprintf '%s\\n' '{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocolVersion\":1,\"agentInfo\":{\"version\":\"3.0.77\"}}}'\nif read unexpected; then printf '%s' \"$unexpected\" > \"$EXTRA_REQUEST\"; fi\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let unexpected = temp.path().join("unexpected");
    let mut a = agent("cline");
    a.command = script.to_str().unwrap().into();
    a.env.insert("CUSTOM_ACCOUNT".into(), "existing".into());
    a.env
        .insert("EXTRA_REQUEST".into(), unexpected.to_str().unwrap().into());
    assert_eq!(
        crate::cli_install::probe::verify_acp(&a, "/usr/bin:/bin")
            .await
            .unwrap(),
        "3.0.77"
    );
    assert!(!unexpected.exists());
    a.args = vec!["app-server".into()];
    assert!(crate::cli_install::probe::verify_acp(&a, "/usr/bin:/bin")
        .await
        .is_err());
}

#[tokio::test]
#[ignore = "requires the installed official Kimi Code CLI; no model inference"]
async fn installed_kimi_code_initializes_and_preserves_native_login_errors() {
    let root = crate::data_paths::scratch(&format!("kimi-code-live-{}", uuid::Uuid::new_v4())).unwrap();
    let mut launch = agent("kimi-code");
    let path = crate::prepare_agent_launch(&mut launch, &crate::shell_path()).await.unwrap();
    assert!(!is_bridge(&launch));
    assert!(!crate::cli_install::probe::verify_acp(&launch, &path).await.unwrap().is_empty());
    match crate::engine::discover_models(launch, root.path().to_string_lossy().into_owned(), path, None, None).await {
        Ok(items) => { eprintln!("Kimi Code native catalog: {} models", items.len()); assert!(!items.is_empty(), "the authenticated CLI must expose its native model catalog"); },
        Err(error) => { assert!(error.to_lowercase().contains("auth") || error.contains("登录"), "native login must remain explicit: {error}"); eprintln!("Kimi Code requires native login; no model inference requested"); },
    }
}

#[tokio::test]
#[ignore = "requires an installed Kimi chat desktop with a configured native Agent; no model inference"]
async fn installed_kimi_chat_uses_its_own_runtime_and_detects_without_a_cli() {
    let original = agent("kimi");
    let detected = detect(&original, "/usr/bin:/bin").await;
    assert_eq!(detected["installed"], true, "{detected}");
    assert_eq!(detected["desktopBundle"], true);
    assert!(detected["version"].as_str().unwrap().contains("Kimi 聊天"));
    let mut launch = original;
    prepare(&mut launch).unwrap();
    assert!(kimi::is_bridge(&launch));
    assert_eq!(detected["path"], launch.command);
    assert!(kimi::config_path(&launch)
        .unwrap()
        .ends_with("kimi-desktop/daimon-share/daimon/config.json"));
}

#[tokio::test]
async fn default_kimi_chat_does_not_launch_a_kimi_code_cli_with_the_same_name() {
    let temp = crate::data_paths::scratch(&format!("kimi-cli-shadow-{}", uuid::Uuid::new_v4())).unwrap();
    let cli = temp.path().join(if cfg!(windows) { "kimi.cmd" } else { "kimi" });
    std::fs::write(&cli, "CLI discovery fixture").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut launch = agent("kimi");
    let bundle = locate(&launch).ok().flatten();
    let result = crate::prepare_agent_launch(&mut launch, &temp.path().to_string_lossy()).await;
    if bundle.is_some() {
        result.unwrap();
        assert!(kimi::is_bridge(&launch));
    } else {
        assert!(result.is_err(), "a Code CLI must not masquerade as the chat desktop");
    }
    assert_ne!(launch.command, cli.to_string_lossy());
    let mut custom = agent("kimi");
    custom.command = cli.to_string_lossy().into_owned();
    crate::prepare_agent_launch(&mut custom, &temp.path().to_string_lossy()).await.unwrap();
    assert_eq!(dunce::canonicalize(custom.command).unwrap(), dunce::canonicalize(cli).unwrap());
}

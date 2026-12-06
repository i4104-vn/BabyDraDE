use std::path::Path;

use serde::{Deserialize, Serialize};

const UNIFIED_AUTOSTART_COMMAND: &str = "babydra-desktop-environment";
const LEGACY_AUTOSTART_COMMANDS: [&str; 2] = ["babydra-desktop", "babydra-topbar"];

fn default_autostart_commands() -> Vec<String> {
    vec![UNIFIED_AUTOSTART_COMMAND.to_string()]
}

fn command_program(command: &str) -> Option<&str> {
    let program = command.split_whitespace().next()?;
    Path::new(program).file_name()?.to_str()
}

fn is_legacy_command(command: &str) -> bool {
    command_program(command).is_some_and(|name| LEGACY_AUTOSTART_COMMANDS.contains(&name))
}

fn is_unified_command(command: &str) -> bool {
    command_program(command) == Some(UNIFIED_AUTOSTART_COMMAND)
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AutostartConfig {
    #[serde(default = "default_autostart_commands")]
    pub commands: Vec<String>,
}

impl AutostartConfig {
    /// Replaces legacy `babydra-desktop`/`babydra-topbar` autostart entries
    /// with the unified `babydra-desktop-environment` command.
    ///
    /// Custom commands are preserved, and only one unified entry is kept.
    /// Returns `true` when the commands changed and the config should be saved.
    pub fn migrate_legacy_commands(&mut self) -> bool {
        let original = std::mem::take(&mut self.commands);
        let mut migrated = Vec::with_capacity(original.len());
        let mut has_unified = false;

        for command in &original {
            if is_legacy_command(command) {
                if !has_unified {
                    migrated.push(UNIFIED_AUTOSTART_COMMAND.to_string());
                    has_unified = true;
                }
                continue;
            }

            if is_unified_command(command) {
                if has_unified {
                    continue;
                }
                has_unified = true;
            }

            migrated.push(command.clone());
        }

        let changed = migrated != original;
        self.commands = migrated;
        changed
    }
}

impl Default for AutostartConfig {
    fn default() -> Self {
        Self {
            commands: default_autostart_commands(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_autostart_config_defaults() {
        let config = AutostartConfig::default();
        assert_eq!(
            config.commands,
            vec!["babydra-desktop-environment".to_string(),]
        );
    }

    #[test]
    fn test_autostart_config_toml_roundtrip() {
        let toml_str = r#"
            commands = ["babydra-desktop", "babydra-topbar", "my-app --daemon"]
        "#;
        let config: AutostartConfig = toml::from_str(toml_str).expect("deserialize autostart");
        assert_eq!(config.commands.len(), 3);
        assert_eq!(config.commands[2], "my-app --daemon");

        let serialized = toml::to_string(&config).expect("serialize autostart");
        let deserialized: AutostartConfig =
            toml::from_str(&serialized).expect("deserialize roundtrip");
        assert_eq!(config, deserialized);
    }

    #[test]
    fn migration_replaces_legacy_commands_and_preserves_custom_ones() {
        let mut config = AutostartConfig {
            commands: vec![
                "babydra-desktop &".to_string(),
                "my-app --daemon".to_string(),
                "/usr/local/bin/babydra-topbar".to_string(),
            ],
        };

        assert!(config.migrate_legacy_commands());
        assert_eq!(
            config.commands,
            vec![
                "babydra-desktop-environment".to_string(),
                "my-app --daemon".to_string(),
            ]
        );
    }

    #[test]
    fn migration_keeps_config_without_legacy_commands_unchanged() {
        let commands = vec!["my-app --daemon".to_string(), "other-app".to_string()];
        let mut config = AutostartConfig {
            commands: commands.clone(),
        };

        assert!(!config.migrate_legacy_commands());
        assert_eq!(config.commands, commands);
    }

    #[test]
    fn migration_keeps_only_one_unified_command() {
        let mut config = AutostartConfig {
            commands: vec![
                "babydra-topbar".to_string(),
                "babydra-desktop-environment".to_string(),
                "babydra-desktop --flag".to_string(),
            ],
        };

        assert!(config.migrate_legacy_commands());
        assert_eq!(
            config.commands,
            vec!["babydra-desktop-environment".to_string()]
        );
    }

    #[test]
    fn migration_inserts_unified_command_for_legacy_only_config() {
        let mut config = AutostartConfig {
            commands: vec!["babydra-desktop".to_string(), "babydra-topbar".to_string()],
        };

        assert!(config.migrate_legacy_commands());
        assert_eq!(
            config.commands,
            vec!["babydra-desktop-environment".to_string()]
        );
    }

    #[test]
    fn migration_ignores_similar_command_names() {
        let commands = vec![
            "babydra-desktop-helper".to_string(),
            "not-babydra-topbar".to_string(),
        ];
        let mut config = AutostartConfig {
            commands: commands.clone(),
        };

        assert!(!config.migrate_legacy_commands());
        assert_eq!(config.commands, commands);
    }
}

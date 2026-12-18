Settings organizes application preferences into searchable sections and category navigation.

## Component Structure

```rust
Settings {
    default_section: "general".to_string(),
    SettingsSearch {}
    SettingsSidebar {
        SettingsNavItem { id: "general".to_string(), "General" }
    }
    SettingsContent {
        SettingsSection { id: "general".to_string(), /* groups & items */ }
    }
}
```

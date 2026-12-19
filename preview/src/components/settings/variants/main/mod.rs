use dioxus_components::settings::{
    Settings, SettingsContent, SettingsGroup, SettingsItem, SettingsItemControl,
    SettingsItemDescription, SettingsItemTitle, SettingsNavItem, SettingsSearch, SettingsSection,
    SettingsSidebar,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 36rem;",
            Settings {
                default_section: "general".to_string(),
                SettingsSearch { placeholder: "Search preferences..." }
                SettingsSidebar {
                    SettingsNavItem { id: "general".to_string(), "General" }
                    SettingsNavItem { id: "security".to_string(), "Security" }
                }
                SettingsContent {
                    SettingsSection {
                        id: "general".to_string(),
                        SettingsGroup {
                            SettingsItem {
                                keywords: "theme appearance dark light".to_string(),
                                SettingsItemTitle { "Appearance" }
                                SettingsItemDescription { "Switch between light and dark themes." }
                                SettingsItemControl { "System" }
                            }
                            SettingsItem {
                                keywords: "language locale".to_string(),
                                SettingsItemTitle { "Language" }
                                SettingsItemDescription { "Display language for menus." }
                                SettingsItemControl { "English" }
                            }
                        }
                    }
                    SettingsSection {
                        id: "security".to_string(),
                        SettingsGroup {
                            SettingsItem {
                                keywords: "two factor 2fa auth".to_string(),
                                SettingsItemTitle { "Two-Factor Auth" }
                                SettingsItemDescription { "Protect your account with OTP." }
                                SettingsItemControl { "Enabled" }
                            }
                        }
                    }
                }
            }
        }
    }
}

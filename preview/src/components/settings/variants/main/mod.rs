use dioxus::prelude::*;
use dioxus_components::settings::{
    Settings, SettingsContent, SettingsGroup, SettingsItem, SettingsItemControl,
    SettingsItemDescription, SettingsItemTitle, SettingsNavItem, SettingsSearch, SettingsSection,
    SettingsSidebar,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Workspace Preferences" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Searchable multi-section settings layout with instant keyword filtering."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "2 sections"
                }
            }
            Settings { default_section: "general".to_string(),
                SettingsSearch { placeholder: "Search preferences..." }
                SettingsSidebar {
                    SettingsNavItem { id: "general".to_string(), "General" }
                    SettingsNavItem { id: "security".to_string(), "Security" }
                }
                SettingsContent {
                    SettingsSection { id: "general".to_string(),
                        SettingsGroup {
                            SettingsItem { keywords: "theme appearance dark light".to_string(),
                                SettingsItemTitle { "Appearance" }
                                SettingsItemDescription { "Switch between light and dark themes." }
                                SettingsItemControl { "System" }
                            }
                            SettingsItem { keywords: "language locale".to_string(),
                                SettingsItemTitle { "Language" }
                                SettingsItemDescription { "Display language for menus." }
                                SettingsItemControl { "English" }
                            }
                        }
                    }
                    SettingsSection { id: "security".to_string(),
                        SettingsGroup {
                            SettingsItem { keywords: "two factor 2fa auth".to_string(),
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

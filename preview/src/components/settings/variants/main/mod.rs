use dioxus::prelude::*;
use dioxus_components::Settings;
use dioxus_components::settings::Settings;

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
            Settings::Root { default_section: "general".to_string(),
                Settings::Search { placeholder: "Search preferences..." }
                Settings::Sidebar {
                    Settings::NavItem { id: "general".to_string(), "General" }
                    Settings::NavItem { id: "security".to_string(), "Security" }
                }
                Settings::Content {
                    Settings::Section { id: "general".to_string(),
                        Settings::Group {
                            Settings::Item { keywords: "theme appearance dark light".to_string(),
                                Settings::ItemTitle { "Appearance" }
                                Settings::ItemDescription { "Switch between light and dark themes." }
                                Settings::ItemControl { "System" }
                            }
                            Settings::Item { keywords: "language locale".to_string(),
                                Settings::ItemTitle { "Language" }
                                Settings::ItemDescription { "Display language for menus." }
                                Settings::ItemControl { "English" }
                            }
                        }
                    }
                    Settings::Section { id: "security".to_string(),
                        Settings::Group {
                            Settings::Item { keywords: "two factor 2fa auth".to_string(),
                                Settings::ItemTitle { "Two-Factor Auth" }
                                Settings::ItemDescription { "Protect your account with OTP." }
                                Settings::ItemControl { "Enabled" }
                            }
                        }
                    }
                }
            }
        }
    }
}

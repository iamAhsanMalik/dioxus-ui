use dioxus::prelude::*;
use dioxus_components::Settings;

#[component]
pub fn Demo() -> Element {
    let mut appearance = use_signal(|| "System");
    let mut language = use_signal(|| "English");
    let mut two_factor = use_signal(|| "Enabled");
    let mut digest = use_signal(|| "Daily");

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 44rem; display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Workspace Preferences" }
                    span { class: "text-xs text-foreground-muted",
                        "Search across sections or click any value to cycle live"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                    style: "white-space: nowrap;",
                    "Auto-saved"
                }
            }
            Settings::Root { default_section: "general".to_string(),
                Settings::Search { placeholder: "Search preferences..." }
                Settings::Sidebar {
                    Settings::NavItem { id: "general".to_string(), "General" }
                    Settings::NavItem { id: "security".to_string(), "Security" }
                    Settings::NavItem { id: "notifications".to_string(), "Notifications" }
                }
                Settings::Content {
                    Settings::Section { id: "general".to_string(),
                        Settings::Group {
                            Settings::Item { keywords: "theme appearance dark light".to_string(),
                                Settings::ItemTitle { "Appearance" }
                                Settings::ItemDescription { "Switch between light and dark themes." }
                                Settings::ItemControl {
                                    button {
                                        r#type: "button",
                                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground",
                                        style: "cursor: pointer; white-space: nowrap;",
                                        onclick: move |_| {
                                            let next = match appearance() {
                                                "System" => "Light",
                                                "Light" => "Dark",
                                                _ => "System",
                                            };
                                            appearance.set(next);
                                        },
                                        "{appearance()}"
                                    }
                                }
                            }
                            Settings::Item { keywords: "language locale".to_string(),
                                Settings::ItemTitle { "Language" }
                                Settings::ItemDescription { "Display language for menus." }
                                Settings::ItemControl {
                                    button {
                                        r#type: "button",
                                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground",
                                        style: "cursor: pointer; white-space: nowrap;",
                                        onclick: move |_| {
                                            let next = match language() {
                                                "English" => "Bahasa Melayu",
                                                "Bahasa Melayu" => "Deutsch",
                                                _ => "English",
                                            };
                                            language.set(next);
                                        },
                                        "{language()}"
                                    }
                                }
                            }
                        }
                    }
                    Settings::Section { id: "security".to_string(),
                        Settings::Group {
                            Settings::Item { keywords: "two factor 2fa auth".to_string(),
                                Settings::ItemTitle { "Two-Factor Auth" }
                                Settings::ItemDescription { "Protect your account with OTP." }
                                Settings::ItemControl {
                                    button {
                                        r#type: "button",
                                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground",
                                        style: "cursor: pointer; white-space: nowrap;",
                                        onclick: move |_| {
                                            let next = if two_factor() == "Enabled" {
                                                "Required"
                                            } else {
                                                "Enabled"
                                            };
                                            two_factor.set(next);
                                        },
                                        "{two_factor()}"
                                    }
                                }
                            }
                        }
                    }
                    Settings::Section { id: "notifications".to_string(),
                        Settings::Group {
                            Settings::Item { keywords: "email digest alerts summary".to_string(),
                                Settings::ItemTitle { "Activity Digest" }
                                Settings::ItemDescription { "Frequency of workspace summary emails." }
                                Settings::ItemControl {
                                    button {
                                        r#type: "button",
                                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground",
                                        style: "cursor: pointer; white-space: nowrap;",
                                        onclick: move |_| {
                                            let next = match digest() {
                                                "Daily" => "Weekly",
                                                "Weekly" => "Muted",
                                                _ => "Daily",
                                            };
                                            digest.set(next);
                                        },
                                        "{digest()}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;
use dioxus_components::Settings;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl",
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

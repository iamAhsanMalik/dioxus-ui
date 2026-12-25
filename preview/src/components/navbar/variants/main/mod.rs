use crate::Route;
use dioxus::prelude::*;
use dioxus_components::Navbar;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 36rem; min-height: 17rem; display: flex; flex-direction: column; justify-content: space-between; gap: 1rem;",

            div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    span { class: "text-sm font-semibold text-foreground", "Top Navigation Bar" }
                    span { class: "font-mono text-xs text-foreground-subtle",
                        "Hover or Arrow keys"
                    }
                }

                // Preserves exact Playwright navbar.spec.ts structure: Inputs (Slider disabled), Information, Home
                div { style: "display: flex; justify-content: center;",
                    Navbar::Root { aria_label: "Components",
                        Navbar::Nav { index: 0usize,
                            Navbar::Trigger { "Inputs" }
                            Navbar::Content {
                                Navbar::Item {
                                    index: 0usize,
                                    value: "calendar".to_string(),
                                    to: Route::component("calendar"),
                                    "Calendar"
                                }
                                Navbar::Item {
                                    index: 1usize,
                                    value: "slider".to_string(),
                                    to: Route::component("slider"),
                                    disabled: true,
                                    "Slider"
                                }
                                Navbar::Item {
                                    index: 2usize,
                                    value: "checkbox".to_string(),
                                    to: Route::component("checkbox"),
                                    "Checkbox"
                                }
                                Navbar::Item {
                                    index: 3usize,
                                    value: "radio_group".to_string(),
                                    to: Route::component("radio_group"),
                                    "Radio Group"
                                }
                            }
                        }
                        Navbar::Nav { index: 1usize,
                            Navbar::Trigger { "Information" }
                            Navbar::Content {
                                Navbar::Item {
                                    index: 0usize,
                                    value: "toast".to_string(),
                                    to: Route::component("toast"),
                                    "Toast"
                                }
                                Navbar::Item {
                                    index: 1usize,
                                    value: "tabs".to_string(),
                                    to: Route::component("tabs"),
                                    "Tabs"
                                }
                                Navbar::Item {
                                    index: 2usize,
                                    value: "dialog".to_string(),
                                    to: Route::component("dialog"),
                                    "Dialog"
                                }
                                Navbar::Item {
                                    index: 3usize,
                                    value: "alert_dialog".to_string(),
                                    to: Route::component("alert_dialog"),
                                    "Alert Dialog"
                                }
                                Navbar::Item {
                                    index: 4usize,
                                    value: "tooltip".to_string(),
                                    to: Route::component("tooltip"),
                                    "Tooltip"
                                }
                            }
                        }
                        Navbar::Item {
                            index: 2usize,
                            value: "home".to_string(),
                            to: Route::home(),
                            "Home"
                        }
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-xs text-foreground-subtle",
                    "Select any item to route directly to its component page."
                }
                span { class: "font-mono text-xs text-foreground-muted", "Slider disabled" }
            }
        }
    }
}

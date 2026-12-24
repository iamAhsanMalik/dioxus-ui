use crate::Route;
use dioxus::prelude::*;
use dioxus_components::Navbar;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xl flex-col items-center justify-between gap-3 rounded-xl border border-border bg-surface-subtle p-5", style: "min-height: 290px;",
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
            span { class: "text-xs text-foreground-subtle",
                "Hover or use Arrow keys to explore grouped navigation links."
            }
        }
    }
}

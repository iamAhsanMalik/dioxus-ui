use crate::Route;
use dioxus::prelude::*;
use dioxus_components::Navbar;

#[component]
pub fn Demo() -> Element {
    let mut roving_loop = use_signal(|| true);
    let mut last_selected = use_signal(|| None::<String>);
    let mut click_count = use_signal(|| 0usize);

    rsx! {
        div {
            id: "w3-navbar-container",
            class: "flex w-full max-w-2xl flex-col justify-between gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            style: "min-height: 290px;",

            div { class: "flex flex-wrap items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Controlled Workspace Navbar" }
                button {
                    id: "w3-navbar-toggle-loop",
                    r#type: "button",
                    aria_pressed: if roving_loop() { "true" } else { "false" },
                    class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| roving_loop.toggle(),
                    if roving_loop() { "Roving Loop: On" } else { "Roving Loop: Off" }
                }
            }

            Navbar::Root {
                aria_label: "Workspace navbar demo".to_string(),
                roving_loop: roving_loop(),
                Navbar::Nav { index: 0usize,
                    Navbar::Trigger { "Workspace" }
                    Navbar::Content {
                        id: "w3-navbar-workspace-popup".to_string(),
                        Navbar::Item {
                            index: 0usize,
                            value: "workspace:overview".to_string(),
                            to: Route::home(),
                            onclick_only: true,
                            on_select: move |v| last_selected.set(Some(v)),
                            onclick: move |_| click_count += 1,
                            "Overview (action only)"
                        }
                        Navbar::Item {
                            index: 1usize,
                            value: "workspace:button".to_string(),
                            to: Route::component("button"),
                            onclick_only: true,
                            on_select: move |v| last_selected.set(Some(v)),
                            onclick: move |_| click_count += 1,
                            "Button Docs (action only)"
                        }
                        Navbar::Item {
                            index: 2usize,
                            value: "workspace:archived".to_string(),
                            to: Route::component("tabs"),
                            disabled: true,
                            on_select: move |v| last_selected.set(Some(v)),
                            "Archived (disabled)"
                        }
                    }
                }
                Navbar::Nav { index: 1usize,
                    Navbar::Trigger { "Resources" }
                    Navbar::Content {
                        id: "w3-navbar-resources-popup".to_string(),
                        Navbar::Item {
                            index: 0usize,
                            value: "resources:dioxus".to_string(),
                            to: "https://dioxuslabs.com",
                            new_tab: true,
                            rel: Some("noopener noreferrer nofollow".to_string()),
                            onclick_only: true,
                            on_select: move |v| last_selected.set(Some(v)),
                            onclick: move |_| click_count += 1,
                            "Dioxus Website (external rel)"
                        }
                        Navbar::Item {
                            index: 1usize,
                            value: "resources:home".to_string(),
                            to: Route::home(),
                            on_select: move |v| last_selected.set(Some(v)),
                            "Component Catalog"
                        }
                    }
                }
                Navbar::Item {
                    index: 2usize,
                    value: "quick-action".to_string(),
                    to: Route::home(),
                    onclick_only: true,
                    on_select: move |v| last_selected.set(Some(v)),
                    onclick: move |_| click_count += 1,
                    "Quick Action"
                }
            }

            div {
                id: "w3-navbar-status",
                role: "status",
                class: "flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3 py-2 text-xs text-foreground-muted",
                span {
                    if let Some(sel) = last_selected() {
                        "Last selected: {sel}"
                    } else {
                        "Select any menu item to test on_select and onclick_only."
                    }
                }
                span { class: "tabular-nums font-medium", "Clicks: {click_count()}" }
            }
        }
    }
}

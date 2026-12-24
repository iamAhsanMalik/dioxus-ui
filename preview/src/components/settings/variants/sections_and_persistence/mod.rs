use dioxus::prelude::*;
use dioxus_components::Settings;

#[component]
pub fn Demo() -> Element {
    let mut active_section = use_signal(|| Some("editor".to_string()));
    let mut theme = use_signal(|| "System".to_string());
    let mut font_size = use_signal(|| "14px".to_string());
    let mut autosave = use_signal(|| true);
    let mut telemetry = use_signal(|| false);
    let mut saved_snapshot = use_signal(|| String::from("System / 14px / autosave=on / telemetry=off"));
    let mut dirty = use_signal(|| false);

    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Sections & Persistence" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Controlled active_section with live search filtering and save/reset state."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    if dirty() {
                        "Unsaved changes"
                    } else {
                        "Saved"
                    }
                }
            }

            Settings::Root {
                id: "w3-settings-root",
                active_section: active_section(),
                default_section: "editor".to_string(),
                on_section_change: move |next: String| active_section.set(Some(next)),
                aria_label: "Workspace persistence settings".to_string(),
                Settings::Search {
                    id: "w3-settings-search",
                    placeholder: "Filter theme, font, autosave, telemetry...".to_string(),
                    aria_label: "Search persisted preferences".to_string(),
                }
                Settings::Sidebar {
                    aria_label: "Persisted settings categories".to_string(),
                    Settings::NavItem { id: "editor".to_string(), "Editor" }
                    Settings::NavItem { id: "privacy".to_string(), "Privacy" }
                }
                Settings::Content {
                    Settings::Section { id: "editor".to_string(),
                        Settings::Group {
                            Settings::Item {
                                title: "Theme".to_string(),
                                description: "Choose workspace color scheme.".to_string(),
                                keywords: "theme appearance dark light system".to_string(),
                                Settings::ItemTitle { "Theme" }
                                Settings::ItemDescription { "Choose workspace color scheme." }
                                Settings::ItemControl {
                                    select {
                                        id: "w3-settings-theme",
                                        aria_label: "Workspace theme",
                                        value: "{theme()}",
                                        class: "rounded-md border border-border bg-surface px-2 py-1 text-xs text-foreground",
                                        onchange: move |evt| {
                                            theme.set(evt.value());
                                            dirty.set(true);
                                        },
                                        option { value: "System", "System" }
                                        option { value: "Light", "Light" }
                                        option { value: "Dark", "Dark" }
                                    }
                                }
                            }
                            Settings::Item {
                                title: "Font size".to_string(),
                                description: "Code editor font size in pixels.".to_string(),
                                keywords: "font size typography editor px".to_string(),
                                Settings::ItemTitle { "Font size" }
                                Settings::ItemDescription { "Code editor font size in pixels." }
                                Settings::ItemControl {
                                    select {
                                        id: "w3-settings-font",
                                        aria_label: "Editor font size",
                                        value: "{font_size()}",
                                        class: "rounded-md border border-border bg-surface px-2 py-1 text-xs text-foreground",
                                        onchange: move |evt| {
                                            font_size.set(evt.value());
                                            dirty.set(true);
                                        },
                                        option { value: "12px", "12px" }
                                        option { value: "14px", "14px" }
                                        option { value: "16px", "16px" }
                                    }
                                }
                            }
                            Settings::Item {
                                title: "Auto-save".to_string(),
                                description: "Persist edits automatically after idle delay.".to_string(),
                                keywords: "autosave save persistence draft".to_string(),
                                Settings::ItemTitle { "Auto-save" }
                                Settings::ItemDescription { "Persist edits automatically after idle delay." }
                                Settings::ItemControl {
                                    button {
                                        r#type: "button",
                                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                                        onclick: move |_| {
                                            autosave.toggle();
                                            dirty.set(true);
                                        },
                                        if autosave() {
                                            "On"
                                        } else {
                                            "Off"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Settings::Section { id: "privacy".to_string(),
                        Settings::Group {
                            Settings::Item {
                                title: "Anonymous telemetry".to_string(),
                                description: "Share opt-in crash diagnostics.".to_string(),
                                keywords: "telemetry analytics privacy crash".to_string(),
                                Settings::ItemTitle { "Anonymous telemetry" }
                                Settings::ItemDescription { "Share opt-in crash diagnostics." }
                                Settings::ItemControl {
                                    button {
                                        r#type: "button",
                                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                                        onclick: move |_| {
                                            telemetry.toggle();
                                            dirty.set(true);
                                        },
                                        if telemetry() {
                                            "Enabled"
                                        } else {
                                            "Disabled"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-border pt-3 text-xs",
                p {
                    id: "w3-settings-snapshot",
                    class: "font-mono text-foreground-muted",
                    "Persisted: {saved_snapshot()}"
                }
                div { class: "flex items-center gap-2",
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| {
                            theme.set("System".to_string());
                            font_size.set("14px".to_string());
                            autosave.set(true);
                            telemetry.set(false);
                            dirty.set(true);
                        },
                        "Reset defaults"
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-semibold text-foreground hover:bg-surface-hover",
                        onclick: move |_| {
                            let snap = format!(
                                "{} / {} / autosave={} / telemetry={}",
                                theme(),
                                font_size(),
                                if autosave() { "on" } else { "off" },
                                if telemetry() { "on" } else { "off" }
                            );
                            saved_snapshot.set(snap);
                            dirty.set(false);
                        },
                        "Save preferences"
                    }
                }
            }
        }
    }
}

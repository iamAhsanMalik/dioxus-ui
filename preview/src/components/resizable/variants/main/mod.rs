use dioxus::prelude::*;
use dioxus_components::Resizable;

const WORKSPACE_FILES: &[(&str, &str, &str)] = &[
    (
        "src/main.rs",
        "Rust · 1.4 KB",
        "fn main() {\n    dioxus::launch(App);\n}",
    ),
    (
        "src/theme.css",
        "CSS · 2.8 KB",
        ":root {\n  --dx-radius-md: 0.5rem;\n  --dx-space-4: 1rem;\n}",
    ),
    (
        "Cargo.toml",
        "TOML · 640 B",
        "[package]\nname = \"dioxus-ui-preview\"\nedition = \"2024\"",
    ),
];

#[component]
pub fn Demo() -> Element {
    let mut active_idx = use_signal(|| 0usize);
    let (file_name, file_meta, file_snippet) = WORKSPACE_FILES[active_idx()];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 38rem; display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Split-Pane Workbench" }
                    span { class: "text-xs text-foreground-muted",
                        "Drag the divider or focus it and press Left / Right arrows"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                    style: "white-space: nowrap;",
                    "min 20% · max 80%"
                }
            }
            div {
                class: "w-full overflow-hidden rounded-lg border border-border bg-surface-subtle",
                style: "height: 14rem;",
                Resizable::Group { default_sizes: vec![50.0, 50.0],
                    Resizable::Panel { index: 0, min_size: 20.0, max_size: 80.0,
                        div {
                            class: "p-3.5",
                            style: "height: 100%; display: flex; flex-direction: column; justify-content: space-between; gap: 0.5rem;",
                            div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                                span { class: "text-xs font-semibold text-foreground",
                                    "Left Panel · Explorer"
                                }
                                div { style: "display: flex; flex-direction: column; gap: 0.25rem;",
                                    for (idx , (name , _ , _)) in WORKSPACE_FILES.iter().enumerate() {
                                        button {
                                            r#type: "button",
                                            class: if active_idx() == idx { "rounded-md border border-border bg-surface px-2.5 py-1.5 text-left font-mono text-xs font-semibold text-foreground" } else { "rounded-md border border-transparent px-2.5 py-1.5 text-left font-mono text-xs text-foreground-muted" },
                                            style: "cursor: pointer;",
                                            onclick: move |_| active_idx.set(idx),
                                            "{name}"
                                        }
                                    }
                                }
                            }
                            span { class: "font-mono text-[11px] text-foreground-subtle",
                                "min 20% · max 80%"
                            }
                        }
                    }
                    Resizable::Handle { index: 0 }
                    Resizable::Panel { index: 1, min_size: 20.0, max_size: 80.0,
                        div {
                            class: "p-3.5",
                            style: "height: 100%; display: flex; flex-direction: column; justify-content: space-between; gap: 0.5rem;",
                            div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                                    span { class: "text-xs font-semibold text-foreground",
                                        "{file_name}"
                                    }
                                    span { class: "font-mono text-[11px] text-foreground-subtle",
                                        "{file_meta}"
                                    }
                                }
                                pre {
                                    class: "m-0 rounded-md border border-border bg-surface p-2.5 font-mono text-[11px] text-foreground-muted",
                                    style: "overflow-x: auto; line-height: 1.45;",
                                    "{file_snippet}"
                                }
                            }
                            span { class: "font-mono text-[11px] text-foreground-subtle",
                                "Keyboard & pointer drag"
                            }
                        }
                    }
                }
            }
        }
    }
}

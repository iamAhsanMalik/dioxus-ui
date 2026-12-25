use dioxus::prelude::*;
use dioxus_components::Diff;

const DIFF_PRESETS: &[(&str, &str, &str, &str)] = &[
    (
        "src/main.rs",
        "Add name parameter to greet()",
        "fn greet() {\n    println!(\"hello\");\n}",
        "fn greet(name: &str) {\n    println!(\"hello {name}\");\n}",
    ),
    (
        "src/theme.rs",
        "Switch default mode to System",
        "pub fn default_mode() -> &'static str {\n    \"light\"\n}",
        "pub fn default_mode() -> &'static str {\n    \"system\"\n}",
    ),
];

#[component]
pub fn Demo() -> Element {
    let mut preset = use_signal(|| 0usize);
    let (file_path, summary, original, modified) = DIFF_PRESETS[preset()];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 44rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Code Review Diff" }
                    span { class: "text-xs text-foreground-muted", "{summary}" }
                }
                div { style: "display: flex; align-items: center; gap: 0.375rem;",
                    for (idx , (path , _ , _ , _)) in DIFF_PRESETS.iter().enumerate() {
                        button {
                            r#type: "button",
                            class: if preset() == idx { "rounded-md border border-border bg-foreground px-2.5 py-1 font-mono text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 font-mono text-xs text-foreground-muted" },
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| preset.set(idx),
                            "{path}"
                        }
                    }
                }
            }
            Diff::Root {
                key: "{preset()}",
                original: original.to_string(),
                modified: modified.to_string(),
                Diff::Header {
                    Diff::Title { "{file_path}" }
                    Diff::Stats {}
                    Diff::ModeToggle {}
                }
                Diff::Body {}
            }
        }
    }
}

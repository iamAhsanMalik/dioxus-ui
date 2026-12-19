use dioxus::prelude::*;
use dioxus_components::Diff;
use dioxus_components::diff::Diff;

#[component]
pub fn Demo() -> Element {
    let original = r#"fn greet() {
    println!("hello");
}"#
    .to_string();
    let modified = r#"fn greet(name: &str) {
    println!("hello {name}");
}"#
    .to_string();

    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Pull Request Diff" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Inspect additions and deletions in Unified or Split view."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "PR #42"
                }
            }
            Diff::Root { original, modified,
                Diff::Header {
                    Diff::Title { "src/main.rs" }
                    Diff::Stats {}
                    Diff::ModeToggle {}
                }
                Diff::Body {}
            }
        }
    }
}

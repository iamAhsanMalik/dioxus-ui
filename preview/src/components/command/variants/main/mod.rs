use dioxus::prelude::*;
use dioxus_components::Command;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));
    let mut runs = use_signal(|| 0usize);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Command Palette" }
                    span { class: "text-xs text-foreground-subtle",
                        "Filter with typing, ↑↓ to navigate, Enter to execute."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-subtle",
                    style: "padding: 0.15rem 0.45rem; border-radius: 0.35rem; border: 1px solid var(--border, #334155); white-space: nowrap;",
                    "⌘K"
                }
            }

            // Preserves exact Playwright command.spec.ts: 5 options, "search", "billing", empty state
            Command::Root {
                on_select: move |val: String| {
                    selected.set(val);
                    runs += 1;
                },
                Command::Input { placeholder: "Search commands..." }
                Command::List {
                    Command::Empty { "No matching commands." }
                    Command::Group {
                        Command::GroupLabel { "Suggestions" }
                        Command::Item { value: "calendar".to_string(), "Calendar" }
                        Command::Item { value: "search".to_string(), "Search Emoji" }
                        Command::Item { value: "calculator".to_string(), "Calculator" }
                    }
                    Command::Separator {}
                    Command::Group {
                        Command::GroupLabel { "Settings" }
                        Command::Item { value: "profile".to_string(), "Profile" }
                        Command::Item { value: "billing".to_string(), "Billing" }
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                p {
                    class: "m-0 font-mono text-xs text-foreground-muted",
                    "data-command-selected": "{selected()}",
                    "Selected: {selected()}"
                }
                span { class: "font-mono text-xs tabular-nums text-foreground-subtle",
                    "{runs()} runs"
                }
            }
        }
    }
}

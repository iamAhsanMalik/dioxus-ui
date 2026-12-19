use dioxus::prelude::*;
use dioxus_components::Command;
use dioxus_components::command::Command;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-4",
            div { class: "flex items-center justify-between px-1",
                span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                    "Quick Actions"
                }
                kbd { class: "rounded border border-border bg-surface px-1.5 py-0.5 text-[11px] text-foreground-subtle",
                    "⌘K"
                }
            }
            Command::Root {
                on_select: move |val: String| selected.set(val),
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
            p {
                class: "m-0 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-foreground-muted",
                "data-command-selected": "{selected()}",
                "Selected: {selected()}"
            }
        }
    }
}

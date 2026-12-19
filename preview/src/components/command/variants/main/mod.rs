use dioxus::prelude::*;
use dioxus_components::command::{
    Command, CommandEmpty, CommandGroup, CommandGroupLabel, CommandInput, CommandItem,
    CommandList, CommandSeparator,
};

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
            Command {
                on_select: move |val: String| selected.set(val),
                CommandInput { placeholder: "Search commands..." }
                CommandList {
                    CommandEmpty { "No matching commands." }
                    CommandGroup {
                        CommandGroupLabel { "Suggestions" }
                        CommandItem { value: "calendar".to_string(), "Calendar" }
                        CommandItem { value: "search".to_string(), "Search Emoji" }
                        CommandItem { value: "calculator".to_string(), "Calculator" }
                    }
                    CommandSeparator {}
                    CommandGroup {
                        CommandGroupLabel { "Settings" }
                        CommandItem { value: "profile".to_string(), "Profile" }
                        CommandItem { value: "billing".to_string(), "Billing" }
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

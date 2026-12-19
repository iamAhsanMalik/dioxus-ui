use dioxus_components::command::{
    Command, CommandEmpty, CommandGroup, CommandGroupLabel, CommandInput, CommandItem,
    CommandList, CommandSeparator,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));

    rsx! {
        div { style: "width: 100%; max-width: 24rem; display: flex; flex-direction: column; gap: 0.5rem;",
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
            p { "data-command-selected": "{selected()}", "Selected: {selected()}" }
        }
    }
}

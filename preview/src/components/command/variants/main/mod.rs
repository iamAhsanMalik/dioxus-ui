use dioxus::prelude::*;
use dioxus_components::Command;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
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
                class: "m-0 h-5 text-center font-mono text-xs text-foreground-muted",
                "data-command-selected": "{selected()}",
                "Selected: {selected()}"
            }
        }
    }
}

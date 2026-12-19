use dioxus_components::diff::{Diff, DiffBody, DiffHeader, DiffModeToggle, DiffStats, DiffTitle};
use dioxus::prelude::*;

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
        div { style: "width: 100%; max-width: 40rem;",
            Diff {
                original,
                modified,
                DiffHeader {
                    DiffTitle { "src/main.rs" }
                    DiffStats {}
                    DiffModeToggle {}
                }
                DiffBody {}
            }
        }
    }
}

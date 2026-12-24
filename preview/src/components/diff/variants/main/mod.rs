use dioxus::prelude::*;
use dioxus_components::Diff;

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
        div { class: "w-full max-w-2xl",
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

use dioxus::prelude::*;
use dioxus_components::Editor;

#[component]
pub fn Demo() -> Element {
    let default_value = r#"fn main() {
    println!("Hello Dioxus");
}"#
    .to_string();

    rsx! {
        div { class: "w-full max-w-2xl",
            Editor::Root { default_value, language: "rust".to_string(),
                Editor::Toolbar { "src/main.rs" }
                Editor::Body {
                    Editor::Gutter {}
                    Editor::Input {}
                }
                Editor::Status {}
            }
        }
    }
}

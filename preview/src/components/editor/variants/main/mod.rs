use dioxus_components::editor::{
    Editor, EditorBody, EditorGutter, EditorInput, EditorStatus, EditorToolbar,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let default_value = r#"fn main() {
    println!("Hello Dioxus");
}"#
    .to_string();

    rsx! {
        div { style: "width: 100%; max-width: 38rem;",
            Editor {
                default_value,
                language: "rust".to_string(),
                EditorToolbar { "src/main.rs" }
                EditorBody {
                    EditorGutter {}
                    EditorInput {}
                }
                EditorStatus {}
            }
        }
    }
}

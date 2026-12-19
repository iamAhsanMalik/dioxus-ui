use dioxus::prelude::*;
use dioxus_components::{Avatar, Badge, Calendar, DatePicker, Form, Slider, TagGroup};

#[test]
fn compound_form_and_range_aliases_render_via_ssr() {
    #[component]
    fn App() -> Element {
        rsx! {
            Form::Root {
                Form::Field { invalid: false,
                    Form::Message { "Form helper text" }
                }
                Form::Actions {
                    button { r#type: "submit", "Save" }
                }
            }
            Badge::Root {
                Badge::VerifiedIcon {}
                "Verified"
            }
            Avatar::ImageAvatar {
                src: "https://example.com/a.png".to_string(),
                alt: "Avatar".to_string(),
                "AM"
            }
            Calendar::Range {}
            DatePicker::Range {}
            Slider::Range {}
            TagGroup::Root {
                TagGroup::Label { "Tags" }
                TagGroup::List {
                    TagGroup::Item { index: 0usize, value: "rust".to_string(),
                        "Rust"
                        TagGroup::RemoveButton {}
                    }
                }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains("Form helper text"));
    assert!(html.contains("Verified"));
    assert!(html.contains("AM"));
    assert!(html.contains("Rust"));
}

use dioxus::prelude::*;
use dioxus_components::Questionnaire;
use dioxus_components::questionnaire::{Questionnaire, QuestionnaireAnswers};

#[component]
pub fn Demo() -> Element {
    let mut submitted = use_signal(String::new);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            Questionnaire::Root {
                total_steps: 2usize,
                on_submit: move |answers: QuestionnaireAnswers| {
                    let summary = answers
                        .into_iter()
                        .map(|(k, v)| format!("{k}={}", v.join(",")))
                        .collect::<Vec<_>>()
                        .join(";");
                    submitted.set(summary);
                },
                Questionnaire::Header {
                    Questionnaire::Title { "Workspace Setup" }
                    Questionnaire::Progress {}
                }
                Questionnaire::Description { "Answer two quick questions to tailor your template." }
                Questionnaire::Step {
                    index: 0,
                    question_id: "target".to_string(),
                    Questionnaire::Question { "Primary target platform?" }
                    Questionnaire::Option { value: "web".to_string(), "Web (WASM)" }
                    Questionnaire::Option { value: "desktop".to_string(), "Desktop" }
                }
                Questionnaire::Step {
                    index: 1,
                    question_id: "features".to_string(),
                    multi_select: true,
                    Questionnaire::Question { "Select features to include" }
                    Questionnaire::Option { value: "auth".to_string(), "Authentication" }
                    Questionnaire::Option { value: "charts".to_string(), "Charts" }
                }
                Questionnaire::Navigation {
                    Questionnaire::Prev { "Back" }
                    Questionnaire::Next { "Continue" }
                    Questionnaire::Submit { "Finish" }
                }
            }
            p {
                class: "m-0 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-foreground-muted",
                "data-questionnaire-submitted": "{submitted()}",
                "Submitted: {submitted()}"
            }
        }
    }
}

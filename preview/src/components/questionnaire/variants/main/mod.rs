use dioxus_components::questionnaire::{
    Questionnaire, QuestionnaireAnswers, QuestionnaireDescription, QuestionnaireHeader,
    QuestionnaireNavigation, QuestionnaireNext, QuestionnaireOption, QuestionnairePrev,
    QuestionnaireProgress, QuestionnaireQuestion, QuestionnaireStep, QuestionnaireSubmit,
    QuestionnaireTitle,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut submitted = use_signal(String::new);

    rsx! {
        div { style: "width: 100%; max-width: 28rem; display: flex; flex-direction: column; gap: 0.5rem;",
            Questionnaire {
                total_steps: 2usize,
                on_submit: move |answers: QuestionnaireAnswers| {
                    let summary = answers
                        .into_iter()
                        .map(|(k, v)| format!("{k}={}", v.join(",")))
                        .collect::<Vec<_>>()
                        .join(";");
                    submitted.set(summary);
                },
                QuestionnaireHeader {
                    QuestionnaireTitle { "Workspace Setup" }
                    QuestionnaireProgress {}
                }
                QuestionnaireDescription { "Answer two quick questions to tailor your template." }
                QuestionnaireStep {
                    index: 0,
                    question_id: "target".to_string(),
                    QuestionnaireQuestion { "Primary target platform?" }
                    QuestionnaireOption { value: "web".to_string(), "Web (WASM)" }
                    QuestionnaireOption { value: "desktop".to_string(), "Desktop" }
                }
                QuestionnaireStep {
                    index: 1,
                    question_id: "features".to_string(),
                    multi_select: true,
                    QuestionnaireQuestion { "Select features to include" }
                    QuestionnaireOption { value: "auth".to_string(), "Authentication" }
                    QuestionnaireOption { value: "charts".to_string(), "Charts" }
                }
                QuestionnaireNavigation {
                    QuestionnairePrev { "Back" }
                    QuestionnaireNext { "Continue" }
                    QuestionnaireSubmit { "Finish" }
                }
            }
            p { "data-questionnaire-submitted": "{submitted()}", "Submitted: {submitted()}" }
        }
    }
}

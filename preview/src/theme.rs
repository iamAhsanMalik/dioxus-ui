use dioxus::prelude::*;
use dioxus_icons::lucide::{Moon, Sun};

const COOKIE_NAME: &str = "dx_theme";
const ACCENT_COOKIE_NAME: &str = "dx_accent";
const CHANNEL_NAME: &str = "dx-theme";

pub fn theme_seed() {
    _ = document::eval(&format!(
        r#"
        (function () {{
          if (window.__dx_theme_seeded) return;
          window.__dx_theme_seeded = true;

          const COOKIE_NAME = '{COOKIE_NAME}';
          const ACCENT_COOKIE_NAME = '{ACCENT_COOKIE_NAME}';
          const CHANNEL_NAME = '{CHANNEL_NAME}';

          function getCookie(name) {{
            const prefix = name + '=';
            const parts = document.cookie.split(';');
            for (let p of parts) {{
              p = p.trim();
              if (p.startsWith(prefix)) return decodeURIComponent(p.slice(prefix.length));
            }}
            return null;
          }}

          function applyTheme(theme) {{
            if (theme === 'dark' || theme === 'light') {{
              document.documentElement.setAttribute('data-theme', theme);
            }} else {{
              document.documentElement.setAttribute('data-theme', 'dark');
            }}
          }}

          function applyAccent(accent) {{
            if (accent === 'neutral' || accent === 'ocean' || accent === 'emerald' || accent === 'rose') {{
              document.documentElement.setAttribute('data-accent', accent);
            }} else {{
              document.documentElement.setAttribute('data-accent', 'ocean');
            }}
          }}

          applyTheme(getCookie(COOKIE_NAME));
          applyAccent(getCookie(ACCENT_COOKIE_NAME));

          try {{
            const ch = new BroadcastChannel(CHANNEL_NAME);
            ch.addEventListener('message', (event) => {{
              const data = event.data;
              if (!data) return;
              if ('theme' in data) applyTheme(data.theme);
              if ('accent' in data) applyAccent(data.accent);
            }});
            window.__dx_theme_channel = ch;
          }} catch (_) {{}}
        }})();
        "#,
    ));
}

pub fn set_theme(dark_mode: bool) {
    let theme = if dark_mode { "dark" } else { "light" };

    _ = document::eval(&format!(
        r#"
        (function () {{
          const COOKIE_NAME = '{COOKIE_NAME}';
          const CHANNEL_NAME = '{CHANNEL_NAME}';

          function getCookie(name) {{
            const prefix = name + '=';
            const parts = document.cookie.split(';');
            for (let p of parts) {{
              p = p.trim();
              if (p.startsWith(prefix)) return decodeURIComponent(p.slice(prefix.length));
            }}
            return null;
          }}

          document.documentElement.setAttribute('data-theme', '{theme}');
          if (getCookie(COOKIE_NAME) !== '{theme}') {{
            document.cookie = '{COOKIE_NAME}={theme}; path=/; max-age=31536000; samesite=lax';
          }}

          try {{
            const ch = window.__dx_theme_channel;
            if (ch && typeof ch.postMessage === 'function') {{
              ch.postMessage({{ theme: '{theme}' }});
            }} else {{
              const tmp = new BroadcastChannel(CHANNEL_NAME);
              tmp.postMessage({{ theme: '{theme}' }});
              tmp.close();
            }}
          }} catch (_) {{}}
        }})();
        "#
    ));
}

pub async fn current_accent() -> &'static str {
    let mut eval = document::eval(
        r#"
        (function () {
          const attr = document.documentElement.getAttribute('data-accent');
          if (attr === 'neutral' || attr === 'ocean' || attr === 'emerald' || attr === 'rose') {
            dioxus.send(attr);
            return;
          }
          const parts = document.cookie.split(';');
          for (let p of parts) {
            p = p.trim();
            if (p.startsWith('dx_accent=')) {
              const val = decodeURIComponent(p.slice('dx_accent='.length));
              dioxus.send(val);
              return;
            }
          }
          dioxus.send('ocean');
        })();
        "#,
    );
    match eval.recv::<String>().await.ok().as_deref() {
        Some("neutral") => "neutral",
        Some("emerald") => "emerald",
        Some("rose") => "rose",
        _ => "ocean",
    }
}

pub async fn current_theme_is_dark() -> bool {
    let mut eval = document::eval(
        r#"
        (function () {
          const attr = document.documentElement.getAttribute('data-theme');
          if (attr === 'light') {
            dioxus.send(false);
            return;
          }
          if (attr === 'dark') {
            dioxus.send(true);
            return;
          }
          const parts = document.cookie.split(';');
          for (let p of parts) {
            p = p.trim();
            if (p.startsWith('dx_theme=')) {
              dioxus.send(decodeURIComponent(p.slice('dx_theme='.length)) !== 'light');
              return;
            }
          }
          dioxus.send(true);
        })();
        "#,
    );
    eval.recv::<bool>().await.unwrap_or(true)
}

pub fn set_accent(accent: &str) {
    let safe_accent = match accent {
        "neutral" | "ocean" | "emerald" | "rose" => accent,
        _ => "ocean",
    };

    _ = document::eval(&format!(
        r#"
        (function () {{
          const ACCENT_COOKIE_NAME = '{ACCENT_COOKIE_NAME}';
          const CHANNEL_NAME = '{CHANNEL_NAME}';

          document.documentElement.setAttribute('data-accent', '{safe_accent}');
          document.cookie = '{ACCENT_COOKIE_NAME}={safe_accent}; path=/; max-age=31536000; samesite=lax';

          try {{
            const ch = window.__dx_theme_channel;
            if (ch && typeof ch.postMessage === 'function') {{
              ch.postMessage({{ accent: '{safe_accent}' }});
            }} else {{
              const tmp = new BroadcastChannel(CHANNEL_NAME);
              tmp.postMessage({{ accent: '{safe_accent}' }});
              tmp.close();
            }}
          }} catch (_) {{}}
        }})();
        "#
    ));
}

#[component]
pub fn DarkModeToggle() -> Element {
    rsx! {
        button {
            class: "dx-dark-mode-toggle dx-dark-mode-only",
            onclick: move |_| set_theme(false),
            r#type: "button",
            aria_label: "Switch to light mode",
            Sun { size: "16px" }
        }
        button {
            class: "dx-dark-mode-toggle dx-light-mode-only",
            onclick: move |_| set_theme(true),
            r#type: "button",
            aria_label: "Switch to dark mode",
            Moon { size: "16px" }
        }
    }
}

use dioxus::prelude::*;
use crate::ollama;

const CSS: &str = r#"
:root{font-family:Inter,'Segoe UI',sans-serif;color:#edf2ff;background:#080b12;color-scheme:dark}
*{box-sizing:border-box}body{margin:0;background:radial-gradient(circle at 75% 0%,#18213a 0,#080b12 48%)}
button{font:inherit;cursor:pointer}.shell{min-height:100vh;display:grid;grid-template-columns:240px 1fr}
aside{padding:26px 18px;background:#090d16;border-right:1px solid #20283a}.brand{display:flex;gap:12px;align-items:center;padding:4px 10px 32px}
.mark{width:38px;height:38px;border-radius:12px;display:grid;place-items:center;background:linear-gradient(135deg,#7c5cff,#31c7d7);font-weight:900}
.brand b{letter-spacing:1.8px}.brand small{display:block;color:#78859d;font-size:10px;letter-spacing:2px;margin-top:3px}
.navtitle{color:#68758d;font-size:10px;letter-spacing:1.8px;font-weight:800;padding:18px 12px 9px}
.nav{width:100%;display:block;text-align:left;border:1px solid transparent;background:transparent;color:#93a0b7;padding:12px;border-radius:10px;margin:3px 0}
.nav:hover,.active{color:#fff;background:#171e30;border-color:#29334a}.active{box-shadow:inset 2px 0 #8a73ff}
.privacy{margin-top:34px;padding:14px;border:1px solid #242d40;border-radius:12px;color:#8794ac;font-size:12px;line-height:1.6}
main{padding:34px clamp(20px,4vw,60px);max-width:1500px;width:100%;margin:auto}
.top{display:flex;justify-content:space-between;align-items:center;gap:16px;margin-bottom:34px}
.eyebrow{color:#9b88ff;font-size:11px;letter-spacing:2px;font-weight:800}
h1{font-size:clamp(28px,3vw,40px);letter-spacing:-1.4px;margin:10px 0 8px}
.sub,.muted{color:#8996ae;font-size:13px;line-height:1.7;max-width:680px}
.pill{border:1px solid #2b3850;background:#121a2a;color:#aebbd2;border-radius:30px;padding:8px 12px;font-size:11px;white-space:nowrap}
.grid{display:grid;grid-template-columns:repeat(12,minmax(0,1fr));gap:16px}
.card{background:linear-gradient(145deg,#161e2ff5,#0d131ff5);border:1px solid #263149;border-radius:16px;padding:22px;min-width:0}
.wide{grid-column:span 8}.narrow{grid-column:span 4}.half{grid-column:span 6}
.ctitle{color:#aebbd2;font-size:12px;font-weight:700}.feature{display:flex;gap:14px;padding:15px 0;border-bottom:1px solid #222c40}
.feature:last-child{border:0}.ficon{width:38px;height:38px;display:grid;place-items:center;background:#1a2440;border:1px solid #34415d;border-radius:11px;flex:none}
.feature strong{font-size:13px}.big{font-size:25px;font-weight:750;margin:14px 0 6px}
.action{border:1px solid #7864ee;background:#765df0;color:#fff;border-radius:10px;padding:10px 15px;font-size:12px;font-weight:750}
.action:disabled{opacity:.6}.ghost{border:1px solid #303c54;background:#151e30;color:#c4cce0;border-radius:10px;padding:10px 14px}
.status{display:flex;align-items:center;gap:8px;color:#a6b5cd;font-size:12px;margin:18px 0}
.dot{width:7px;height:7px;border-radius:50%;background:#ffb45e}.good{background:#3ed6a0}
.models{display:grid;gap:8px;margin-top:12px}.model{padding:10px 12px;border:1px solid #2a354b;background:#111a2a;border-radius:9px;font-size:12px}
.page{max-width:850px;display:grid;gap:14px}.page .card{padding:24px}
@media(max-width:900px){.shell{grid-template-columns:1fr}aside{border-right:0;border-bottom:1px solid #20283a;padding:14px}.brand{padding-bottom:8px}.navtitle,.privacy{display:none}aside nav{display:flex;overflow:auto}.nav{width:auto;white-space:nowrap}main{padding:22px 16px}.wide,.narrow,.half{grid-column:span 12}.top{align-items:flex-start;flex-direction:column}}
"#;

#[derive(Clone, Copy, PartialEq)]
enum Page { Overview, Interview, Resume, Documents, Settings }
impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Interview => "Interview Lab",
            Self::Resume => "Resume Studio",
            Self::Documents => "Documents",
            Self::Settings => "Settings",
        }
    }
}

#[component]
pub fn App() -> Element {
    let mut page = use_signal(|| Page::Overview);
    let mut status = use_signal(|| "Not checked yet".to_string());
    let mut models = use_signal(Vec::<String>::new());
    let mut checking = use_signal(|| false);

    let check = move |_| {
        checking.set(true);
        spawn(async move {
            match ollama::check_connection().await {
                Ok(found) => {
                    status.set(if found.is_empty() {
                        "Connected — no models downloaded yet".to_string()
                    } else {
                        format!("Connected — {} model(s) available", found.len())
                    });
                    models.set(found);
                }
                Err(error) => { status.set(error); models.set(Vec::new()); }
            }
            checking.set(false);
        });
    };

    rsx! {
        style { "{CSS}" }
        div { class: "shell",
            aside {
                div { class: "brand", div { class: "mark", "N" }, div { b { "NEXUS AI" } small { "LOCAL INTELLIGENCE" } } }
                div { class: "navtitle", "WORKSPACE" }
                nav {
                    for item in [Page::Overview, Page::Interview, Page::Resume, Page::Documents] {
                        button { class: if page() == item { "nav active" } else { "nav" }, onclick: move |_| page.set(item), "✦  {item.label()}" }
                    }
                }
                div { class: "navtitle", "PREFERENCES" }
                button { class: if page() == Page::Settings { "nav active" } else { "nav" }, onclick: move |_| page.set(Page::Settings), "⚙  Settings" }
                div { class: "privacy", "PRIVATE BY DESIGN" br {} "Your workspace is designed to keep data on this device. Cloud AI remains optional." }
            }
            main {
                div { class: "top",
                    div { div { class: "eyebrow", "YOUR CAREER COPILOT" } h1 { "{page().label()}" }
                        p { class: "sub", "A focused workspace for interview preparation, resume intelligence, and your next career move." }
                    }
                    span { class: "pill", "WINDOWS DESKTOP · EARLY ACCESS" }
                }
                if page() == Page::Overview {
                    div { class: "grid",
                        section { class: "card wide",
                            div { class: "ctitle", "YOUR WORKSPACE" }
                            div { class: "feature", div { class: "ficon", "◎" }, div { strong { "Interview Lab" } p { class: "muted", "Role-specific practice and structured answer feedback — implementation is on the roadmap." } } }
                            div { class: "feature", div { class: "ficon", "▤" }, div { strong { "Resume Studio" } p { class: "muted", "Resume and job-description analysis with local document parsing — coming in a later milestone." } } }
                            div { class: "feature", div { class: "ficon", "⌘" }, div { strong { "Private AI workspace" } p { class: "muted", "Connect to Ollama on this computer. This health check sends no prompts or documents." } } }
                        }
                        section { class: "card narrow",
                            div { class: "ctitle", "LOCAL AI ENGINE" } div { class: "big", "Ollama" }
                            p { class: "muted", "Local runtime · 127.0.0.1:11434" }
                            div { class: "status", span { class: if status().starts_with("Connected") { "dot good" } else { "dot" } }, "{status()}" }
                            button { class: "action", disabled: checking(), onclick: check, if checking() { "Checking…" } else { "Check connection" } }
                            if !models().is_empty() { div { class: "models", for model in models() { div { class: "model", "◈ {model}" } } } }
                        }
                        section { class: "card half", div { class: "ctitle", "CURRENT MILESTONE" } div { class: "big", "Desktop foundation" } p { class: "muted", "Application shell, navigation, and local AI connectivity." } }
                        section { class: "card half", div { class: "ctitle", "PRIVACY PRINCIPLE" } div { class: "big", "Local-first" } p { class: "muted", "No mandatory account. No silent recording. No cloud upload without clear user action." } }
                    }
                } else if page() == Page::Settings {
                    div { class: "page",
                        section { class: "card", div { class: "ctitle", "LOCAL AI CONNECTION" } h2 { "Ollama" }
                            p { class: "muted", "Keep Ollama running. NEXUS checks its local model-list endpoint." }
                            p { class: "muted", "Endpoint: http://127.0.0.1:11434" }
                            button { class: "action", disabled: checking(), onclick: check, if checking() { "Checking…" } else { "Test Ollama connection" } }
                            p { class: "muted", "{status()}" }
                        }
                        section { class: "card", div { class: "ctitle", "DATA & PRIVACY" }
                            p { class: "muted", "SQLite persistence, encryption, export, and deletion controls are planned. This initial foundation does not yet store personal documents." }
                        }
                    }
                } else {
                    div { class: "page", section { class: "card",
                        div { class: "eyebrow", "PLANNED DESKTOP FEATURE" } h2 { "{page().label()}" }
                        p { class: "muted", "This feature is on the desktop roadmap. We will implement the underlying workflow before marking it ready." }
                        button { class: "ghost", onclick: move |_| page.set(Page::Overview), "Back to overview" }
                    } }
                }
            }
        }
    }
}

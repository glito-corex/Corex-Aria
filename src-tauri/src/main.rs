#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const APP_URL: &str = "https://perchance.org/corex-aria";
const INJECTED_SCRIPT: &str = r##"
(() => {
    if (window.__COREX_ARIA_READY__) return;
    window.__COREX_ARIA_READY__ = true;

    const unwantedSelector = [
        "#adCtn", "#menuBarEl", "#perchance-error-indicator",
        "#minimalModeMenuBtn", "#perchanceConsoleEl",
        "#mainModelTextEditorCtn", "#mainOutputTemplateEditorCtn"
    ].join(",");

    // Nettoyage initial : une seule recherche dans le document.
    const removeExistingElements = () => {
        document.querySelectorAll(unwantedSelector).forEach(element => element.remove());
    };

    // Nettoie uniquement les nouveaux nœuds ajoutés, pas tout le document.
    const cleanAddedNode = node => {
        if (node.nodeType !== Node.ELEMENT_NODE) return;

        if (node.matches(unwantedSelector)) {
            node.remove();
            return;
        }

        node.querySelectorAll(unwantedSelector).forEach(element => element.remove());
    };

    const startCleaner = () => {
        if (!document.body) {
            requestAnimationFrame(startCleaner);
            return;
        }

        removeExistingElements();

        const cleanerObserver = new MutationObserver(mutations => {
            for (const mutation of mutations) {
                for (const addedNode of mutation.addedNodes) {
                    cleanAddedNode(addedNode);
                }
            }
        });

        cleanerObserver.observe(document.body, {
            childList: true,
            subtree: true
        });
    };
    startCleaner();

    document.addEventListener("click", event => {
        const clickedElement = event.target instanceof Element ? event.target : event.target.parentElement;
        const link = clickedElement?.closest("a[href]");
        if (!link) return;
        const target = new URL(link.href, location.href);
        if (target.origin !== location.origin || link.target === "_blank") {
            event.preventDefault();
            event.stopImmediatePropagation();
            window.__TAURI__.opener.openUrl(target.href).catch(console.error);
        }
    }, true);

    window.open = url => {
        try {
            window.__TAURI__.opener.openUrl(new URL(url, location.href).href);
        } catch (error) {
            console.error(error);
        }
        return null;
    };

    if (navigator.mediaDevices?.getUserMedia) {
        const showMicrophoneNotice = () => {
            if (document.getElementById("mic-popup")) return;
            const style = document.createElement("style");
            style.textContent =
                "#mic-popup{position:fixed;inset:0;background:rgba(0,0,0,.6);display:flex;align-items:center;justify-content:center;z-index:999999;font-family:sans-serif}" +
                "#mic-popup-box{background:#1e1e1e;color:white;padding:24px 28px;border-radius:16px;text-align:center;min-width:300px}" +
                "#mic-popup-box button{background:white;color:black;border:0;padding:8px 18px;border-radius:20px;cursor:pointer;font-weight:600}";
            document.head.appendChild(style);
            const popup = document.createElement("div");
            popup.id = "mic-popup";
            popup.innerHTML = '<div id="mic-popup-box"><h2>Microphone is not supported in the Windows app</h2><button>OK</button></div>';
            popup.querySelector("button").addEventListener("click", () => popup.remove());
            document.body.appendChild(popup);
        };
        navigator.mediaDevices.getUserMedia = async () => {
            showMicrophoneNotice();
            throw new DOMException("Microphone access is disabled in Corex Aria.", "NotAllowedError");
        };
    }

    document.addEventListener("keydown", event => {
        const key = event.key.toLowerCase();
        if (key === "f5" || ((event.ctrlKey || event.metaKey) && key === "r")) {
            event.preventDefault();
            event.stopImmediatePropagation();
            location.reload();
        }
    }, true);
})();
"##;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let window = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(APP_URL.parse().expect("URL Corex Aria invalide")),
            )
            .title("Corex-Aria")
            .inner_size(1000.0, 700.0)
            .min_inner_size(700.0, 550.0)
            .resizable(true)
            .center()
            .on_page_load(|webview, payload| {
                if payload.event() == tauri::webview::PageLoadEvent::Finished {
                    let _ = webview.eval(INJECTED_SCRIPT);
                }
            })
            .build()?;
            let _ = window.set_title("Corex-Aria");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Erreur lors du lancement de Corex Aria");
}



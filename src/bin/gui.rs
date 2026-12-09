use gpui_kit::component::{
    ActiveTheme as _,
    input::{Input, InputEvent, InputState}
};
use gpui_kit::{prelude::*, *};
use porta::Aliases;
use std::path::PathBuf;
use std::env;
use std::fs;
use serde::Deserialize;

static CONFIG_PATH: &str = "porta/config.toml";

#[derive(Debug, Clone, Deserialize)]
struct Config {
    aliases: porta::Aliases
}

impl Config {
    fn new() -> Self {
        Self {
            aliases: Aliases::new()
        }
    }
}

struct Porta {
    command: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
    config: Config
}

impl Porta {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let command = cx.new(|cx| InputState::new(window, cx).placeholder("input command"));
        command.update(cx, |input, cx| {
            input.focus(window, cx);
        });

        let subscription = cx.subscribe_in(&command, window, |this, _input, event, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.launch(window, cx);
            }
        });

        let config = read_config_from_file(get_config_path())
            .unwrap_or_else(|e| {
                eprintln!("failed to load aliases: {}", e.to_string());
                cx.quit();
                Config::new()
            });

        Self {
            command,
            _subscriptions: vec![subscription],
            config,
        }
    }

    fn launch(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let command = self.command.read(cx). value().trim().to_string();

        if command.is_empty() {
            cx.quit();
            return;
        }

        if let Err(e) = porta::launch(&command, &vec![], &self.config.aliases) {
            eprintln!("failed to launch app: {}", e.to_string());
        }

        cx.quit();
    }
}

impl Render for Porta {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x111827))
            .child(div().text_xl().child(Input::new(&self.command)))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);

            let bounds = Bounds::centered(None, size(px(420.), px(480.)), cx);

            use gpui::layer_shell::{
                LayerShellOptions,
                Layer,
                Anchor,
                KeyboardInteractivity
            };

            let layershell_option = LayerShellOptions {
                namespace: "gporta".to_string(),
                layer: Layer::Top,
                anchor: Anchor::LEFT | Anchor::RIGHT,
                exclusive_zone: Some(Pixels::from(400.0)),
                exclusive_edge: None,
                margin: None,
                keyboard_interactivity: KeyboardInteractivity::Exclusive,
            };

            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    focus: true,
                    kind: WindowKind::LayerShell(layershell_option),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| Porta::new(window, cx))
            )
                .unwrap();
            cx.activate(true);
        });
}

fn read_config_from_file(path: PathBuf) -> Result<Config, String> {
    let content: String = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Config::new()),
        Err(e) => return Err(e.to_string())
    };

    return Ok(toml::from_str(&content)
        .map_err(|e| e.to_string())?)
}

fn get_config_path() -> PathBuf {
    if let Ok(path) = env::var("PORTA_CONFIG") {
        return PathBuf::from(path)
    }
    dirs::config_dir()
        .unwrap_or_default()
        .join(CONFIG_PATH)
}

use gpui_kit::component::{
    Theme,
    input::{Input, InputEvent, InputState}
};
use gpui_kit::base::Theme as BaseTheme;
use gpui_kit::{prelude::*, *};
use porta::Aliases;
use std::path::PathBuf;
use std::env;
use std::fs;
use serde::{Deserialize, Deserializer, de};

static CONFIG_PATH: &str = "porta/config.toml";

#[derive(Debug, Clone, Deserialize)]
struct Config {
    aliases: porta::Aliases,
    theme: PortaTheme
}

impl Config {
    fn new() -> Self {
        Self {
            aliases: Aliases::new(),
            theme: PortaTheme::default()
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct PortaTheme {
    ///すべてrgbaで指定してもらおう
    ///未対応のものがあるならちょっと考える
    ///すべてrgb＋opacityの指定とか？
    #[serde(deserialize_with = "deserialize_hex_to_hsla")]
    background_color: Hsla,
    #[serde(deserialize_with = "deserialize_hex_to_hsla")]
    border_color: Hsla,
    #[serde(deserialize_with = "deserialize_hex_to_hsla")]
    text_color: Hsla,
    #[serde(deserialize_with = "deserialize_hex_to_hsla")]
    underline_color: Hsla,
    rounded_px: u32,
}

impl Default for PortaTheme {
    fn default() -> Self {
        Self {
            background_color: Hsla::from(rgba(0x000000d8)),
            border_color: Hsla::from(rgba(0xffffffd8)),
            text_color: Hsla::from(rgba(0xffffffd8)),
            underline_color: Hsla::from(rgba(0xffffffd8)),
            rounded_px: 10,
        }
    }
}

impl Global for PortaTheme {}

impl PortaTheme {
    fn background_color(&self) -> Hsla {
        self.background_color
    }

    fn border_color(&self) -> Hsla {
        self.border_color
    }

    fn text_color(&self) -> Hsla {
        self.text_color
    }

    fn underline_color(&self) -> Hsla {
        self.underline_color
    }
    fn rounded_px(&self) -> Pixels {
        Pixels::from(self.rounded_px)
    }
}

fn deserialize_hex_to_hsla<'de, D>(deserializer: D) -> Result<Hsla, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    parse_hex_rgba(&raw)
        .map(Hsla::from)
        .map_err(de::Error::custom)
}

fn parse_hex_rgba(input: &str) -> Result<Rgba, String> {
    let hex = input.trim().strip_prefix('#').ok_or_else(|| {
        format!("color should start with '#': '{input}'")
    })?;

    let value = match hex.len() {
        3 => {
            let mut expanded = String::with_capacity(8);
            for ch in hex.chars() {
                expanded.push(ch);
                expanded.push(ch);
            }
            expanded.push_str("ff");
            u32::from_str_radix(&expanded, 16)
        }
        6 => {
            let mut with_opacity = String::with_capacity(8);
            with_opacity.push_str(hex);
            with_opacity.push_str("ff");
            u32::from_str_radix(&with_opacity, 16)
        }
        8 => {
            u32::from_str_radix(hex, 16)
        }
        _ => {
            return Err(format!("unsuported color code length: '{input}"));
        }
    }
    .map_err(|e| format!("failed to parse color code: {e}"))?;

    Ok(rgba(value))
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
        let command_input = Input::new(&self.command)
            .bg(self.config.theme.background_color())
            .text_color(self.config.theme.text_color())
            .rounded(Pixels::from(0.0))
            .focus_bordered(false)
            .border_0()
            .border_b_1()
            .border_color(self.config.theme.underline_color());
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .bg(self.config.theme.background_color())
            .border_color(self.config.theme.border_color())
            .rounded(self.config.theme.rounded_px())
            .text_color(self.config.theme.text_color())
            .child(command_input)
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);

            Theme::global_mut(cx).background = hsla(0.0, 0.0, 0.0, 0.0);
            BaseTheme::global_mut(cx).tokens.colors.background = hsla(0.0, 0.0, 0.0, 0.0);

            let bounds = Bounds::centered(None, size(px(420.), px(330.)), cx);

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

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    focus: true,
                    kind: WindowKind::LayerShell(layershell_option),
                    window_background: WindowBackgroundAppearance::Transparent,
                    titlebar: None,
                    window_decorations: Some(WindowDecorations::Server),
                    ..Default::default()
                },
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

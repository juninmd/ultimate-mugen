use std::sync::Arc;

#[cfg(target_arch = "wasm32")]
#[path = "screen_art_fetch.rs"]
pub(crate) mod fetch;

use crate::gfx::*;
use crate::ui::{Ui, VH, VW};

#[cfg(not(target_arch = "wasm32"))]
macro_rules! deferred {
    ($file:literal) => {
        decode(include_bytes!(concat!("../assets/ui/", $file)))
    };
}

#[cfg(target_arch = "wasm32")]
macro_rules! deferred {
    ($file:literal) => {
        None
    };
}

thread_local! {
    static MENU: Option<Texture2D> = decode(include_bytes!("../assets/ui/arcade-menu.png"));
    static LOADING: Option<Texture2D> = decode(include_bytes!("../assets/ui/arcade-loading.png"));
    static SELECT: Option<Texture2D> = deferred!("arcade-select.png");
    static VERSUS: Option<Texture2D> = deferred!("arcade-versus.png");
    static RECORDS: Option<Texture2D> = deferred!("arcade-records.png");
    static RESULTS: Option<Texture2D> = deferred!("arcade-results.png");
    static MARKET: Option<Texture2D> = deferred!("arcade-market.png");
    static ARCHIVE: Option<Texture2D> = deferred!("arcade-archive.png");
    static WORKSHOP: Option<Texture2D> = deferred!("arcade-workshop.png");
    static LAB: Option<Texture2D> = deferred!("arcade-lab.png");
    static STORY: Option<Texture2D> = deferred!("arcade-story.png");
    static TOWER: Option<Texture2D> = deferred!("arcade-tower.png");
    static CUTSCENE: Option<Texture2D> = deferred!("arcade-cutscene.png");
}

#[cfg(target_arch = "wasm32")]
const DEFERRED: [&str; 11] = [
    "arcade-select.png",
    "arcade-versus.png",
    "arcade-results.png",
    "arcade-records.png",
    "arcade-market.png",
    "arcade-archive.png",
    "arcade-workshop.png",
    "arcade-lab.png",
    "arcade-story.png",
    "arcade-tower.png",
    "arcade-cutscene.png",
];

#[derive(Clone, Copy)]
pub(crate) enum ScreenArt {
    Menu,
    Loading,
    Select,
    Versus,
    Results,
    Records,
    Market,
    Archive,
    Workshop,
    Lab,
    Story,
    Tower,
    Cutscene,
}

pub(crate) fn decode(data: &[u8]) -> Option<Texture2D> {
    let image = ume_formats::png::decode_png(data).ok()?;
    Some(Texture2D::from_rgba_shared(
        image.width as u16,
        image.height as u16,
        Arc::new(match image.rgba {
            Some(rgba) => rgba,
            None => ume_formats::png::png_indexed_to_rgba(&image),
        }),
    ))
}

impl ScreenArt {
    pub(crate) fn draw(self, ui: &Ui, opacity: f32) -> bool {
        self.warm();
        let texture = match self {
            Self::Menu => &MENU,
            Self::Loading => &LOADING,
            Self::Select => &SELECT,
            Self::Versus => &VERSUS,
            Self::Results => &RESULTS,
            Self::Records => &RECORDS,
            Self::Market => &MARKET,
            Self::Archive => &ARCHIVE,
            Self::Workshop => &WORKSHOP,
            Self::Lab => &LAB,
            Self::Story => &STORY,
            Self::Tower => &TOWER,
            Self::Cutscene => &CUTSCENE,
        };
        let Some(texture) = texture
            .with(|texture| texture.clone())
            .or_else(|| self.fetched())
        else {
            return false;
        };
        self.paint(ui, opacity, &texture)
    }

    fn paint(self, ui: &Ui, opacity: f32, texture: &Texture2D) -> bool {
        {
            let color = match self {
                Self::Menu => Color::new(0.68, 0.67, 0.76, opacity),
                Self::Loading
                | Self::Results
                | Self::Records
                | Self::Market
                | Self::Archive
                | Self::Workshop
                | Self::Lab
                | Self::Story
                | Self::Tower => Color::new(0.62, 0.61, 0.7, opacity),
                Self::Select => Color::new(0.65, 0.65, 0.74, opacity),
                Self::Versus => Color::new(0.95, 0.91, 1.0, opacity),
                Self::Cutscene => Color::new(0.72, 0.7, 0.82, opacity),
            };
            let source = match self {
                Self::Menu if !crate::tweaks::current().reduce_motion => {
                    let (w, h) = (texture.width(), texture.height());
                    let crop = 0.025;
                    let x = w * crop * (0.5 + 0.5 * (ui.t * 0.28).sin());
                    Some(Rect::new(
                        x,
                        h * crop * 0.5,
                        w * (1.0 - crop),
                        h * (1.0 - crop),
                    ))
                }
                _ => None,
            };
            let whole = Rect::new(0.0, 0.0, texture.width(), texture.height());
            crate::wide_art::extend(ui, texture, source.unwrap_or(whole), color);
            draw_texture_ex(
                texture,
                ui.x(0.0),
                ui.y(0.0),
                color,
                DrawTextureParams {
                    source,
                    dest_size: Some(vec2(VW * ui.s, VH * ui.s)),
                    ..Default::default()
                },
            );
            true
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn fetched(self) -> Option<Texture2D> {
        let file = match self {
            Self::Select => "arcade-select.png",
            Self::Versus => "arcade-versus.png",
            Self::Results => "arcade-results.png",
            Self::Records => "arcade-records.png",
            Self::Market => "arcade-market.png",
            Self::Archive => "arcade-archive.png",
            Self::Workshop => "arcade-workshop.png",
            Self::Lab => "arcade-lab.png",
            Self::Story => "arcade-story.png",
            Self::Tower => "arcade-tower.png",
            Self::Cutscene => "arcade-cutscene.png",
            Self::Menu | Self::Loading => return None,
        };
        fetch::get("assets/ui/", file, decode)
    }

    #[cfg(target_arch = "wasm32")]
    fn warm(self) {
        if matches!(self, Self::Menu) {
            fetch::warm("assets/ui/", &DEFERRED, decode);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn warm(self) {}

    #[cfg(not(target_arch = "wasm32"))]
    fn fetched(self) -> Option<Texture2D> {
        None
    }

    pub(crate) fn background(self, ui: &Ui) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            crate::ui::hex("#0b0715"),
        );
        if !self.draw(ui, 1.0) {
            ui.background();
        }
    }
}

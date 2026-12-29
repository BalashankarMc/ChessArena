use std::sync::OnceLock;

use anyhow::{Result, bail};
use macroquad::prelude::ImageFormat;
use macroquad::texture::{FilterMode, Texture2D};

macro_rules! load_png {
    ($path:expr) => {{
        let tex = Texture2D::from_file_with_format(
            include_bytes!($path),
            Some(ImageFormat::Png),
        );
        tex.set_filter(FilterMode::Linear);
        tex
    }};
}

pub static ASSETS: OnceLock<Assets> = OnceLock::new();

pub struct Assets {
    pub white: [Texture2D; 6],
    pub black: [Texture2D; 6]
}

impl Assets {
    fn load() -> Self {
        let white_pawn = load_png!("../assets/wP.png");
        let white_knight = load_png!("../assets/wN.png");
        let white_bishop = load_png!("../assets/wB.png");
        let white_rook = load_png!("../assets/wR.png");
        let white_queen = load_png!("../assets/wQ.png");
        let white_king = load_png!("../assets/wK.png");
        let black_pawn = load_png!("../assets/bP.png");
        let black_knight = load_png!("../assets/bN.png");
        let black_bishop = load_png!("../assets/bB.png");
        let black_rook = load_png!("../assets/bR.png");
        let black_queen = load_png!("../assets/bQ.png");
        let black_king = load_png!("../assets/bK.png");

        let white = [white_pawn, white_knight, white_bishop, white_rook, white_queen, white_king];
        let black = [black_pawn, black_knight, black_bishop, black_rook, black_queen, black_king];

        Self { white, black }
    }
}

pub fn load_assets() -> Result<()> {
    let assets = Assets::load();
    if ASSETS.set(assets).is_err() { bail!("Assets initialization failed!") }
    Ok(())
}
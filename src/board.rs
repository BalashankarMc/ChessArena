use std::fmt::Display;
use std::ops::{Index, IndexMut};

use anyhow::{Result, anyhow, bail};
use macroquad::color::WHITE;
use macroquad::math::Vec2;
use macroquad::shapes::draw_rectangle;
use macroquad::texture::{DrawTextureParams, draw_texture_ex};

use crate::assets::ASSETS;
use crate::movegen::{bishop_moves, king_moves, knight_moves, legal_moves, rook_moves};

pub const STARTPOS_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Debug, Clone)]
pub struct Board {
    pub pieces: [Option<Piece>; 64],
    pub turn: Color,
    pub ep_target: Option<Square>,
    pub castling_rights: CastlingRights,
    pub halfmove: u32,
    pub fullmove: u64
}

impl Board {
    pub fn startpos() -> Self {
        Self::from_fen(STARTPOS_FEN).unwrap()
    }

    pub fn from_fen(fen: &str) -> Result<Self> { crate::fen::from_fen(fen) }
    pub fn to_fen(&self) -> String { crate::fen::to_fen(self) }

    pub fn make_move(&mut self, m: Move) -> Result<()> {
        let legal_moves = legal_moves(self, m.src, self.turn);

        if !legal_moves.contains(&m) { bail!("{m} is not a legal move for pos {}!", self.to_fen()) }

        self.apply_move(m);

        Ok(())
    }

    pub fn apply_move(&mut self, m: Move) {
        let src = m.src;
        let dest = m.dest;

        let piece = self[src].unwrap();
        let (is_pawn_move, is_rook_move, is_king_move) = match piece.kind {
            PieceType::Pawn => (true, false, false),
            PieceType::Rook => (false, true, false),
            PieceType::King => (false, false, true),
            _ => (false, false, false)
        };

        let rank_diff = (src.rank() as i8 - dest.rank() as i8).abs();
        let pawn_dir = (self.turn as i8 * -2) + 1;
        let short_rook = self.turn as u8 * 56 + 7;
        let long_rook = self.turn as u8 * 56;
        let promo_rank = ((-(self.turn as i8) + 1) * 7) as u8;

        let is_passant = self.is_passant(m);
        let capture = self[dest];
        let is_double_push = is_pawn_move && rank_diff == 2;

        let mut capture_square = dest;

        if is_passant { capture_square = self.ep_target.unwrap() }
        self.ep_target = None;
        if is_double_push { self.ep_target = src.offset(pawn_dir, 0) }

        if is_king_move {
            let file_dist = dest.file() as i8 - src.file() as i8;

            if file_dist.abs() == 2 { // Castling
                if file_dist.is_positive() { // Short castle
                    let rook_start = Square(short_rook);
                    let rook_end = Square(short_rook - 2);

                    self[rook_end] = self[rook_start];
                    self[rook_start] = None;
                } else { // Long castle
                    let rook_start = Square(long_rook);
                    let rook_end = Square(long_rook + 3);

                    self[rook_end] = self[rook_start];
                    self[rook_start] = None;
                }
            }

            let rights = match self.turn {
                Color::White => &mut self.castling_rights.white,
                Color::Black => &mut self.castling_rights.black,
            };

            rights[..].fill(false)
        }

        let rights = match self.turn {
            Color::White => &mut self.castling_rights.white,
            Color::Black => &mut self.castling_rights.black,
        };

        if is_rook_move {
            if src.0 == short_rook { rights[0] = false }
            else if src.0 == long_rook { rights[1] = false }
        }

        let opp_rights = match self.turn {
            Color::White => &mut self.castling_rights.black,
            Color::Black => &mut self.castling_rights.white
        };

        if capture.is_some() || is_passant {
            let cap = capture.unwrap_or(Piece::new(self.turn.opposite(), PieceType::Pawn));
            if cap.kind == PieceType::Rook {
                if dest.0 == short_rook { opp_rights[0] = false }
                else if dest.0 == long_rook { opp_rights[1] = false }
            }
        }



        if capture.is_some() { self[capture_square] = None }
        self[dest] = self[src];
        self[src] = None;

        self.halfmove = if is_pawn_move || capture.is_some() { 0 } else { self.halfmove + 1 };
        if self.turn == Color::Black { self.fullmove += 1 }

        if is_pawn_move && dest.rank() == promo_rank { self[dest] = Some(Piece::new(self.turn, m.promotion.unwrap())) }

        self.turn = self.turn.opposite();
    }

    fn is_passant(&self, m: Move) -> bool {
        let self_pawn = Piece::new(self.turn, PieceType::Pawn);
        let opp_pawn = Piece::new(self.turn.opposite(), PieceType::Pawn);

        if self[m.src].is_none_or(|p| p != self_pawn) { return false }
        if self[m.dest].is_some() { return false }
        if Some(m.dest) != self.ep_target { return false }
        
        let ep_capture_square = Square::new(m.src.rank(), m.dest.file()).unwrap();
        if self[ep_capture_square].is_none_or(|p| p != opp_pawn) { return false }

        true
    }

    pub fn is_attacked(&self, s: Square, by: Color) -> bool {
        let pawn_dir = by as i8 * 2 - 1;

        // Check for pawn attacks
        let opp_pawn = Piece::new(by, PieceType::Pawn);

        let offsets = [(pawn_dir, 1), (pawn_dir, -1)];
        for (drank, dfile) in offsets {
            let Some(square) = s.offset(drank, dfile) else { continue };
            if self[square] == Some(opp_pawn) { return true }
        }

        // Check for knight attacks
        let opp_knight = Piece::new(by, PieceType::Knight);
        let knight_moves = knight_moves(self, s, by.opposite()).into_iter().map(|m| m.dest);
        for square in knight_moves { if self[square] == Some(opp_knight) { return true } }

        // Check for bishop / queen diagonal attacks
        let opp_bishop = Piece::new(by, PieceType::Bishop);
        let opp_queen = Piece::new(by, PieceType::Queen);

        let bishop_moves = bishop_moves(self, s, by.opposite()).into_iter().map(|m| m.dest);
        for square in bishop_moves {
            if self[square] == Some(opp_bishop) || self[square] == Some(opp_queen) { return true }
        }

        // Check for rook / queen orthogonal attacks
        let opp_rook = Piece::new(by, PieceType::Rook);

        let rook_moves = rook_moves(self, s, by.opposite()).into_iter().map(|m| m.dest);
        for square in rook_moves {
            if self[square] == Some(opp_rook) || self[square] == Some(opp_queen) { return true }
        }

        // Check for king attacks
        let opp_king = Piece::new(by, PieceType::King);

        let king_moves = king_moves(self, s, by.opposite()).into_iter().map(|m| m.dest);
        for square in king_moves { if self[square] == Some(opp_king) { return true } }

        false
    }

    pub fn king_pos(&self, color: Color) -> Square {
        let target = Some(Piece::new(color, PieceType::King));

        for i in 0..64 {
            let square = Square(i);
            if self[square] == target { return square }
        }

        unreachable!("Every position must have two kings!")
    }

    pub fn game_status(&self) -> GameStatus {
        for s in 0..64 {
            let square = Square(s);

            if self[square].is_none_or(|p| p.color != self.turn) { continue }
            if !legal_moves(self, square, self.turn).is_empty() { return GameStatus::Playing }
        }
        
        if self.is_checked(self.turn) { return GameStatus::Checkmate(self.turn) }

        GameStatus::Stalemate
    }

    pub fn is_checked(&self, color: Color) -> bool {
        let target = self.king_pos(color);
        self.is_attacked(target, color.opposite())
    }

    pub async fn draw(&self, offset: (f32, f32), size: f32) {
        let light_sq = macroquad::prelude::Color::from_hex(0xF0D9B5);
        let dark_sq = macroquad::prelude::Color::from_hex(0xB58863);

        let tile_size = size / 8.0;

        for row in 0..8 {
            for col in 0..8 {
                let is_light = (row + col) % 2 == 0;
                let color = if is_light { light_sq } else { dark_sq };

                let x = offset.0 + (col as f32) * tile_size;
                let y = offset.1 + (row as f32) * tile_size;

                draw_rectangle(x, y, tile_size, tile_size, color);

                let idx = (7 - row) * 8 + col;
                if let Some(p) = self.pieces[idx] { p.draw((x, y), tile_size) }
            }
        }
    }
}

impl Index<Square> for Board {
    type Output = Option<Piece>;

    fn index(&self, index: Square) -> &Self::Output {
        &self.pieces[index.0 as usize]
    }
}

impl IndexMut<Square> for Board {
    fn index_mut(&mut self, index: Square) -> &mut Self::Output {
        &mut self.pieces[index.0 as usize]
    }    
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceType
}

impl Piece {
    pub fn new(color: Color, kind: PieceType) -> Self { Self { color, kind } }

    pub fn draw(&self, offset: (f32, f32), size: f32) {
        let texture_set = match self.color {
            Color::White => &ASSETS.wait().white,
            Color::Black => &ASSETS.wait().black
        };

        let idx = self.kind as usize;
        let texture = &texture_set[idx];

        // Leave ~10% margin around the piece.
        let target = size * 0.9;
        let tex_size = texture.size();
        let scale = (target / tex_size.x).min(target / tex_size.y);

        let dest = Vec2::new(tex_size.x * scale, tex_size.y * scale);
        let x = offset.0 + (size - dest.x) / 2.0;
        let y = offset.1 + (size - dest.y) / 2.0;

        let params = DrawTextureParams {
            dest_size: Some(dest),
            ..Default::default()
        };

        draw_texture_ex(texture, x, y, WHITE, params);
    }
}

impl TryFrom<char> for Piece {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let kind = PieceType::try_from(value)?;
        let color = if value.is_ascii_uppercase() { Color::White } else { Color::Black };

        Ok(Self { color, kind })
    }
}

impl Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let letter = self.kind.to_string();
        let letter = if self.color == Color::White { letter.to_uppercase() } else { letter };
        write!(f, "{letter}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Black
}

impl Color {
    pub fn opposite(&self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White
        }
    }
}

impl TryFrom<char> for Color {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'w' => Self::White,
            'b' => Self::Black,
            _ => bail!("Invalid color!")
        })
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let letter = match self {
            Self::White => "w",
            Self::Black => "b"
        };

        write!(f, "{letter}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King
}

impl TryFrom<char> for PieceType {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value.to_ascii_lowercase() {
            'p' => Self::Pawn,
            'n' => Self::Knight,
            'b' => Self::Bishop,
            'r' => Self::Rook,
            'q' => Self::Queen,
            'k' => Self::King,
            _ => bail!("Invalid piece type!")
        })
    }
}

impl Display for PieceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let letter = match self {
            Self::Pawn => "p",
            Self::Knight => "n",
            Self::Bishop => "b",
            Self::Rook => "r",
            Self::Queen => "q",
            Self::King => "k"
        };

        write!(f, "{letter}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Square(pub u8);

impl Square {
    pub fn new(rank: u8, file: u8) -> Result<Self> {
        if rank > 7 || file > 7 { bail!("Square coordinates are out of bounds!") }

        Ok(Self(rank * 8 + file))
    }

    pub fn rank(&self) -> u8 { self.0 / 8 }
    pub fn file(&self) -> u8 { self.0 % 8 }

    pub fn offset(&self, drank: i8, dfile: i8) -> Option<Self> {
        let r = u8::try_from(self.rank() as i16 + drank as i16).ok()?;
        let f = u8::try_from(self.file() as i16 + dfile as i16).ok()?;

        if r > 7 || f > 7 { return None }

        Some(Self(r * 8 + f))
    }
}

impl TryFrom<&str> for Square {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self> {
        let mut chars = value.chars();

        let file = chars.next().ok_or(anyhow!("Invalid square file!"))?;
        let rank = chars.next().ok_or(anyhow!("Invalid square rank!"))?;

        if !('a'..='h').contains(&file) { bail!("Invalid square file!") }
        if !('1'..='8').contains(&rank) { bail!("Invalid square rank!") }

        let r = rank as u8 - b'1';
        let f = file as u8 - b'a';

        Ok(Self(r * 8 + f))
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rank = (self.rank() + b'1') as char;
        let file = (self.file() + b'a') as char;

        write!(f, "{file}{rank}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CastlingRights {
    pub white: [bool; 2],
    pub black: [bool; 2]
}

impl TryFrom<&str> for CastlingRights {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self> {
        let mut chars = value.chars();
        let mut rights = Self::default();

        while let Some(c) = chars.next() {
            match c {
                'k' => rights.black[0] = true,
                'q' => rights.black[1] = true,
                'K' => rights.white[0] = true,
                'Q' => rights.white[1] = true,
                '-' => {
                    if rights != Self::default() || chars.next().is_some() { bail!("Invalid castling rights!") }
                    return Ok(Self::default());
                },

                _ => bail!("Invalid castling rights!")
            }
        }

        Ok(rights)
    }
}

impl Display for CastlingRights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();

        if *self == Self::default() { return write!(f, "-") }

        let white = self.white;
        let black = self.black;
        if white[0] { s += "K" }
        if white[1] { s += "Q" }
        if black[0] { s += "k" }
        if black[1] { s += "q" }

        write!(f, "{s}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub src: Square,
    pub dest: Square,
    pub promotion: Option<PieceType>
}

impl TryFrom<&str> for Move {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self> {
        if !value.is_ascii() { bail!("Move data is not ASCII!") }

        let len = value.len();
        if len != 4 && len != 5 { bail!("Invalid move data!") }

        let src = Square::try_from(&value[0..2])?;
        let dest = Square::try_from(&value[2..4])?;

        if value.len() == 4 { return Ok(Self { src, dest, promotion: None }) }

        let c = value.chars().nth(4).ok_or(anyhow!("Invalid promotion data"))?;
        let promotion = Some(PieceType::try_from(c)?);

        Ok(Self { src, dest, promotion })
    }
}

impl Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.src, self.dest)?;

        if let Some(p) = self.promotion { write!(f, "{p}")? }

        Ok(())
    }
}

pub enum GameStatus {
    Playing,
    Stalemate,
    Checkmate(Color)
}
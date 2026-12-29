use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;
use macroquad::prelude::*;

use crate::board::{Board, Color as PColor, GameStatus, STARTPOS_FEN};
use crate::uci::UCIEngine;

mod board;
mod fen;
mod assets;
mod movegen;
mod uci;

#[derive(Debug, Clone, clap::Parser)]
struct Args {
    engine_white: PathBuf,
    engine_black: PathBuf,
    white_depth: u8,
    black_depth: u8,
    games: u8,
}

#[macroquad::main("Chess Arena")]
async fn main() -> Result<()> {
    let args = Args::parse();
    assets::load_assets()?;

    let mut engine_one = UCIEngine::new(args.engine_white)?;
    let mut engine_two = UCIEngine::new(args.engine_black)?;

    let one_depth = args.white_depth;
    let two_depth = args.black_depth;

    for i in 0..args.games {
        let mut board = Board::startpos();
        let mut moves = Vec::new();

        let ((white, white_depth), (black, black_depth)) = match i % 2 {
            0 => ((&mut engine_one, one_depth), (&mut engine_two, two_depth)),
            1 => ((&mut engine_two, two_depth), (&mut engine_one, one_depth)),
            _ => unreachable!()
        };

        loop {
            let width = screen_width();
            let height = screen_height();

            let board_size = width.min(height) * 0.9;

            let x_offset = (width - board_size) / 2.0;
            let y_offset = (height - board_size) / 2.0;

            let (engine, depth) = match board.turn {
                PColor::White => (&mut *white, white_depth),
                PColor::Black => (&mut *black, black_depth)
            };

            let mov = engine.bestmove(STARTPOS_FEN, &moves, depth)?;
            moves.push(mov);
            board.make_move(mov)?;

            let shown_at = Instant::now();

            while shown_at.elapsed() < Duration::from_millis(1) {                
                clear_background(BLACK);
                board.draw((x_offset, y_offset), board_size).await;
                next_frame().await;
            }

            match board.game_status() {
                GameStatus::Playing => {},
                GameStatus::Stalemate => {
                    println!("Draw! Stalemate!");
                    break
                },

                GameStatus::Checkmate(c) => {
                    println!("{} wins! Checkmate!", c.opposite());
                    break
                }
            }
        }
    }

    Ok(())
}

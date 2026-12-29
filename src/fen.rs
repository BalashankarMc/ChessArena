use anyhow::{Result, anyhow, bail};

use crate::board::{Board, CastlingRights, Color, Piece, Square};

pub fn from_fen(fen: &str) -> Result<Board> {
    if !fen.is_ascii() { bail!("FEN must be ASCII!") }

    let mut parts = fen.split_ascii_whitespace();
    let mut next = || { parts.next().ok_or(anyhow!("Unexpected end of stream!")) };

    let position = next()?;
    let ranks = position.split('/');

    let mut pieces = [None; 64];

    let mut i = 0;
    for rank in ranks {
        let curr_rank = 7_usize
            .checked_sub(i)
            .ok_or(anyhow!("Rank out of bounds!"))?;

        let mut curr_file = 0;
        for file in rank.chars() {
            if curr_file > 7 { bail!("File out of bounds!") }

            if file.is_ascii_digit() {
                curr_file += file.to_digit(10).unwrap() as usize
            } else {
                pieces[curr_rank * 8 + curr_file] = Some(Piece::try_from(file)?);
                curr_file += 1
            }
        }

        i += 1;
    }

    if i != 8 { bail!("Too few ranks!") }

    let piece_count = pieces
        .iter()
        .map(|x| x.is_some() as u8)
        .sum::<u8>();

    if piece_count > 32 { bail!("More than 32 pieces on the board!") }

    let mut turn_chars = next()?.chars();
    let turn_char = turn_chars.next().ok_or(anyhow!("No turn data!"))?;
    let turn = Color::try_from(turn_char)?;
    if turn_chars.next().is_some() { bail!("Invalid turn data!") }

    let castling_rights = CastlingRights::try_from(next()?)?;

    let ep_str = next()?;
    let ep_target = if ep_str != "-" { Some(Square::try_from(ep_str)?) } else { None };

    let halfmove = next()?.parse::<u32>()?;
    let fullmove = next()?.parse::<u64>()?;

    Ok(Board { pieces, turn, ep_target, castling_rights, halfmove, fullmove })
}

pub fn to_fen(board: &Board) -> String {
    let mut fen = String::new();

    for rank in (0..8).rev() {
        let mut run = 0;
        for file in 0..8 {
            let square = Square::new(rank, file).unwrap();

            if let Some(piece) = board[square] {
                if run > 0 {
                    fen += &run.to_string();
                    run = 0;
                }
                
                fen += &piece.to_string();
            } else { run += 1 }
        }

        if run > 0 { fen += &run.to_string() }
        if rank != 0 { fen += "/" };
    }

    fen += &format!(" {}", board.turn);
    fen += &format!(" {}", board.castling_rights);

    if let Some(square) = board.ep_target {
        fen += &format!(" {}", square)
    } else { fen += " -" }

    fen += &format!(" {}", board.halfmove);
    fen += &format!(" {}", board.fullmove);

    fen
}
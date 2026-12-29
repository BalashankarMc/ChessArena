use crate::board::{Board, Color, Move, PieceType, Square};

const KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (2, 1), (2, -1), (1, 2), (1, -2),
    (-2, 1), (-2, -1), (-1, 2), (-1, -2)
];

const KING_OFFSETS: [(i8, i8); 8] = [
    (1, 1), (1, 0), (1, -1),
    (0, -1), (0, 1),
    (-1, 1), (-1, 0), (-1, -1)
];

const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const ROOK_DIRS: [(i8, i8); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

pub fn pawn_moves(board: &Board, src: Square, color: Color) -> Vec<Move> {
    let mut moves = Vec::new();
    let pawn_dir = (color as i8 * -2) + 1;

    let promo_rank = (color as i8 - 1) * -7;
    let homerank = (color as u8 * 5) + 1;
    if src.rank() == homerank {
        // Add double push
        let mut ok_so_far = true;
        for offset in [pawn_dir, pawn_dir * 2] {
            let square = src.offset(offset, 0).unwrap();
            if board[square].is_some() { ok_so_far = false }
        }

        let dest = src.offset(pawn_dir * 2, 0).unwrap();
        if ok_so_far { moves.push(Move { src, dest, promotion: None }) }
    }

    let dest = src.offset(pawn_dir, 0).unwrap();

    if board[dest].is_none() {
        if dest.rank() as i8 == promo_rank {
            for kind in [PieceType::Knight, PieceType::Bishop, PieceType::Rook, PieceType::Queen] {
                moves.push(Move { src, dest, promotion: Some(kind) })
            }
        } else { moves.push(Move { src, dest, promotion: None }) }
    }

    // Captures & En Passant

    let offsets = [(pawn_dir, 1), (pawn_dir, -1)];

    for (drank, dfile) in offsets {
        let Some(square) = src.offset(drank, dfile) else { continue };
        if board[square].is_some_and(|p| p.color != color) {
            if square.rank() as i8 == promo_rank {
                for kind in [PieceType::Knight, PieceType::Bishop, PieceType::Rook, PieceType::Queen] {
                    moves.push(Move { src, dest: square, promotion: Some(kind) })
                }
            } else { moves.push(Move { src, dest: square, promotion: None }) }
        }

        if board.ep_target == Some(square) { moves.push(Move { src, dest: square, promotion: None }) }
    }

    moves
}

fn step_moves(board: &Board, src: Square, offsets: [(i8, i8); 8], color: Color) -> Vec<Move> {
    let mut moves = Vec::new();

    for (drank, dfile) in offsets {
        let Some(dest)= src.offset(drank, dfile) else { continue };
        if board[dest].is_none_or(|p| p.color != color) {
            moves.push(Move { src, dest, promotion: None });
        }
    }

    moves
}

pub fn knight_moves(board: &Board, src: Square, color: Color) -> Vec<Move> { step_moves(board, src, KNIGHT_OFFSETS, color) }

fn castling_moves(board: &Board, src: Square, color: Color, moves: &mut Vec<Move>) {
    let rights = match color {
        Color::White => board.castling_rights.white,
        Color::Black => board.castling_rights.black
    };

    let king_home = (color as u8 * 56) + 4;

    if !rights[0] && !rights[1] { return }
    if src.0 != king_home { return }

    if rights[0] {
        let offsets = [(0, 1), (0, 2)];
        let mut ok_so_far = true;

        for (drank, dfile) in offsets {
            let square = src.offset(drank, dfile).unwrap();

            if board.is_attacked(square, color.opposite()) { ok_so_far = false }
        }

        if ok_so_far { moves.push(Move { src, dest: src.offset(0, 2).unwrap(), promotion: None }) }
    }

    if rights[1] {
        let offsets = [(0, -1), (0, -2)];
        let mut ok_so_far = true;

        for (drank, dfile) in offsets {
            let square = src.offset(drank, dfile).unwrap();

            if board.is_attacked(square, color.opposite()) { ok_so_far = false }
        }

        if ok_so_far { moves.push(Move { src, dest: src.offset(0, -2).unwrap(), promotion: None }) }
    }
}

pub fn king_moves(board: &Board, src: Square, color: Color) -> Vec<Move> {
    let mut moves = step_moves(board, src, KING_OFFSETS, color);
    castling_moves(board, src, color, &mut moves);
    moves
}

fn slider_moves(board: &Board, src: Square, dirs: [(i8, i8); 4], color: Color) -> Vec<Move> {
    let mut moves = Vec::new();
    for (drank, dfile) in dirs {
        let mut curr = src;
        while let Some(s) = curr.offset(drank, dfile) {
            if let Some(p) = board[s] {
                if p.color == color { break } else {
                    moves.push(Move { src, dest: s, promotion: None });
                    break
                }
            }

            moves.push(Move { src, dest: s, promotion: None });
            curr = s;
        }
    }

    moves
}

pub fn bishop_moves(board: &Board, src: Square, color: Color) -> Vec<Move> { slider_moves(board, src, BISHOP_DIRS, color) }
pub fn rook_moves(board: &Board, src: Square, color: Color) -> Vec<Move> { slider_moves(board, src, ROOK_DIRS, color) }

pub fn queen_moves(board: &Board, src: Square, color: Color) -> Vec<Move> {
    let mut moves = bishop_moves(board, src, color);
    moves.extend(rook_moves(board, src, color));
    moves
}

pub fn legal_moves(board: &Board, src: Square, color: Color) -> Vec<Move> {
    let Some(piece) = board[src] else { return Vec::new() };

    let moves = match piece.kind {
        PieceType::Pawn => pawn_moves(board, src, color),
        PieceType::Knight => knight_moves(board, src, color),
        PieceType::Bishop => bishop_moves(board, src, color),
        PieceType::Rook => rook_moves(board, src, color),
        PieceType::Queen => queen_moves(board, src, color),
        PieceType::King => king_moves(board, src, color)
    };

    let mut legal_moves = Vec::new();

    for mov in moves {
        let mut b = board.clone();
        b.apply_move(mov);
        if b.is_checked(color) { continue }

        legal_moves.push(mov);
    }

    legal_moves
}
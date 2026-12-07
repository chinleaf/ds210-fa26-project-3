//! Your agent. Checkpoint 2 is the search; checkpoint 3 is the heuristic.

use std::time::Duration;

use crate::agent::Agent;
use crate::board::{Board, Cell, Position};
use crate::player::Player;

/// The type of a heuristic: any function that looks at a board and returns a score from
/// X's point of view. `score_only` and `my_heuristic` below both have this type.
pub type Heuristic = fn(&Board) -> i32;

/// What your agent is called in standings. Change this when you enter the tournament:
/// letters, digits and underscores only, up to 20 characters.
pub const AGENT_NAME: &str = "6767";

pub struct Minimax {
    /// How many moves ahead to look. `usize::MAX` means all the way to the end.
    max_depth: usize,
    /// What this agent calls itself in standings.
    label: String,
    /// How to guess at a position it didn't finish searching.
    heuristic: Heuristic,
}

impl Minimax {
    /// Searches every line of play to the end of the game. Fine on 3x3, hopeless on 5x5.
    pub fn new() -> Minimax {
        Minimax { max_depth: usize::MAX, label: String::from(AGENT_NAME), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with `my_heuristic`. Depth 1 looks at each
    /// legal move and nothing further, which with `score_only` is exactly what `Greedy` does.
    pub fn with_depth(depth: usize) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{AGENT_NAME}(depth {depth})"), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with the function you pass. Give it a
    /// name, so you can tell two versions apart in the standings.
    ///
    /// ```ignore
    /// let agent = Minimax::with_heuristic(4, "score only", score_only);
    /// ```
    pub fn with_heuristic(depth: usize, label: &str, heuristic: Heuristic) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{label}(depth {depth})"), heuristic }
    }

    /// The best score the player to move can force from `board`, looking `depth` moves
    /// ahead. Scores are from X's point of view: X picks the biggest, O the smallest.
    fn search(&self, board: &mut Board, depth: usize) -> i32 {    
        // Checkpoint 2. The recursive part.
        //   1. If the game is over, the score is `board.score()`. Nothing to search.
        //   2. If `depth` is 0, you have looked as far as you're allowed. Return the
        //      agent's guess: `(self.heuristic)(board)`. The parentheses around
        //      `self.heuristic` say "the function stored in this field", and the second
        //      pair calls it.
        //   3. Otherwise, for every legal move: apply it, call `search` on the result with
        //      one less depth, and undo it. X keeps the biggest score it sees, O the
        //      smallest. That is the whole algorithm.
        // `board.to_move()` tells you whose turn it is at this point in the search.


	// Base case: the game has ended
        if board.is_over() {
            return board.score();
        }

        // Depth limit: estimate the board's value
        if depth == 0 {
            return (self.heuristic)(board);
        }

        let maximizing = board.to_move() == Player::X;

        let mut best_score = if maximizing {
            i32::MIN
        } else {
            i32::MAX
        };

        for position in board.moves() {
            board.apply_move(position);

            let score = self.search(board, depth - 1);

            board.undo();

            if maximizing {
                best_score = best_score.max(score);
            } else {
                best_score = best_score.min(score);
            }
        }

        best_score
    }	
		
}

impl Agent for Minimax {
    fn name(&self) -> String {
        self.label.clone()
    }

    fn choose_move(&self, board: &Board, _time_limit: Duration) -> Position {
        // Checkpoint 2. Same loop as `search`, except you keep the move, not just the score.
        // `board` is borrowed, so clone it first to have one you can apply moves to.
        // Applying a move here is the first level of the search, so call `search` with
        // `self.max_depth - 1`. The constructors make sure `max_depth` is at least 1.
        let mut board = board.clone();

        let maximizing = board.to_move() == Player::X;

        let mut best_score = if maximizing {
            i32::MIN
        } else {
            i32::MAX
        };

        let mut best_move = None;

        for position in board.moves() {
            board.apply_move(position);

            let score = self.search(&mut board, self.max_depth - 1);

            board.undo();

            let is_better = if maximizing {
                score > best_score
            } else {
                score < best_score
            };

            if is_better {
                best_score = score;
                best_move = Some(position);
            }
        }

        best_move.expect("No legal moves available")
    }
}

/// The simplest heuristic: who is ahead right now. Ours, kept so you have something to
/// measure yours against.
pub fn my_heuristic(board: &Board) -> i32 {
    let mut score = board.score() * 3;
    let size = board.size();

    let directions: [(isize, isize); 4] = [
        (0, 1),
        (1, 0),
        (1, 1),
        (1, -1),
    ];

    for row in 0..size {
        for col in 0..size {
            for (dr, dc) in directions {

                // Convert coordinates to signed integers
                let r = row as isize;
                let c = col as isize;

                // Calculate coordinates of the third cell
                let end_row = r + 2 * dr;
                let end_col = c + 2 * dc;

                // Check boundaries
                if end_row < 0
                    || end_col < 0
                    || end_row >= size as isize
                    || end_col >= size as isize
                {
                    continue;
                }

                // Access the three cells
                let cells = [
                    board.cell(row, col),
                    board.cell(
                        (r + dr) as usize,
                        (c + dc) as usize,
                    ),
                    board.cell(
                        end_row as usize,
                        end_col as usize,
                    ),
                ];

                // Initialize counters
                let mut x_count = 0;
                let mut o_count = 0;
                let mut empty_count = 0;

                // Count symbols
                for cell in cells {
                    match cell {
                        Cell::X => x_count += 1,
                        Cell::O => o_count += 1,
                        Cell::Empty => empty_count += 1,
                        Cell::Wall => {},
                    }
                }

                // Evaluate partial runs
                if x_count == 2 && empty_count == 1 {
                    score += 2;
                } else if x_count == 1 && empty_count == 2 {
                    score += 1;
                } else if o_count == 2 && empty_count == 1 {
                    score -= 2;
                } else if o_count == 1 && empty_count == 2 {
                    score -= 1;
                }
            }
        }
    }

    score
}

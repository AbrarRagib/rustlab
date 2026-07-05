//! HARD BACKTRACKING PROBLEMS — try, recurse, undo.
//! The universal template:
//!   1. choose a candidate  2. recurse  3. UNDO the choice (backtrack)

/// #52 N-Queens II — count all placements of n non-attacking queens.
/// O(1) attack checks using three boolean arrays: columns and the two
/// diagonal families (row+col is constant on ↗ diagonals, row-col on ↘).
pub fn n_queens_count(n: usize) -> usize {
    fn solve(
        row: usize,
        n: usize,
        cols: &mut [bool],
        diag1: &mut [bool], // ↗ diagonals: index row + col
        diag2: &mut [bool], // ↘ diagonals: index row - col + (n-1)
    ) -> usize {
        if row == n {
            return 1; // every row filled — a valid arrangement
        }
        let mut count = 0;
        for col in 0..n {
            let (d1, d2) = (row + col, row + n - 1 - col);
            if cols[col] || diag1[d1] || diag2[d2] {
                continue; // attacked — prune this branch
            }
            cols[col] = true; diag1[d1] = true; diag2[d2] = true;   // choose
            count += solve(row + 1, n, cols, diag1, diag2);          // recurse
            cols[col] = false; diag1[d1] = false; diag2[d2] = false; // undo
        }
        count
    }
    if n == 0 { return 1; }
    solve(0, n, &mut vec![false; n], &mut vec![false; 2 * n], &mut vec![false; 2 * n])
}

/// #51 N-Queens — return ONE valid board as strings ("..Q." rows).
pub fn n_queens_one_solution(n: usize) -> Option<Vec<String>> {
    fn solve(row: usize, n: usize, queens: &mut Vec<usize>) -> bool {
        if row == n { return true; }
        'cols: for col in 0..n {
            for (r, &c) in queens.iter().enumerate() {
                // same column, or same diagonal (|Δrow| == |Δcol|)
                if c == col || (row - r) == col.abs_diff(c) {
                    continue 'cols;
                }
            }
            queens.push(col);
            if solve(row + 1, n, queens) { return true; }
            queens.pop(); // backtrack
        }
        false
    }
    let mut queens = Vec::with_capacity(n);
    solve(0, n, &mut queens).then(|| {
        queens
            .iter()
            .map(|&c| {
                let mut row = vec!['.'; n];
                row[c] = 'Q';
                row.into_iter().collect()
            })
            .collect()
    })
}

/// #37 Sudoku Solver — classic constraint backtracking on a 9×9 grid.
/// 0 = empty cell. Returns true and fills the board if solvable.
pub fn solve_sudoku(board: &mut [[u8; 9]; 9]) -> bool {
    fn is_valid(board: &[[u8; 9]; 9], r: usize, c: usize, d: u8) -> bool {
        for i in 0..9 {
            if board[r][i] == d || board[i][c] == d {
                return false;
            }
        }
        let (br, bc) = (r / 3 * 3, c / 3 * 3); // top-left of the 3×3 box
        for i in 0..3 {
            for j in 0..3 {
                if board[br + i][bc + j] == d {
                    return false;
                }
            }
        }
        true
    }

    for r in 0..9 {
        for c in 0..9 {
            if board[r][c] != 0 {
                continue;
            }
            for d in 1..=9 {
                if is_valid(board, r, c, d) {
                    board[r][c] = d;                       // choose
                    if solve_sudoku(board) { return true; } // recurse
                    board[r][c] = 0;                        // undo
                }
            }
            return false; // no digit fits this empty cell — dead end
        }
    }
    true // no empty cells left
}

/// #79 Word Search — does `word` exist in the grid via adjacent cells
/// (up/down/left/right), each cell used at most once?
/// Visited cells are temporarily blanked out — the undo step restores them.
pub fn word_search(board: &[Vec<char>], word: &str) -> bool {
    let word: Vec<char> = word.chars().collect();
    if word.is_empty() { return true; }
    let mut grid: Vec<Vec<char>> = board.to_vec();
    let (rows, cols) = (grid.len(), grid.first().map_or(0, Vec::len));

    fn dfs(grid: &mut [Vec<char>], r: usize, c: usize, word: &[char], k: usize) -> bool {
        if grid[r][c] != word[k] { return false; }
        if k + 1 == word.len() { return true; }

        let saved = grid[r][c];
        grid[r][c] = '\0'; // mark visited (choose)
        let mut found = false;
        if r + 1 < grid.len()    { found |= dfs(grid, r + 1, c, word, k + 1); }
        if !found && c + 1 < grid[0].len() { found |= dfs(grid, r, c + 1, word, k + 1); }
        if !found && r > 0       { found |= dfs(grid, r - 1, c, word, k + 1); }
        if !found && c > 0       { found |= dfs(grid, r, c - 1, word, k + 1); }
        grid[r][c] = saved; // restore (undo)
        found
    }

    for r in 0..rows {
        for c in 0..cols {
            if dfs(&mut grid, r, c, &word, 0) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queens_counts() {
        assert_eq!(n_queens_count(1), 1);
        assert_eq!(n_queens_count(2), 0);
        assert_eq!(n_queens_count(3), 0);
        assert_eq!(n_queens_count(4), 2);
        assert_eq!(n_queens_count(8), 92); // the famous answer
    }

    #[test]
    fn queens_board_is_valid() {
        let board = n_queens_one_solution(6).expect("6-queens has solutions");
        assert_eq!(board.len(), 6);
        let cols: Vec<usize> = board.iter().map(|r| r.find('Q').unwrap()).collect();
        // pairwise: no shared column, no shared diagonal
        for i in 0..6 {
            for j in i + 1..6 {
                assert_ne!(cols[i], cols[j]);
                assert_ne!(j - i, cols[i].abs_diff(cols[j]));
            }
        }
        assert!(n_queens_one_solution(2).is_none());
    }

    #[test]
    fn sudoku_solves() {
        let mut b: [[u8; 9]; 9] = [
            [5, 3, 0, 0, 7, 0, 0, 0, 0],
            [6, 0, 0, 1, 9, 5, 0, 0, 0],
            [0, 9, 8, 0, 0, 0, 0, 6, 0],
            [8, 0, 0, 0, 6, 0, 0, 0, 3],
            [4, 0, 0, 8, 0, 3, 0, 0, 1],
            [7, 0, 0, 0, 2, 0, 0, 0, 6],
            [0, 6, 0, 0, 0, 0, 2, 8, 0],
            [0, 0, 0, 4, 1, 9, 0, 0, 5],
            [0, 0, 0, 0, 8, 0, 0, 7, 9],
        ];
        assert!(solve_sudoku(&mut b));
        // Verify: every row, column, and box holds digits 1..=9 exactly once.
        let full: u16 = 0b11_1111_1110; // bits 1..=9 set
        for i in 0..9 {
            let row: u16 = (0..9).map(|j| 1u16 << b[i][j]).sum();
            let col: u16 = (0..9).map(|j| 1u16 << b[j][i]).sum();
            assert_eq!(row, full);
            assert_eq!(col, full);
        }
        for br in (0..9).step_by(3) {
            for bc in (0..9).step_by(3) {
                let boxsum: u16 = (0..9).map(|k| 1u16 << b[br + k / 3][bc + k % 3]).sum();
                assert_eq!(boxsum, full);
            }
        }
    }

    #[test]
    fn word_search_cases() {
        let grid = vec![
            vec!['A', 'B', 'C', 'E'],
            vec!['S', 'F', 'C', 'S'],
            vec!['A', 'D', 'E', 'E'],
        ];
        assert!(word_search(&grid, "ABCCED"));
        assert!(word_search(&grid, "SEE"));
        assert!(!word_search(&grid, "ABCB")); // would reuse a cell
    }
}

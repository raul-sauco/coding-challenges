// 1267. Count Servers that Communicate
// 🟠 Medium
//
// https://leetcode.com/problems/count-servers-that-communicate/
//
// Tags: Array - Depth-First Search - Breadth-First Search - Union-Find - Matrix - Counting

struct Solution;
impl Solution {
    /// Iterate twice over the entire matrix, the first time count the number of servers in each row
    /// and column, the second time, for each server, if there are any other servers in its row or
    /// column, add it to the connected servers count.
    ///
    /// Time complexity: O(mxn) - We visit every element in the grid twice
    /// Space complexity: O(m+n) - We store the count of elements in rows and columns
    ///
    /// Runtime 1 ms Beats 75%
    /// Memory 2.50 MB Beats 87%
    pub fn count_servers(grid: Vec<Vec<i32>>) -> i32 {
        let (num_rows, num_cols) = (grid.len(), grid[0].len());
        let (mut rows, mut cols) = (vec![0; num_rows], vec![0; num_cols]);
        for (i, row) in grid.iter().enumerate() {
            for (j, val) in row.iter().enumerate() {
                if *val == 1 {
                    rows[i] += 1;
                    cols[j] += 1;
                }
            }
        }
        let mut connected = 0;
        for i in 0..num_rows {
            for j in 0..num_cols {
                if grid[i][j] == 1 && (rows[i] > 1 || cols[j] > 1) {
                    connected += 1;
                }
            }
        }
        connected
    }
}

// Tests.
fn main() {
    let tests = [
        (vec![vec![1, 0], vec![0, 1]], 0),
        (vec![vec![1, 0], vec![1, 1]], 3),
        (
            vec![
                vec![1, 1, 0, 0],
                vec![0, 0, 1, 0],
                vec![0, 0, 1, 0],
                vec![0, 0, 0, 1],
            ],
            4,
        ),
    ];
    println!("\n\x1b[92m» Running {} tests...\x1b[0m", tests.len());
    let mut success = 0;
    for (i, t) in tests.iter().enumerate() {
        let res = Solution::count_servers(t.0.clone());
        if res == t.1 {
            success += 1;
            println!("\x1b[92m✔\x1b[95m Test {} passed!\x1b[0m", i);
        } else {
            println!(
                "\x1b[31mx\x1b[95m Test {} failed expected: {:?} but got {}!!\x1b[0m",
                i, t.1, res
            );
        }
    }
    println!();
    if success == tests.len() {
        println!("\x1b[30;42m✔ All tests passed!\x1b[0m")
    } else if success == 0 {
        println!("\x1b[31mx \x1b[41;37mAll tests failed!\x1b[0m")
    } else {
        println!(
            "\x1b[31mx\x1b[95m {} tests failed!\x1b[0m",
            tests.len() - success
        )
    }
}

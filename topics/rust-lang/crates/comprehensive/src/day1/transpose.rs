//! Exercise: Nested Arrays
//!
//! Arrays can contain other arrays:
//! ```
//! let array = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
//! ```
//!
//! What is the type of this variable?
//!
//! Use an array such as the above to write a function `transpose` that transposes
//! a matrix (turns rows into columns):
//!
//! ```txt
//!           ⎛⎡1 2 3⎤⎞    ⎡1 4 7⎤
//! transpose ||4 5 6|| == |2 5 8|
//!           ⎝⎣7 8 9⎦⎠    ⎣3 6 9⎦
//! ```
//!
//! This function only operates on 3x3 matrices.

#![allow(unused)]

fn transpose(matrix: [[i32; 3]; 3]) -> [[i32; 3]; 3] {
    let mut transposed = [[0; 3]; 3];

    for i in 0..3 {
        for j in 0..3 {
            transposed[i][j] = matrix[j][i];
        }
    }

    transposed
}

#[test]
fn test_transpose() {
    let matrix = [
        [101, 102, 103],
        [201, 202, 203],
        [301, 302, 303],
    ];
    let transposed = transpose(matrix);
    assert_eq!(transposed, [
        [101, 201, 301],
        [102, 202, 302],
        [103, 203, 303],
    ]);
}

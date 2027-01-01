//! Exercise: Geometry
//!
//! We will create a few utility function for 3-dimensional geometry, representing
//! a point as `[f64; 3]`.

#![allow(unused)]

// Calculate the magnitude of a vector by summing the squares of its coordinates
// and taking the square root. Use the `sqrt()` method to calculate the square
// root, like `v.sqrt()`.
fn magnitude(point: &[f64; 3]) -> f64 {
    point.iter().map(|x| x * x).sum::<f64>().sqrt()
}

// Normalize a vector by calculating its magnitude and dividing all of its
// coordinates by that magnitude.
fn normalize(point: &mut [f64; 3]) {
    let mag = magnitude(point);
    point.iter_mut().for_each(|x| *x /= mag);
}

#[test]
fn test_geometry() {
    assert_eq!(magnitude(&[0.0, 1.0, 0.0]), 1.0);

    let mut v = [1.0, 2.0, 9.0];
    let mag = magnitude(&v);
    normalize(&mut v);
    assert_eq!(v, [1.0 / mag, 2.0 / mag, 9.0 / mag]);
}

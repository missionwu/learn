//! Exercise: Expression Evaluation
//!
//! Let's write a simple recursive evaluator for arithmetic expressions.
//!
//! An example of a small arithmetic expression could be `10 + 20`, which evaluates
//! to `30`. We can represent the expression as a tree:
//! ```txt
//!     +
//!   /   \
//!  10   20
//! ```
//!
//! A bigger and more complex expression would be `(10 * 9) + ((3 - 4) * 5)`,
//! which evaluates to `85`. We represent this as a much bigger tree:
//! ```txt
//!                    +
//!               /          \
//!              *            *
//!            /   \        /   \
//!           10    9      -     5
//!                       / \
//!                      3   4
//! ```

#![allow(unused)]

/// An operation to perform on two subexpressions.
#[derive(Debug)]
enum Operation {
    Add,
    Sub,
    Mul,
    Div,
}

/// An expression, in tree form.
#[derive(Debug)]
enum Expression {
    /// An operation on two subexpressions.
    Op { op: Operation, left: Box<Expression>, right: Box<Expression> },

    /// A literal value
    Value(i64),
}

fn eval(e: Expression) -> i64 {
    match e {
        Expression::Value(n) => n,
        Expression::Op { op, left, right } => {
            let left = eval(*left);
            let right = eval(*right);
            match op {
                Operation::Add => left + right,
                Operation::Sub => left - right,
                Operation::Mul => left * right,
                Operation::Div if right == 0 => panic!("Dividing by zero!"),
                Operation::Div => left / right,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value() {
        assert_eq!(eval(Expression::Value(19)), 19);
    }

    #[test]
    fn test_sum() {
        assert_eq!(
            eval(Expression::Op {
                op: Operation::Add,
                left: Box::new(Expression::Value(10)),
                right: Box::new(Expression::Value(20)),
            }),
            30
        );
    }

    #[test]
    fn test_recursion() {
        let term1 = Expression::Op {
            op: Operation::Mul,
            left: Box::new(Expression::Value(10)),
            right: Box::new(Expression::Value(9)),
        };
        let term2 = Expression::Op {
            op: Operation::Mul,
            left: Box::new(Expression::Op {
                op: Operation::Sub,
                left: Box::new(Expression::Value(3)),
                right: Box::new(Expression::Value(4)),
            }),
            right: Box::new(Expression::Value(5)),
        };
        assert_eq!(
            eval(Expression::Op {
                op: Operation::Add,
                left: Box::new(term1),
                right: Box::new(term2),
            }),
            85
        );
    }

    #[test]
    fn test_zeros() {
        assert_eq!(
            eval(Expression::Op {
                op: Operation::Add,
                left: Box::new(Expression::Value(0)),
                right: Box::new(Expression::Value(0))
            }),
            0
        );
        assert_eq!(
            eval(Expression::Op {
                op: Operation::Mul,
                left: Box::new(Expression::Value(0)),
                right: Box::new(Expression::Value(0))
            }),
            0
        );
        assert_eq!(
            eval(Expression::Op {
                op: Operation::Sub,
                left: Box::new(Expression::Value(0)),
                right: Box::new(Expression::Value(0))
            }),
            0
        );
    }

    #[test]
    fn test_div() {
        assert_eq!(
            eval(Expression::Op {
                op: Operation::Div,
                left: Box::new(Expression::Value(10)),
                right: Box::new(Expression::Value(2)),
            }),
            5
        )
    }

    #[test]
    #[should_panic]
    fn test_div_by_zero() {
        eval(Expression::Op {
            op: Operation::Div,
            left: Box::new(Expression::Value(10)),
            right: Box::new(Expression::Value(0)),
        });
    }
}

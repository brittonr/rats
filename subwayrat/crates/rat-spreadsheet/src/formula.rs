//! Formula engine: parsing, evaluation, and dependency tracking.
//!
//! Formulas start with `=` and support arithmetic operators, cell references,
//! range references, and function calls. The public API is re-exported from
//! focused modules so each implementation unit stays small and bounded.

mod ast;
mod deps;
mod engine;
mod registry;
mod scan;
mod span;
mod syntax;

pub use ast::{Expr, Op};
pub use deps::DependencyGraph;
pub use engine::{evaluate, evaluate_with_registry};
pub use registry::FunctionRegistry;
pub use syntax::parse;

/// Grid access required by the formula evaluator.
pub trait Grid {
    fn get(&self, addr: crate::cell::CellAddr) -> &crate::cell::CellValue;
}

#[cfg(test)]
#[path = "formula/tests/mod.rs"]
mod tests;

#[cfg(test)]
mod lane_evaluation;

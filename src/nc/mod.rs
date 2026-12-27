// src/nc/mod.rs

pub mod generator;
pub mod instructions;
pub mod ir;
pub mod parse;

pub use ir::{NCLowerer, NCOp, NCProgram};
pub use parse::{parse_nc_text, NcParseError};

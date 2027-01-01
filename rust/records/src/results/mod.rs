//! Every result, by number, a file for each hundred.

mod from_001;
mod from_101;
mod from_201;
mod from_301;
mod from_401;
mod from_501;

use crate::result::Result;

pub const ALL: &[&[Result]] = &[from_001::ROWS, from_101::ROWS, from_201::ROWS, from_301::ROWS, from_401::ROWS, from_501::ROWS];

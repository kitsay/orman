// Note: This file is semi ai generated.
use std::{error::Error, path::PathBuf};

use crate::daemonize::Orman;

impl Orman {
    /// Turns the provided string into clean path by removing the double quote or `\`. 
    /// Then, expands the clean path's enviromental varaibles so that Rust's naive path lib don't produce ambigious file not found error even when path exists and is valid.
    pub fn expand_path(raw: &str) -> Result<PathBuf, Box<dyn Error>> {
        // Written by Kitsay: 
        //
        // .trim() -> remove whitespace
        //
        // .trim_matches -> remove prefixes and suffixes 
        //  that match the provided pattern
        // 
        let s = raw.trim().trim_matches(|c| c == '"' || c == '\'');
        // fill in ~ and $VAR, and fail if a variable is missing
        let expanded = shellexpand::full(s)?;
        Ok(PathBuf::from(expanded.as_ref()))
    }
}

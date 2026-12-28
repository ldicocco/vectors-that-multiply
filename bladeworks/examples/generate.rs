//! Writes `src/generated.rs`, the products of Volume 4, Chapter 3.
//!
//! Run with: `cargo run --example generate`

use std::path::Path;
use std::{fs, io};

use bladeworks::symbolic;

fn main() -> io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated.rs");
    fs::write(&path, symbolic::source())?;
    println!("wrote {}", path.display());
    Ok(())
}

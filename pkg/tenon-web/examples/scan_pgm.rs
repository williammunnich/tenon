//! scan_pgm.rs: a developer check that the QR reader can read real PDF pages.
//!
//! Project: tenon (fork of paperback).
//!
//! Usage:
//!   pdftoppm -gray -r 150 some_document.pdf page      (makes page-1.pgm ...)
//!   cargo run -p tenon-web --example scan_pgm -- page-*.pgm
//!
//! It reads each picture, looks for QR codes with the same code the web app
//! uses, feeds what it finds into a `Recovery`, and prints the progress. It
//! does not recover the secret (that needs the codewords); it only proves the
//! codes on paper are readable and recognised.
//!
//! PGM is the simplest greyscale picture format: a short text header, then
//! one byte per pixel. Reading it by hand avoids adding an image library.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use std::{env, fs, process::ExitCode};

use tenon_web::session::{scan_luma, Recovery};

/// Reads a binary PGM ("P5") picture.
///
/// @param bytes The file contents.
/// @return (pixels, width, height), or `None` if it is not an 8-bit P5 file.
fn read_pgm(bytes: &[u8]) -> Option<(&[u8], usize, usize)> {
    // The header is four whitespace-separated words: "P5", width, height,
    // maximum value. Exactly one whitespace byte follows, then the pixels.
    let mut position = 0;
    let mut words = Vec::new();
    while words.len() < 4 {
        while bytes.get(position)?.is_ascii_whitespace() {
            position += 1;
        }
        let start = position;
        while !bytes.get(position)?.is_ascii_whitespace() {
            position += 1;
        }
        words.push(std::str::from_utf8(&bytes[start..position]).ok()?);
    }
    if words[0] != "P5" || words[3] != "255" {
        return None;
    }
    let (width, height): (usize, usize) = (words[1].parse().ok()?, words[2].parse().ok()?);
    let pixels = bytes.get(position + 1..position + 1 + width * height)?;
    Some((pixels, width, height))
}

/// Scans every file named on the command line and prints what was found.
///
/// @return Success if at least one QR code was read, failure otherwise.
fn main() -> ExitCode {
    let mut recovery = Recovery::new();
    let mut total = 0;
    for path in env::args().skip(1) {
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) => {
                eprintln!("{}: {}", path, err);
                continue;
            }
        };
        let Some((pixels, width, height)) = read_pgm(&bytes) else {
            eprintln!("{}: not an 8-bit binary PGM file", path);
            continue;
        };
        for text in scan_luma(pixels, width, height) {
            total += 1;
            match recovery.add_text(&text) {
                Ok(result) => println!("{}: {} characters -> {:?}", path, text.len(), result),
                Err(err) => println!("{}: {} characters -> refused: {}", path, text.len(), err),
            }
        }
    }
    let status = recovery.status();
    println!(
        "{} codes read. Main document: {:?}. Shards waiting for codewords: {}.",
        total,
        status.document_id,
        status.locked_shards.len()
    );
    if total > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

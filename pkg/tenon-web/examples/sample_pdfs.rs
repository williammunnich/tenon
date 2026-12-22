//! sample_pdfs.rs: writes the PDFs of a throwaway 2-of-3 backup into a folder,
//! so the printed layout (including the recovery sheet) can be looked at.
//!
//! Project: tenon (fork of paperback).
//!
//! Usage: cargo run -p tenon-web --example sample_pdfs -- OUTPUT_FOLDER
//!
//! The secret is the fixed text "sample secret, not real". These PDFs protect
//! nothing; they exist only to check how pages look and print.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use std::{env, fs, path::Path, process::ExitCode};

use tenon_web::session::make_backup;

/// Writes `main_document.pdf` and `key_shard_1.pdf` .. `key_shard_3.pdf`.
///
/// @return Success, or failure with a message.
fn main() -> ExitCode {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("usage: sample_pdfs OUTPUT_FOLDER");
        return ExitCode::FAILURE;
    };
    let folder = Path::new(&folder);
    let backup = match make_backup(b"sample secret, not real", 2, 3, false) {
        Ok(backup) => backup,
        Err(err) => {
            eprintln!("{}", err);
            return ExitCode::FAILURE;
        }
    };
    let mut files = vec![("main_document.pdf".to_string(), &backup.main_pdf)];
    for (index, shard) in backup.shards.iter().enumerate() {
        files.push((format!("key_shard_{}.pdf", index + 1), &shard.pdf));
    }
    for (name, bytes) in files {
        if let Err(err) = fs::write(folder.join(&name), bytes) {
            eprintln!("{}: {}", name, err);
            return ExitCode::FAILURE;
        }
        eprintln!("wrote {}", name);
    }
    ExitCode::SUCCESS
}

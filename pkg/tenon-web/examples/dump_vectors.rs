//! dump_vectors.rs: prints one freshly made backup as JSON, for
//! tools/check_printed_algorithm.py.
//!
//! Project: tenon (fork of paperback).
//!
//! Usage: cargo run -p tenon-web --example dump_vectors -- QUORUM SHARDS SEALED(0|1) SECRET_TEXT
//!
//! Output (one line of JSON): the secret as hexadecimal, the text of every
//! main document QR code, and for each shard the text of its QR code and its
//! codewords. That is exactly what a person would read off the printed pages,
//! so the checker can test the printed recovery steps against a real backup.
//!
//! The secret given here is a test value. Never run this with a real secret:
//! it prints everything.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use std::{env, process::ExitCode};

use tenon_web::session::make_backup;

/// Makes a backup from the command-line arguments and prints it as JSON.
///
/// @return Success, or failure with a message if the arguments are wrong.
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let (Some(quorum), Some(shards), Some(sealed), Some(secret)) =
        (args.first(), args.get(1), args.get(2), args.get(3))
    else {
        eprintln!("usage: dump_vectors QUORUM SHARDS SEALED(0|1) SECRET_TEXT");
        return ExitCode::FAILURE;
    };
    let (Ok(quorum), Ok(shards)) = (quorum.parse(), shards.parse()) else {
        eprintln!("QUORUM and SHARDS must be whole numbers");
        return ExitCode::FAILURE;
    };
    let backup = match make_backup(secret.as_bytes(), quorum, shards, sealed == "1") {
        Ok(backup) => backup,
        Err(err) => {
            eprintln!("{}", err);
            return ExitCode::FAILURE;
        }
    };

    // Built by hand: every value is digits, lower-case words or hex, so no
    // JSON escaping is needed.
    let secret_hex: String = secret.bytes().map(|b| format!("{:02x}", b)).collect();
    let main: Vec<String> = backup
        .main_qr_payloads
        .iter()
        .map(|text| format!("\"{}\"", text))
        .collect();
    let shards: Vec<String> = backup
        .shards
        .iter()
        .map(|shard| {
            format!(
                "{{\"qr\":\"{}\",\"codewords\":\"{}\"}}",
                shard.qr_payload,
                shard.codewords.join(" ")
            )
        })
        .collect();
    println!(
        "{{\"secret_hex\":\"{}\",\"quorum\":{},\"main\":[{}],\"shards\":[{}]}}",
        secret_hex,
        backup.quorum_size,
        main.join(","),
        shards.join(",")
    );
    ExitCode::SUCCESS
}

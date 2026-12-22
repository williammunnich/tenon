//! make_example.rs: writes the worked example that lives in examples/2-of-3:
//! a 2-of-3 backup of a public example secret, plus a break-glass set, as
//! PDFs and as a file of the values printed on them.
//!
//! Project: tenon (fork of paperback).
//!
//! Usage: cargo run -p tenon-web --example make_example -- OUTPUT_FOLDER
//!        (normally run through `./build.sh example`, which also writes the
//!        page pictures and the step-by-step README)
//!
//! Files written:
//!   main_document.pdf, key_shard_1.pdf .. key_shard_3.pdf     the normal set
//!   break_glass_main_document.pdf, break_glass_key_shard.pdf  the one-holder copy
//!   values.json   two lines of JSON, one per set, in the format that
//!                 tools/check_printed_algorithm.py reads: the secret in
//!                 hexadecimal, the text of every QR code, and the codewords.
//!
//! The secret is the fixed, public text in `EXAMPLE_SECRET`. These files
//! protect nothing. Keys are random, so every run gives different pages.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use std::{env, fs, path::Path, process::ExitCode};

use tenon_web::session::{make_backup, make_break_glass, MadeBackup};

/// The secret of the example. Public on purpose.
const EXAMPLE_SECRET: &str = "correct horse battery staple";

/// Formats one set as one line of JSON, the same shape `dump_vectors` prints.
/// Built by hand: every value is digits, lower-case words or hex, so no JSON
/// escaping is needed.
///
/// @param backup The set to describe.
/// @return One line of JSON, without a line break.
fn values_line(backup: &MadeBackup) -> String {
    let secret_hex: String = EXAMPLE_SECRET
        .bytes()
        .map(|b| format!("{:02x}", b))
        .collect();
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
                "{{\"id\":\"{}\",\"qr\":\"{}\",\"codewords\":\"{}\"}}",
                shard.id,
                shard.qr_payload,
                shard.codewords.join(" ")
            )
        })
        .collect();
    format!(
        "{{\"document_id\":\"{}\",\"secret_hex\":\"{}\",\"quorum\":{},\"main\":[{}],\"shards\":[{}]}}",
        backup.document_id,
        secret_hex,
        backup.quorum_size,
        main.join(","),
        shards.join(",")
    )
}

/// Makes both sets and writes all the files.
///
/// @param folder Where to write. Must exist.
/// @return Nothing on success.
/// @throws String A message naming the step or file that failed.
fn run(folder: &Path) -> Result<(), String> {
    let normal = make_backup(EXAMPLE_SECRET.as_bytes(), 2, 3, false)?;
    let glass = make_break_glass(EXAMPLE_SECRET.as_bytes())?;

    let mut files: Vec<(String, Vec<u8>)> =
        vec![("main_document.pdf".to_string(), normal.main_pdf.clone())];
    for (index, shard) in normal.shards.iter().enumerate() {
        files.push((format!("key_shard_{}.pdf", index + 1), shard.pdf.clone()));
    }
    files.push((
        "break_glass_main_document.pdf".to_string(),
        glass.main_pdf.clone(),
    ));
    files.push((
        "break_glass_key_shard.pdf".to_string(),
        glass.shards[0].pdf.clone(),
    ));
    files.push((
        "values.json".to_string(),
        format!("{}\n{}\n", values_line(&normal), values_line(&glass)).into_bytes(),
    ));

    for (name, bytes) in files {
        fs::write(folder.join(&name), bytes).map_err(|err| format!("{}: {}", name, err))?;
        eprintln!("wrote {}", name);
    }
    Ok(())
}

/// Reads the output folder from the command line and runs.
///
/// @return Success, or failure with a message.
fn main() -> ExitCode {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("usage: make_example OUTPUT_FOLDER");
        return ExitCode::FAILURE;
    };
    match run(Path::new(&folder)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{}", err);
            ExitCode::FAILURE
        }
    }
}

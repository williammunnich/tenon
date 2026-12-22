/*
 * tenon: split a secret into paper key shards, in the browser
 * A fork of paperback, Copyright (C) 2018-2022 Aleksa Sarai <cyphar@cyphar.com>
 * This file: Copyright (C) 2026 William Munnich
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

//! bindings.rs: the functions and classes the web page (web/app.js) calls.
//!
//! Project: tenon (fork of paperback).
//!
//! This file contains no logic of its own. Each item forwards to `session.rs`
//! and converts between Rust values and what JavaScript can hold:
//!   - bytes become `Uint8Array`,
//!   - structured results become JSON text (the page calls `JSON.parse`),
//!   - Rust errors become JavaScript exceptions with the same sentence.
//!
//! The `#[wasm_bindgen]` marks tell the wasm-bindgen tool to generate the
//! JavaScript glue (dist/pkg/tenon_web.js) at build time.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use crate::session;
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// Runs once when the page loads the WebAssembly file.
///
/// Installs a hook so that a Rust panic (a bug) prints a readable message in
/// the browser console instead of only "unreachable executed".
#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

/// Converts a Rust error sentence into a JavaScript exception.
///
/// @param message The sentence to show the user.
/// @return The exception value.
fn js_error(message: String) -> JsError {
    JsError::new(&message)
}

/// Converts any serialisable value to JSON text.
///
/// @param value The value.
/// @return JSON text; "null" if serialisation fails (it cannot for our types).
fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}

/// Returns this build's version number, shown at the bottom of the page.
///
/// @return The crate version, like "0.1.0".
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Returns the input limits, so the page can check before calling.
///
/// @return JSON: `{"max_secret_bytes": number, "max_shards": number}`.
#[wasm_bindgen]
pub fn limits() -> String {
    format!(
        "{{\"max_secret_bytes\":{},\"max_shards\":{}}}",
        session::MAX_SECRET_BYTES,
        session::MAX_SHARDS
    )
}

/// Runs the built-in self test. See `session::self_test`.
///
/// @return A short report.
/// @throws JsError The first failed check.
#[wasm_bindgen]
pub fn self_test() -> Result<String, JsError> {
    session::self_test().map_err(js_error)
}

/// Makes a new random secret from system randomness plus people's scribbles.
/// See `session::generate_secret`.
///
/// @param scribbles Bytes collected from touch or mouse movement. May be empty.
/// @return 43 characters of text.
/// @throws JsError If the device cannot supply random numbers.
#[wasm_bindgen]
pub fn generate_secret(scribbles: &[u8]) -> Result<String, JsError> {
    session::generate_secret(scribbles).map_err(js_error)
}

/// Says whether this copy of tenon is the right version for a scanned code.
/// See `session::check_version`.
///
/// @param text The text of the scanned QR code.
/// @return JSON: {ok, message}.
#[wasm_bindgen]
pub fn check_version(text: &str) -> String {
    let verdict = session::check_version(text);
    json(&CheckLine {
        name: "version",
        ok: verdict.ok,
        detail: &verdict.message,
    })
}

/// Returns the names of this build: tenon version and paper format.
///
/// @return Text such as "tenon 0.1.0, paper format paperback-v0".
#[wasm_bindgen]
pub fn version_line() -> String {
    format!(
        "tenon {}, paper format {}",
        env!("CARGO_PKG_VERSION"),
        session::FORMAT_NAME
    )
}

/// Returns the recovery steps exactly as they are printed on every PDF, so
/// the page can show the same text (one source, no second copy to keep in step).
///
/// @return The text of `recovery_sheet.txt`.
#[wasm_bindgen]
pub fn recovery_sheet() -> String {
    session::RECOVERY_SHEET.to_string()
}

/// Draws a QR code as SVG markup, for showing on screen.
///
/// @param text The text to encode.
/// @return SVG markup.
/// @throws JsError If the text is too long for a QR code.
#[wasm_bindgen]
pub fn qr_svg(text: &str) -> Result<String, JsError> {
    session::qr_svg(text).map_err(js_error)
}

/// Finds and reads QR codes in a camera frame or photo.
///
/// @param rgba Pixels as a canvas gives them: 4 bytes (R, G, B, A) per pixel.
/// @param width Picture width in pixels.
/// @param height Picture height in pixels.
/// @return JSON array of the texts read, e.g. `["9123...", "9456..."]`.
#[wasm_bindgen]
pub fn scan_rgba(rgba: &[u8], width: u32, height: u32) -> String {
    let luma = session::rgba_to_luma(rgba);
    json(&session::scan_luma(&luma, width as usize, height as usize))
}

/// What the page needs to know about one shard (no secret data).
#[derive(Serialize)]
struct ShardSummary<'a> {
    id: &'a str,
    checksum: &'a str,
}

/// One line of a verification report, for the page.
#[derive(Serialize)]
struct CheckLine<'a> {
    name: &'a str,
    ok: bool,
    detail: &'a str,
}

/// What the page needs to know about a finished backup (no secret data).
#[derive(Serialize)]
struct BackupSummary<'a> {
    document_id: &'a str,
    quorum_size: u32,
    main_checksum: &'a str,
    main_handoff_codes: usize,
    shards: Vec<ShardSummary<'a>>,
}

/// A finished split: the main document and its key shards, held in memory.
///
/// The page asks for each PDF or hand-off code when the user taps for it.
/// Call `free()` from JavaScript when done; closing the tab also discards it.
#[wasm_bindgen]
pub struct BackupSet {
    inner: session::MadeBackup,
}

#[wasm_bindgen]
impl BackupSet {
    /// Splits a secret. See `session::make_backup`.
    ///
    /// @param secret The bytes to protect.
    /// @param quorum_size How many shards are needed to recover.
    /// @param num_shards How many shards to make.
    /// @param sealed If true, no extra shards can ever be made.
    /// @throws JsError A sentence for the user if an input is out of range.
    #[wasm_bindgen(constructor)]
    pub fn new(
        secret: &[u8],
        quorum_size: u32,
        num_shards: u32,
        sealed: bool,
    ) -> Result<BackupSet, JsError> {
        session::make_backup(secret, quorum_size, num_shards, sealed)
            .map(|inner| BackupSet { inner })
            .map_err(js_error)
    }

    /// Makes a break-glass set: a separate copy one holder can open alone.
    /// See `session::make_break_glass`.
    ///
    /// @param secret The same secret that was split.
    /// @return A set with one main document and one key shard.
    /// @throws JsError The same errors as the constructor.
    pub fn break_glass(secret: &[u8]) -> Result<BackupSet, JsError> {
        session::make_break_glass(secret)
            .map(|inner| BackupSet { inner })
            .map_err(js_error)
    }

    /// Proves that this set works: reads every code back, opens every shard
    /// and recovers the secret with each group of shards.
    /// See `session::verify_backup`.
    ///
    /// @param secret The secret this set was made from.
    /// @return JSON: a list of {name, ok, detail}. All ok means it works.
    pub fn verify(&self, secret: &[u8]) -> String {
        let checks = session::verify_backup(&self.inner, secret);
        let lines: Vec<CheckLine> = checks
            .iter()
            .map(|check| CheckLine {
                name: &check.name,
                ok: check.ok,
                detail: &check.detail,
            })
            .collect();
        json(&lines)
    }

    /// Describes the backup for the screen.
    ///
    /// @return JSON: document_id, quorum_size, main_checksum,
    ///   main_handoff_codes, shards[{id, checksum}].
    pub fn summary(&self) -> String {
        json(&BackupSummary {
            document_id: &self.inner.document_id,
            quorum_size: self.inner.quorum_size,
            main_checksum: &self.inner.main_checksum,
            main_handoff_codes: self.inner.main_qr_payloads.len(),
            shards: self
                .inner
                .shards
                .iter()
                .map(|shard| ShardSummary {
                    id: &shard.id,
                    checksum: &shard.checksum,
                })
                .collect(),
        })
    }

    /// Returns the main document PDF.
    ///
    /// @return The PDF bytes.
    pub fn main_pdf(&self) -> Vec<u8> {
        self.inner.main_pdf.clone()
    }

    /// Returns one key shard PDF.
    ///
    /// @param index Which shard, counting from 0.
    /// @return The PDF bytes.
    /// @throws JsError If there is no shard with that number.
    pub fn shard_pdf(&self, index: usize) -> Result<Vec<u8>, JsError> {
        self.inner
            .shards
            .get(index)
            .map(|shard| shard.pdf.clone())
            .ok_or_else(|| js_error("There is no shard with that number.".into()))
    }

    /// Returns the hand-off text for one key shard (shard plus codewords).
    ///
    /// @param index Which shard, counting from 0.
    /// @return Text to show as one QR code, to that shard's holder only.
    /// @throws JsError If there is no shard with that number.
    pub fn shard_handoff(&self, index: usize) -> Result<String, JsError> {
        self.inner
            .shards
            .get(index)
            .map(session::handoff_shard)
            .ok_or_else(|| js_error("There is no shard with that number.".into()))
    }

    /// Returns the hand-off texts for the main document.
    ///
    /// @return JSON array of texts, one per QR code.
    pub fn main_handoff(&self) -> String {
        json(&session::handoff_main(&self.inner))
    }
}

/// A recovery in progress. See `session::Recovery`.
#[wasm_bindgen]
pub struct RecoverySession {
    inner: session::Recovery,
}

#[wasm_bindgen]
impl RecoverySession {
    /// Starts an empty recovery.
    #[wasm_bindgen(constructor)]
    pub fn new() -> RecoverySession {
        RecoverySession {
            inner: session::Recovery::new(),
        }
    }

    /// Adds one scanned or pasted code.
    ///
    /// @param text The text of the code.
    /// @return JSON like `{"kind":"main_part","remaining":1}`. Kinds:
    ///   main_part, main_complete, shard (with checksum), shard_unlocked (with id,
    ///   from a hand-off code), checksum, version, duplicate.
    /// @throws JsError If the code is foreign, damaged or from another backup.
    pub fn add_text(&mut self, text: &str) -> Result<String, JsError> {
        self.inner
            .add_text(text)
            .map(|scanned| json(&scanned))
            .map_err(js_error)
    }

    /// Takes a scanned, still locked shard out again.
    ///
    /// @param checksum Which shard (from `add_text` or `status`).
    pub fn drop_locked(&mut self, checksum: &str) {
        self.inner.drop_locked(checksum)
    }

    /// Decrypts a scanned shard with its codewords.
    ///
    /// @param checksum Which shard (from `add_text` or `status`).
    /// @param codewords The 24 words, separated by spaces or new lines.
    /// @return The shard's short name.
    /// @throws JsError If the words are wrong or the shard is from another backup.
    pub fn unlock_shard(&mut self, checksum: &str, codewords: &str) -> Result<String, JsError> {
        self.inner
            .unlock_shard(checksum, codewords)
            .map_err(js_error)
    }

    /// Reports progress.
    ///
    /// @return JSON of `session::RecoveryStatus`.
    pub fn status(&self) -> String {
        json(&self.inner.status())
    }

    /// Rebuilds the secret.
    ///
    /// @return The secret bytes.
    /// @throws JsError If pieces are missing, mixed up or altered.
    pub fn recover(&self) -> Result<Vec<u8>, JsError> {
        self.inner.recover().map_err(js_error)
    }
}

/// The PDF a holder's phone built from hand-off codes.
#[wasm_bindgen]
pub struct ReceivedPdf {
    inner: session::Received,
}

#[wasm_bindgen]
impl ReceivedPdf {
    /// @return "key_shard" or "main_document".
    pub fn kind(&self) -> String {
        self.inner.kind.to_string()
    }

    /// @return The suggested file name.
    pub fn file_name(&self) -> String {
        self.inner.file_name.clone()
    }

    /// @return The PDF bytes.
    pub fn pdf(&self) -> Vec<u8> {
        self.inner.pdf.clone()
    }
}

/// Receives hand-off codes. See `session::Receiver`.
#[wasm_bindgen]
pub struct ReceiveSession {
    inner: session::Receiver,
}

#[wasm_bindgen]
impl ReceiveSession {
    /// Starts an empty receiver.
    #[wasm_bindgen(constructor)]
    pub fn new() -> ReceiveSession {
        ReceiveSession {
            inner: session::Receiver::new(),
        }
    }

    /// Adds one scanned hand-off code.
    ///
    /// @param text The scanned text.
    /// @return The finished PDF, or `undefined` if more codes are needed.
    /// @throws JsError If the text is not a tenon hand-off code or is damaged.
    pub fn add_text(&mut self, text: &str) -> Result<Option<ReceivedPdf>, JsError> {
        self.inner
            .add_text(text)
            .map(|done| done.map(|inner| ReceivedPdf { inner }))
            .map_err(js_error)
    }

    /// Says how many main document codes are still to be scanned.
    ///
    /// @return The number left, or -1 before the first code.
    pub fn remaining(&self) -> i32 {
        self.inner.remaining().map(|n| n as i32).unwrap_or(-1)
    }
}

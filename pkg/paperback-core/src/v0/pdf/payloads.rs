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

//! payloads.rs: gives callers the exact text that paperback puts inside the
//! QR codes of its PDFs, without having to render and scan a PDF.
//!
//! Project: tenon (fork of paperback). This file is new in the fork; the rest
//! of `paperback-core` is upstream code.
//!
//! Why it exists: the upstream functions that build QR codes are private to
//! the `pdf` module. The browser app and the tests need the same strings (to
//! test recovery, and to check a scan against what was printed), so this
//! module exposes them. It reuses the upstream functions, so the strings are
//! always identical to what is printed.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use crate::v0::{
    pdf::{
        qr::{self, PartType},
        Error, QRCODE_MULTIBASE,
    },
    EncryptedKeyShard, MainDocument, ToWire,
};

/// Returns the text of every "document data" QR code on a main document PDF.
///
/// A main document is usually too big for one QR code, so paperback cuts it
/// into numbered parts. Each string returned here is one part, in order.
///
/// @param main The main document (the encrypted secret plus its metadata).
/// @return One string per QR code, in the order they are printed.
/// @throws Error If the data cannot be encoded as QR codes.
pub fn main_document_qr_payloads(main: &MainDocument) -> Result<Vec<String>, Error> {
    let (_codes, raw_parts) = qr::generate_codes(PartType::MainDocumentData, main.to_wire())?;
    Ok(raw_parts
        .iter()
        .map(|part| multibase::encode(QRCODE_MULTIBASE, part))
        .collect())
}

/// Returns the text of the "shard" QR code on a key shard PDF.
///
/// The shard is still encrypted here: it is useless without the codewords
/// printed on the same page.
///
/// @param shard The encrypted key shard.
/// @return The text inside the shard's QR code.
pub fn key_shard_qr_payload(shard: &EncryptedKeyShard) -> String {
    multibase::encode(QRCODE_MULTIBASE, shard.to_wire())
}

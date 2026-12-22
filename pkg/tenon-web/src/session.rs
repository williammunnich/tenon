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

//! session.rs: everything tenon does, as plain Rust with no browser types.
//!
//! Project: tenon (fork of paperback).
//!
//! It has four jobs:
//!   1. `make_backup`: split a secret into a main document and key shards,
//!      as PDFs (the cryptography is upstream paperback-core, unchanged).
//!   2. `Recovery`: collect scanned QR texts and codewords until there are
//!      enough key shards, then give the secret back.
//!   3. Hand-off: pack one shard (or the main document) into text that one
//!      phone shows as QR codes and another phone scans, so each holder can
//!      build their own PDF on their own phone. See `handoff_*` and `Receiver`.
//!   4. `scan_luma` / `qr_svg`: read QR codes from a picture, and draw them.
//!
//! Keeping this file free of browser types means `cargo test` can run all of
//! it on a normal computer. `bindings.rs` is the thin layer the browser calls.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use paperback_core::latest::{
    pdf::{payloads, qr},
    wire, Backup, EncryptedKeyShard, FromWire, KeyShard, KeyShardCodewords, MainDocument, ToPdf,
    UntrustedQuorum,
};
use serde::Serialize;

/// Largest secret accepted, in bytes.
///
/// Why a limit: every 900 or so bytes adds one dense QR code to the main
/// document. Past a few codes, scanning with a phone gets slow and
/// error-prone. A passphrase or a private key fits easily in 4096 bytes.
pub const MAX_SECRET_BYTES: usize = 4096;

/// Largest number of key shards made in one go. A sanity limit for the UI.
pub const MAX_SHARDS: u32 = 32;

/// The text every hand-off QR code starts with. "1" is the format version.
///
/// Hand-off codes are tenon's own invention (paperback has no such thing).
/// They never get printed; they only exist on a screen for a few seconds.
const HANDOFF_PREFIX: &str = "TENON1";

/// The four bytes that start a paperback checksum (a BLAKE2b-256 "multihash").
/// Used only to recognise a checksum QR code and tell the user to skip it.
const CHECKSUM_PREFIX: [u8; 4] = [0xa0, 0xe4, 0x02, 0x20];

/// One key shard, ready to hand to its holder.
pub struct MadeShard {
    /// Short name of the shard, like "h1oyomho". Printed on its PDF.
    pub id: String,
    /// Checksum of the encrypted shard. Printed on its PDF.
    pub checksum: String,
    /// The finished PDF file.
    pub pdf: Vec<u8>,
    /// The exact text inside the shard's main QR code.
    pub qr_payload: String,
    /// The 24 codewords that decrypt this shard. Printed on its PDF.
    pub codewords: Vec<String>,
}

/// Everything `make_backup` produces.
pub struct MadeBackup {
    /// Short name of the backup, like "k65ajmuc". Printed on every page.
    pub document_id: String,
    /// How many shards are needed to recover the secret.
    pub quorum_size: u32,
    /// Checksum of the main document. Printed on its PDF.
    pub main_checksum: String,
    /// The main document PDF (the encrypted secret).
    pub main_pdf: Vec<u8>,
    /// The exact text inside each data QR code of the main document.
    pub main_qr_payloads: Vec<String>,
    /// The key shards, one per holder.
    pub shards: Vec<MadeShard>,
}

/// Splits a secret into a main document and key shards.
///
/// A fresh random key encrypts the secret (that is the main document). The key
/// is then split so that any `quorum_size` shards can rebuild it and fewer
/// reveal nothing. Each shard is itself encrypted with its own codewords.
///
/// @param secret The bytes to protect. 1 to `MAX_SECRET_BYTES` bytes.
/// @param quorum_size How many shards are needed to recover. At least 1.
/// @param num_shards How many shards to make. At least `quorum_size`.
/// @param sealed If true, nobody can ever make extra shards for this backup,
///   not even a full quorum. If false, a quorum can make more later (with the
///   upstream command-line tool).
/// @return The PDFs and the texts inside their QR codes.
/// @throws String A sentence for the user, if an input is out of range or
///   PDF generation fails.
pub fn make_backup(
    secret: &[u8],
    quorum_size: u32,
    num_shards: u32,
    sealed: bool,
) -> Result<MadeBackup, String> {
    build_backup(secret, quorum_size, num_shards, sealed, None)
}

/// The notice printed at the top of the recovery sheet of a break-glass set.
/// Plain ASCII, at most `SHEET_MAX_COLUMNS` characters per line.
pub const BREAK_GLASS_NOTICE: &str = "\
*** BREAK-GLASS COPY ***
This main document and its ONE key shard recover what they protect with nobody else present.
Whoever holds both pages (with the codewords) holds that secret. Keep them sealed, and record
every time the seal is opened. For two-person control, cut the codewords off the key shard
and give them to a different person.
";

/// Makes a "break-glass" set: a separate, sealed copy that one trusted
/// holder can open alone, for the day the normal shard holders cannot meet.
///
/// How: it is simply a second, independent backup that needs 1 shard and has
/// exactly 1 shard. Its main document and its shard are unrelated to the
/// normal set (different keys, different names), so they cannot be mixed up
/// with it, and losing or revoking one set does not touch the other.
///
/// What it is not: it is not a special Shamir share. A single ordinary share
/// can never open a secret that needs several; "one person can open it" always
/// means that person holds a full copy. The set is sealed (no further shards
/// can be made from it).
///
/// @param secret What this copy protects: the same secret that was given to
///   `make_backup`, or (better, where the protected system allows it) the
///   password of a separate emergency account.
/// @return A backup with one main document and one key shard, whose PDFs carry
///   `BREAK_GLASS_NOTICE` at the top of their recovery sheet.
/// @throws String The same errors as `make_backup`.
pub fn make_break_glass(secret: &[u8]) -> Result<MadeBackup, String> {
    build_backup(secret, 1, 1, true, Some(BREAK_GLASS_NOTICE))
}

/// Does the work of `make_backup` and `make_break_glass`.
///
/// @param secret The bytes to protect.
/// @param quorum_size How many shards are needed to recover.
/// @param num_shards How many shards to make.
/// @param sealed If true, no extra shards can ever be made.
/// @param notice Text to print at the top of each PDF's recovery sheet, or
///   `None` for the plain sheet.
/// @return The PDFs and the texts inside their QR codes.
/// @throws String A sentence for the user, if an input is out of range or
///   PDF generation fails.
fn build_backup(
    secret: &[u8],
    quorum_size: u32,
    num_shards: u32,
    sealed: bool,
    notice: Option<&str>,
) -> Result<MadeBackup, String> {
    if secret.is_empty() {
        return Err("The secret is empty.".into());
    }
    if secret.len() > MAX_SECRET_BYTES {
        return Err(format!(
            "The secret is {} bytes; the limit is {} bytes.",
            secret.len(),
            MAX_SECRET_BYTES
        ));
    }
    if quorum_size < 1 {
        return Err("At least 1 shard must be needed to recover.".into());
    }
    if num_shards < quorum_size {
        return Err("There must be at least as many shards as are needed to recover.".into());
    }
    if num_shards > MAX_SHARDS {
        return Err(format!(
            "At most {} shards can be made at once.",
            MAX_SHARDS
        ));
    }

    let backup = if sealed {
        Backup::new_sealed(quorum_size, secret)
    } else {
        Backup::new(quorum_size, secret)
    }
    .map_err(|err| format!("Could not create the backup: {}", err))?;

    let main_document = backup.main_document().clone();
    let main_pdf = main_document_pdf(&main_document, notice)?;
    let main_qr_payloads = payloads::main_document_qr_payloads(&main_document)
        .map_err(|err| format!("Could not build the main document QR codes: {}", err))?;

    let mut shards = Vec::new();
    for _ in 0..num_shards {
        let shard = backup
            .next_shard()
            .map_err(|err| format!("Could not create a key shard: {}", err))?;
        let (encrypted, codewords) = shard
            .encrypt()
            .map_err(|err| format!("Could not encrypt a key shard: {}", err))?;
        shards.push(MadeShard {
            id: shard.id(),
            checksum: encrypted.checksum_string(),
            pdf: key_shard_pdf(&encrypted, &codewords, notice)?,
            qr_payload: payloads::key_shard_qr_payload(&encrypted),
            codewords,
        });
    }

    Ok(MadeBackup {
        document_id: main_document.id(),
        quorum_size,
        main_checksum: main_document.checksum_string(),
        main_pdf,
        main_qr_payloads,
        shards,
    })
}

/// Builds the PDF for a main document.
///
/// @param main The main document.
/// @param notice Text for the top of the recovery sheet, or `None`.
/// @return The PDF file as bytes.
/// @throws String If PDF generation fails.
fn main_document_pdf(main: &MainDocument, notice: Option<&str>) -> Result<Vec<u8>, String> {
    let document = main
        .to_pdf()
        .map_err(|err| format!("Could not lay out the main document PDF: {}", err))?;
    // paperback draws the main document on A4 paper.
    append_recovery_sheet(&document, A4_MM, notice)?;
    document
        .save_to_bytes()
        .map_err(|err| format!("Could not write the main document PDF: {}", err))
}

/// Builds the PDF for one key shard.
///
/// @param shard The encrypted shard.
/// @param codewords The codewords that decrypt it (printed on the page).
/// @param notice Text for the top of the recovery sheet, or `None`.
/// @return The PDF file as bytes.
/// @throws String If the codewords do not fit the shard or PDF generation fails.
fn key_shard_pdf(
    shard: &EncryptedKeyShard,
    codewords: &KeyShardCodewords,
    notice: Option<&str>,
) -> Result<Vec<u8>, String> {
    let document = (shard, codewords)
        .to_pdf()
        .map_err(|err| format!("Could not lay out the key shard PDF: {}", err))?;
    // paperback draws key shards on A5 paper.
    append_recovery_sheet(&document, A5_MM, notice)?;
    document
        .save_to_bytes()
        .map_err(|err| format!("Could not write the key shard PDF: {}", err))
}

/// The plain-language recovery steps printed in small type at the end of every
/// PDF, so the paper can be read back without tenon, paperback or any website.
///
/// The text lives in its own file so it can be read and reviewed on its own.
/// `tools/check_printed_algorithm.py` proves it is correct; run
/// `./build.sh check-paper` after any change to it. Rules for the text: plain
/// ASCII only (the built-in PDF font has no other characters) and at most
/// `SHEET_MAX_COLUMNS` characters per line.
pub const RECOVERY_SHEET: &str = include_str!("recovery_sheet.txt");

/// Longest line allowed in `RECOVERY_SHEET`, in characters.
pub const SHEET_MAX_COLUMNS: usize = 100;

/// Paper sizes paperback uses, as (width, height) in millimetres.
const A4_MM: (f32, f32) = (210.0, 297.0);
const A5_MM: (f32, f32) = (148.0, 210.0);

/// Adds the recovery sheet to a PDF as one or more extra pages of small type.
///
/// The type size is chosen to fit the paper: as large as the width allows, and
/// one page if that keeps the type readable, otherwise several pages.
///
/// @param document The PDF being built (paperback has already drawn its page).
/// @param paper_mm The (width, height) of the paper in millimetres.
/// @param notice Lines to print above the sheet (for a break-glass set), or `None`.
/// @throws String If the PDF library refuses the font.
fn append_recovery_sheet(
    document: &printpdf::PdfDocumentReference,
    paper_mm: (f32, f32),
    notice: Option<&str>,
) -> Result<(), String> {
    use printpdf::{BuiltinFont, Mm};

    const MM_PER_POINT: f32 = 0.352_778; // one typographic point in millimetres
    const MARGIN_MM: f32 = 6.0;
    const COURIER_WIDTH: f32 = 0.6; // every Courier letter is 0.6 of the type size wide
    const LINE_SPACING: f32 = 1.18; // line height as a multiple of the type size
    const LARGEST_POINTS: f32 = 8.0; // no need to print bigger than this
    const SMALLEST_ONE_PAGE_POINTS: f32 = 5.5; // below this, use more pages instead

    // The version block at the top of the first sheet page: a small QR code
    // (see `version_code`) with three lines of text beside it.
    const VERSION_QR_MM: f32 = 20.0; // side of the version QR code, border included
    const VERSION_BLOCK_MM: f32 = 23.0; // height kept free for the block
    const VERSION_TEXT_POINTS: f32 = 7.0;

    let (paper_width, paper_height) = paper_mm;
    let usable_width = (paper_width - 2.0 * MARGIN_MM) / MM_PER_POINT;
    let usable_height = (paper_height - 2.0 * MARGIN_MM) / MM_PER_POINT;
    let block_points = VERSION_BLOCK_MM / MM_PER_POINT;
    // The notice, when there is one, goes first, then a blank line, then the sheet.
    let mut lines: Vec<&str> = Vec::new();
    if let Some(notice) = notice {
        lines.extend(notice.lines());
        lines.push("");
    }
    lines.extend(RECOVERY_SHEET.lines());

    // Largest type that still fits the longest allowed line across the page.
    let by_width = (usable_width / (COURIER_WIDTH * SHEET_MAX_COLUMNS as f32)).min(LARGEST_POINTS);
    // Type size at which every line fits on a single page.
    let one_page = (usable_height - block_points) / (lines.len() as f32 * LINE_SPACING);
    let points = if one_page >= SMALLEST_ONE_PAGE_POINTS {
        one_page.min(by_width)
    } else {
        by_width
    };
    let line_height = points * LINE_SPACING;
    let lines_per_page = ((usable_height / line_height).floor() as usize).max(1);
    // The first page has less room because of the version block.
    let lines_on_first_page =
        (((usable_height - block_points) / line_height).floor() as usize).max(1);

    // Courier is one of the fonts every PDF reader has built in, so nothing
    // needs to be embedded and the file stays small.
    let font = document
        .add_builtin_font(BuiltinFont::Courier)
        .map_err(|err| format!("Could not add the recovery sheet font: {}", err))?;

    let first_count = lines_on_first_page.min(lines.len());
    let (first_lines, later_lines) = lines.split_at(first_count);
    let mut pages: Vec<&[&str]> = vec![first_lines];
    pages.extend(later_lines.chunks(lines_per_page));

    for (page_number, page_lines) in pages.iter().enumerate() {
        let (page, layer) =
            document.add_page(Mm(paper_width), Mm(paper_height), "Recovery instructions");
        let layer = document.get_page(page).get_layer(layer);
        let mut top = paper_height - MARGIN_MM;
        if page_number == 0 {
            draw_version_block(
                &layer,
                &font,
                MARGIN_MM,
                top,
                VERSION_QR_MM,
                VERSION_TEXT_POINTS,
            )?;
            top -= VERSION_BLOCK_MM;
        }
        for (row, line) in page_lines.iter().enumerate() {
            // PDF measures from the bottom of the page, so count down from the top.
            let y = top - (row as f32 + 1.0) * line_height * MM_PER_POINT;
            layer.use_text(*line, points, Mm(MARGIN_MM), Mm(y), &font);
        }
    }
    Ok(())
}

/// The name of the paper format this version of tenon writes and reads.
/// It is paperback's experimental "v0" format. If upstream changes the format,
/// a later tenon may not read today's pages; that is why every page records
/// the version that made it (see `version_code`).
pub const FORMAT_NAME: &str = "paperback-v0";

/// Where to get a given version of tenon. Printed on every page.
pub const SOURCE_URL: &str = "github.com/williammunnich/tenon";

/// The text of the version QR code printed on every recovery sheet:
/// `TENON1 V <tenon version> <format name>`, for example
/// `TENON1 V 0.1.0 paperback-v0`. Scanning it in the Check tab of any copy of
/// tenon tells the user whether that copy can read the page.
///
/// @return The version code of this build.
pub fn version_code() -> String {
    format!(
        "{} V {} {}",
        HANDOFF_PREFIX,
        env!("CARGO_PKG_VERSION"),
        FORMAT_NAME
    )
}

/// Draws the version block at the top of a recovery sheet: the version QR
/// code on the left and, beside it, which version made the page and where to
/// get it.
///
/// @param layer The PDF layer to draw on.
/// @param font The font for the text.
/// @param left_mm Left edge of the block, in millimetres.
/// @param top_mm Top edge of the block, in millimetres from the bottom of the page.
/// @param size_mm Side of the QR code, white border included.
/// @param text_points Type size of the text.
/// @throws String If the QR code cannot be made.
fn draw_version_block(
    layer: &printpdf::PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    left_mm: f32,
    top_mm: f32,
    size_mm: f32,
    text_points: f32,
) -> Result<(), String> {
    use printpdf::{Color, Mm, Point, Polygon, PolygonMode, Rgb, WindingOrder};

    const QUIET_MODULES: f32 = 2.0; // white border, in QR squares
    let (width, dark) = qr_modules(&version_code())?;
    let module = size_mm / (width as f32 + 2.0 * QUIET_MODULES);
    layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
    for (index, is_dark) in dark.iter().enumerate() {
        if !is_dark {
            continue;
        }
        let x = left_mm + (QUIET_MODULES + (index % width) as f32) * module;
        let y = top_mm - (QUIET_MODULES + (index / width) as f32) * module;
        layer.add_polygon(Polygon {
            rings: vec![vec![
                (Point::new(Mm(x), Mm(y)), false),
                (Point::new(Mm(x + module), Mm(y)), false),
                (Point::new(Mm(x + module), Mm(y - module)), false),
                (Point::new(Mm(x), Mm(y - module)), false),
            ]],
            mode: PolygonMode::Fill,
            winding_order: WindingOrder::NonZero,
        });
    }

    let text_left = left_mm + size_mm + 3.0;
    // Each line is at most 70 characters, which fits beside the code on A5 paper.
    let lines = [
        format!(
            "MADE WITH tenon {} (paper format: {})",
            env!("CARGO_PKG_VERSION"),
            FORMAT_NAME
        ),
        "Does your copy of tenon read this page? Open its Check tab and scan".to_string(),
        "this code: it answers \"correct version\" or \"incorrect version\".".to_string(),
        format!(
            "This version: {} (tag v{})",
            SOURCE_URL,
            env!("CARGO_PKG_VERSION")
        ),
    ];
    for (row, line) in lines.iter().enumerate() {
        let y = top_mm - 5.0 - row as f32 * 4.2;
        layer.use_text(line.as_str(), text_points, Mm(text_left), Mm(y), font);
    }
    Ok(())
}

/// The answer to "can this copy of tenon read that page?".
pub struct VersionVerdict {
    /// True if this copy reads the page's format.
    pub ok: bool,
    /// One or two sentences for the screen.
    pub message: String,
}

/// Decides whether this copy of tenon is the right version for a scanned code.
///
/// It accepts the version code from a recovery sheet (the certain answer), and
/// also any other tenon or paperback code (then the answer is "this copy can
/// read this code" or "it cannot").
///
/// @param text The text of the scanned QR code.
/// @return The verdict, with a message naming the version to use if it is not this one.
pub fn check_version(text: &str) -> VersionVerdict {
    let mine = env!("CARGO_PKG_VERSION");
    let text = text.trim();
    let version_prefix = format!("{} V ", HANDOFF_PREFIX);

    if let Some(rest) = text.strip_prefix(&version_prefix) {
        let mut fields = rest.split_whitespace();
        let (Some(theirs), Some(format_name)) = (fields.next(), fields.next()) else {
            return VersionVerdict {
                ok: false,
                message: "That version code is incomplete. Scan it again.".into(),
            };
        };
        return if format_name == FORMAT_NAME {
            VersionVerdict {
                ok: true,
                message: format!(
                    "You are in the correct version. The page was made with tenon {} in the format \
                     {}; this is tenon {}, which reads that format.",
                    theirs, format_name, mine
                ),
            }
        } else {
            VersionVerdict {
                ok: false,
                message: format!(
                    "You are in the incorrect version. The page was made with tenon {} in the \
                     format {}; this is tenon {}, which reads {}. Use tenon {}: see {}, tag v{}.",
                    theirs, format_name, mine, FORMAT_NAME, theirs, SOURCE_URL, theirs
                ),
            }
        };
    }

    // Not a version code. A hand-off code from this version, or a document
    // code this copy can take apart, also proves the copy fits.
    let readable = if let Some(rest) = text.strip_prefix(HANDOFF_PREFIX) {
        matches!(rest.trim_start().chars().next(), Some('S' | 'M' | 'E'))
    } else {
        parse_code(text).is_ok()
    };
    if readable {
        VersionVerdict {
            ok: true,
            message: format!(
                "You are in the correct version: this copy (tenon {}, format {}) can read that code. \
                 For the page's exact version, scan the small code at the top of its recovery steps.",
                mine, FORMAT_NAME
            ),
        }
    } else {
        VersionVerdict {
            ok: false,
            message: format!(
                "This copy (tenon {}, format {}) cannot read that code. It may come from another \
                 version, or it is not a tenon code. Look for \"MADE WITH tenon ...\" at the top of \
                 the page's recovery steps and use that version from {}.",
                mine, FORMAT_NAME, SOURCE_URL
            ),
        }
    }
}

/// What one scanned or pasted piece of text turned out to be.
#[derive(Debug, PartialEq, Eq)]
enum Parsed {
    /// One numbered part of a main document.
    MainPart(Vec<u8>),
    /// An encrypted key shard.
    Shard(Vec<u8>),
    /// A checksum code. It holds no secret data; the app does not need it.
    Checksum,
}

/// Works out what a scanned QR text (or pasted fallback text) is.
///
/// paperback writes everything as "multibase" text: the first character names
/// the alphabet, the rest is the data. QR codes use digits only; the printed
/// fallback text uses letters with dashes. Both are accepted here.
///
/// @param text The scanned or typed text.
/// @return What kind of code it is, with its raw bytes.
/// @throws String If the text is not from a tenon or paperback document.
fn parse_code(text: &str) -> Result<Parsed, String> {
    const NOT_OURS: &str = "This is not a code from a tenon or paperback document.";
    let stripped = wire::multibase_strip(text.trim()).map_err(|_| NOT_OURS.to_string())?;
    let (_, bytes) = multibase::decode(&stripped).map_err(|_| NOT_OURS.to_string())?;

    // Main document parts always start with the two letters "Pb".
    if bytes.starts_with(b"Pb") && qr::Part::from_wire(&bytes).is_ok() {
        return Ok(Parsed::MainPart(bytes));
    }
    if EncryptedKeyShard::from_wire(&bytes).is_ok() {
        return Ok(Parsed::Shard(bytes));
    }
    if bytes.len() == 36 && bytes.starts_with(&CHECKSUM_PREFIX) {
        return Ok(Parsed::Checksum);
    }
    Err(NOT_OURS.to_string())
}

/// The result of giving one code to a `Recovery`, as shown to the user.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Scanned {
    /// A main document part was stored; `remaining` more parts are needed.
    MainPart { remaining: usize },
    /// The last main document part arrived; the main document is complete.
    MainComplete,
    /// A new key shard was stored. It still needs its codewords.
    Shard { checksum: String },
    /// A checksum code was scanned. Nothing to do; scan the other codes.
    Checksum,
    /// This code was already scanned.
    Duplicate,
}

/// A snapshot of how far a recovery has got, for the screen.
#[derive(Debug, Serialize)]
pub struct RecoveryStatus {
    /// Short name of the backup, once the main document is complete.
    pub document_id: Option<String>,
    /// Checksum of the main document, once complete (compare with the paper).
    pub main_checksum: Option<String>,
    /// Main document parts still to scan. `None` until the first part.
    pub main_parts_remaining: Option<usize>,
    /// How many shards are needed, once any document has said so.
    pub quorum_size: Option<u32>,
    /// Checksums of shards scanned but not yet unlocked with codewords.
    pub locked_shards: Vec<String>,
    /// Names of shards that are unlocked and counted.
    pub unlocked_shards: Vec<String>,
    /// True when the secret can be recovered now.
    pub ready: bool,
}

/// Collects the pieces of one backup until the secret can be recovered.
///
/// Everything lives in memory only. Nothing is written to disk or sent
/// anywhere. Dropping the value forgets it.
#[derive(Default)]
pub struct Recovery {
    /// Glues the numbered main document parts back together.
    joiner: qr::Joiner,
    /// The main document, once all its parts are in.
    main: Option<MainDocument>,
    /// Shards scanned but still encrypted (waiting for codewords).
    locked: Vec<EncryptedKeyShard>,
    /// Shards decrypted with their codewords.
    unlocked: Vec<KeyShard>,
    /// Checksums of every shard seen, so a second scan is reported as a
    /// duplicate instead of being counted twice.
    seen_shards: Vec<String>,
}

impl Recovery {
    /// Starts an empty recovery.
    ///
    /// @return A recovery with nothing scanned yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one scanned QR text or one pasted fallback text.
    ///
    /// Codes can come in any order.
    ///
    /// @param text The text of the code.
    /// @return What the code was and what it changed.
    /// @throws String If the code is foreign, damaged, or from another backup.
    pub fn add_text(&mut self, text: &str) -> Result<Scanned, String> {
        match parse_code(text)? {
            Parsed::Checksum => Ok(Scanned::Checksum),
            Parsed::MainPart(bytes) => self.add_main_part(&bytes),
            Parsed::Shard(bytes) => self.add_shard(&bytes),
        }
    }

    /// Stores one main document part; finishes the document on the last part.
    ///
    /// @param bytes The raw bytes of the part.
    /// @return `MainPart`, `MainComplete` or `Duplicate`.
    /// @throws String If the part belongs to a different document.
    fn add_main_part(&mut self, bytes: &[u8]) -> Result<Scanned, String> {
        if self.main.is_some() {
            return Ok(Scanned::Duplicate);
        }
        let part = qr::Part::from_wire(bytes).map_err(|err| format!("Unreadable code: {}", err))?;
        let before = self.joiner.remaining();
        self.joiner.add_part(part).map_err(|_| {
            "This code belongs to a different main document than the ones already scanned."
                .to_string()
        })?;
        if self.joiner.complete() {
            let data = self
                .joiner
                .combine_parts()
                .map_err(|err| format!("Could not join the main document: {}", err))?;
            let main = MainDocument::from_wire(data)
                .map_err(|err| format!("The main document is damaged: {}", err))?;
            self.main = Some(main);
            return Ok(Scanned::MainComplete);
        }
        let remaining = self.joiner.remaining().unwrap_or(0);
        // Same count as before means this part number was already filled.
        if before == Some(remaining) {
            return Ok(Scanned::Duplicate);
        }
        Ok(Scanned::MainPart { remaining })
    }

    /// Stores one encrypted key shard.
    ///
    /// @param bytes The raw bytes of the shard.
    /// @return `Shard` or `Duplicate`.
    /// @throws String If the shard cannot be read.
    fn add_shard(&mut self, bytes: &[u8]) -> Result<Scanned, String> {
        let shard = EncryptedKeyShard::from_wire(bytes)
            .map_err(|err| format!("Unreadable key shard: {}", err))?;
        let checksum = shard.checksum_string();
        if self.seen_shards.contains(&checksum) {
            return Ok(Scanned::Duplicate);
        }
        self.seen_shards.push(checksum.clone());
        self.locked.push(shard);
        Ok(Scanned::Shard { checksum })
    }

    /// Decrypts a scanned shard with the codewords printed on its page.
    ///
    /// @param checksum Which locked shard (as returned by `add_text`).
    /// @param codewords The 24 words, separated by spaces or new lines.
    /// @return The shard's short name.
    /// @throws String If the words are wrong, or the shard belongs to a
    ///   different backup than the main document.
    pub fn unlock_shard(&mut self, checksum: &str, codewords: &str) -> Result<String, String> {
        let index = self
            .locked
            .iter()
            .position(|shard| shard.checksum_string() == checksum)
            .ok_or_else(|| "That key shard is not waiting for codewords.".to_string())?;
        let words: Vec<String> = codewords.split_whitespace().map(str::to_owned).collect();
        let shard = self.locked[index].decrypt(&words).map_err(|_| {
            "Those codewords do not open this key shard. Check the spelling and the order."
                .to_string()
        })?;

        if let Some(main) = &self.main {
            if shard.document_id() != main.id() {
                return Err(format!(
                    "This key shard is for backup {}, but the main document is backup {}.",
                    shard.document_id(),
                    main.id()
                ));
            }
        }
        let id = shard.id();
        self.locked.remove(index);
        // The same shard re-printed has a new checksum but the same name.
        if !self.unlocked.iter().any(|known| known.id() == id) {
            self.unlocked.push(shard);
        }
        Ok(id)
    }

    /// Reports progress for the screen.
    ///
    /// @return Counts and names of what has been scanned so far.
    pub fn status(&self) -> RecoveryStatus {
        let quorum_size = self
            .main
            .as_ref()
            .map(MainDocument::quorum_size)
            .or_else(|| self.unlocked.first().map(KeyShard::quorum_size));
        let enough = quorum_size
            .map(|needed| self.unlocked.len() >= needed as usize)
            .unwrap_or(false);
        RecoveryStatus {
            document_id: self.main.as_ref().map(MainDocument::id),
            main_checksum: self.main.as_ref().map(MainDocument::checksum_string),
            main_parts_remaining: if self.main.is_some() {
                Some(0)
            } else {
                self.joiner.remaining()
            },
            quorum_size,
            locked_shards: self
                .locked
                .iter()
                .map(EncryptedKeyShard::checksum_string)
                .collect(),
            unlocked_shards: self.unlocked.iter().map(KeyShard::id).collect(),
            ready: self.main.is_some() && enough,
        }
    }

    /// Rebuilds the secret from the main document and the unlocked shards.
    ///
    /// paperback checks signatures first: if any page was altered, or pages
    /// from different backups are mixed, this fails instead of returning a
    /// wrong secret.
    ///
    /// @return The secret bytes, exactly as they were given to `make_backup`.
    /// @throws String If pieces are missing, mixed up, or forged.
    pub fn recover(&self) -> Result<Vec<u8>, String> {
        let main = self
            .main
            .as_ref()
            .ok_or_else(|| "The main document has not been fully scanned yet.".to_string())?;
        let needed = main.quorum_size() as usize;
        if self.unlocked.len() < needed {
            return Err(format!(
                "{} unlocked key shards are needed; {} so far.",
                needed,
                self.unlocked.len()
            ));
        }
        let mut quorum = UntrustedQuorum::new();
        quorum.main_document(main.clone());
        for shard in &self.unlocked {
            quorum.push_shard(shard.clone());
        }
        let quorum = quorum.validate().map_err(|err| {
            format!(
                "These pages do not belong together, or one was altered: {}",
                err.message
            )
        })?;
        quorum
            .recover_document()
            .map_err(|err| format!("Could not decrypt the secret: {}", err))
    }
}

/// Label hashed into every generated secret, so the same inputs used for some
/// other purpose could never give the same output. "v1" is the recipe version.
const GENERATE_LABEL: &[u8] = b"tenon generate secret v1";

/// Makes a new random secret, mixing in randomness supplied by the people present.
///
/// Recipe: SHA-256( label || 32 bytes from the operating system || length of
/// `scribbles` || `scribbles` ), written as 43 letters, digits, "-" and "_".
/// That is 256 bits, more than any attacker can guess.
///
/// Why mix instead of using the scribbles alone: finger scribbles are far less
/// random than they feel. The operating system's random bytes are always
/// included, so the result is at least as strong as those, and the scribbles
/// can only add to it. If the phone's random generator were ever weak, the
/// scribbles would still protect the secret; and every person can see that
/// their own input went in.
///
/// @param scribbles Any bytes from the people present (the app sends touch
///   positions and timings). May be empty.
/// @return The new secret as 43 characters of text.
/// @throws String If the operating system cannot supply random bytes.
pub fn generate_secret(scribbles: &[u8]) -> Result<String, String> {
    use sha2::{Digest, Sha256};

    let mut system_random = [0u8; 32];
    getrandom::getrandom(&mut system_random)
        .map_err(|err| format!("This device could not supply random numbers: {}", err))?;

    let mut hasher = Sha256::new();
    hasher.update(GENERATE_LABEL);
    hasher.update(system_random);
    // The length goes in before the data so two different inputs can never
    // be read as the same stream of bytes.
    hasher.update((scribbles.len() as u64).to_be_bytes());
    hasher.update(scribbles);
    let digest = hasher.finalize();

    // multibase puts one letter in front to name the alphabet ("u"); drop it.
    let text = multibase::encode(multibase::Base::Base64Url, digest);
    Ok(text[1..].to_string())
}

/// What a receiving phone got from a hand-off, ready to save.
#[derive(Debug)]
pub struct Received {
    /// "key_shard" or "main_document".
    pub kind: &'static str,
    /// Suggested file name for the PDF.
    pub file_name: String,
    /// The PDF, built on the receiving phone.
    pub pdf: Vec<u8>,
}

/// Packs one key shard and its codewords into a single hand-off text.
///
/// Format: `TENON1 S <shard QR text> <word> <word> ...` (space separated).
///
/// Warning for callers: this text is the whole shard, unlocked. Show it only
/// to the holder it belongs to.
///
/// @param shard The shard to hand off.
/// @return The text to show as one QR code.
pub fn handoff_shard(shard: &MadeShard) -> String {
    format!(
        "{} S {} {}",
        HANDOFF_PREFIX,
        shard.qr_payload,
        shard.codewords.join(" ")
    )
}

/// Packs the main document into hand-off texts, one per QR code.
///
/// Format of each: `TENON1 M <main document part QR text>`. The parts carry
/// their own numbering (that is upstream's part format).
///
/// @param backup The backup whose main document to hand off.
/// @return The texts to show as QR codes, in order.
pub fn handoff_main(backup: &MadeBackup) -> Vec<String> {
    backup
        .main_qr_payloads
        .iter()
        .map(|part| format!("{} M {}", HANDOFF_PREFIX, part))
        .collect()
}

/// Receives hand-off codes on the holder's phone and builds the PDF there.
///
/// One `Receiver` takes either one shard (a single code) or one main document
/// (possibly several codes, scanned in any order).
#[derive(Default)]
pub struct Receiver {
    /// Collects main document parts when a main document is being received.
    joiner: qr::Joiner,
}

impl Receiver {
    /// Starts an empty receiver.
    ///
    /// @return A receiver with nothing scanned yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one scanned hand-off code.
    ///
    /// @param text The scanned text.
    /// @return `Some(Received)` when a full PDF is ready; `None` when more
    ///   main document codes are still needed.
    /// @throws String If the text is not a tenon hand-off code or is damaged.
    pub fn add_text(&mut self, text: &str) -> Result<Option<Received>, String> {
        let mut fields = text.split_whitespace();
        if fields.next() != Some(HANDOFF_PREFIX) {
            return Err("This is not a tenon hand-off code.".into());
        }
        match fields.next() {
            Some("S") => {
                let payload = fields.next().ok_or("The hand-off code is cut short.")?;
                let codewords: KeyShardCodewords = fields.map(str::to_owned).collect();
                let shard = EncryptedKeyShard::from_wire_multibase(payload)
                    .map_err(|err| format!("The key shard in this code is damaged: {}", err))?;
                // Decrypt once, to learn the names for the file name and to
                // prove the codewords really belong to this shard.
                let opened = shard.decrypt(&codewords).map_err(|_| {
                    "The codewords in this code do not match its shard.".to_string()
                })?;
                Ok(Some(Received {
                    kind: "key_shard",
                    file_name: format!("key_shard-{}-{}.pdf", opened.document_id(), opened.id()),
                    pdf: key_shard_pdf(&shard, &codewords, None)?,
                }))
            }
            Some("M") => {
                let payload = fields.next().ok_or("The hand-off code is cut short.")?;
                self.joiner
                    .add_qr_part(payload)
                    .map_err(|err| format!("This main document code does not fit: {}", err))?;
                if !self.joiner.complete() {
                    return Ok(None);
                }
                let data = self
                    .joiner
                    .combine_parts()
                    .map_err(|err| format!("Could not join the main document: {}", err))?;
                let main = MainDocument::from_wire(data)
                    .map_err(|err| format!("The main document is damaged: {}", err))?;
                Ok(Some(Received {
                    kind: "main_document",
                    file_name: format!("main_document-{}.pdf", main.id()),
                    pdf: main_document_pdf(&main, None)?,
                }))
            }
            _ => Err("This hand-off code is of a kind this version does not know.".into()),
        }
    }

    /// Says how many main document codes are still to be scanned.
    ///
    /// @return `None` before the first code, otherwise the number left.
    pub fn remaining(&self) -> Option<usize> {
        self.joiner.remaining()
    }
}

/// Turns camera pixels (red, green, blue, alpha per pixel) into greyscale.
///
/// @param rgba Four bytes per pixel, row by row, as a browser canvas gives.
/// @return One brightness byte per pixel.
pub fn rgba_to_luma(rgba: &[u8]) -> Vec<u8> {
    rgba.chunks_exact(4)
        .map(|px| {
            // Standard brightness weights (ITU-R BT.601), in integer maths.
            ((px[0] as u32 * 299 + px[1] as u32 * 587 + px[2] as u32 * 114) / 1000) as u8
        })
        .collect()
}

/// Finds and reads every QR code in a greyscale picture.
///
/// @param luma One brightness byte per pixel, row by row.
/// @param width Picture width in pixels.
/// @param height Picture height in pixels.
/// @return The text of each QR code that could be read (may be empty).
pub fn scan_luma(luma: &[u8], width: usize, height: usize) -> Vec<String> {
    if width == 0 || height == 0 || luma.len() < width * height {
        return Vec::new();
    }
    let mut image =
        rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| luma[y * width + x]);
    image
        .detect_grids()
        .into_iter()
        .filter_map(|grid| grid.decode().ok())
        .map(|(_meta, text)| text)
        .collect()
}

/// Draws a QR code as rows of dark/light squares.
///
/// @param text The text to encode.
/// @return (number of squares per side, one bool per square; true = dark).
/// @throws String If the text is too long for a QR code.
fn qr_modules(text: &str) -> Result<(usize, Vec<bool>), String> {
    let code = qrcode::QrCode::new(text.as_bytes())
        .map_err(|err| format!("Could not make a QR code: {}", err))?;
    let dark = code
        .to_colors()
        .into_iter()
        .map(|colour| colour == qrcode::Color::Dark)
        .collect();
    Ok((code.width(), dark))
}

/// Draws a QR code as an SVG picture, for showing on screen.
///
/// @param text The text to encode.
/// @return SVG markup with a white border (QR readers need the border).
/// @throws String If the text is too long for a QR code.
pub fn qr_svg(text: &str) -> Result<String, String> {
    const QUIET: usize = 4; // white border, in squares; the QR standard asks for 4
    let (width, dark) = qr_modules(text)?;
    let size = width + 2 * QUIET;
    let mut path = String::new();
    for (index, is_dark) in dark.iter().enumerate() {
        if *is_dark {
            let (x, y) = (index % width + QUIET, index / width + QUIET);
            path.push_str(&format!("M{} {}h1v1h-1z", x, y));
        }
    }
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {size} {size}\" \
         shape-rendering=\"crispEdges\"><rect width=\"{size}\" height=\"{size}\" fill=\"#fff\"/>\
         <path d=\"{path}\" fill=\"#000\"/></svg>"
    ))
}

/// Draws a QR code as a greyscale picture. Used by the self test and tests.
///
/// @param text The text to encode.
/// @param scale Pixels per QR square.
/// @return (pixels, width, height).
/// @throws String If the text is too long for a QR code.
pub fn qr_luma(text: &str, scale: usize) -> Result<(Vec<u8>, usize, usize), String> {
    const QUIET: usize = 4;
    let (width, dark) = qr_modules(text)?;
    let side = (width + 2 * QUIET) * scale;
    let mut pixels = vec![255u8; side * side];
    for (index, is_dark) in dark.iter().enumerate() {
        if *is_dark {
            let (mx, my) = (index % width + QUIET, index / width + QUIET);
            for y in my * scale..(my + 1) * scale {
                for x in mx * scale..(mx + 1) * scale {
                    pixels[y * side + x] = 0;
                }
            }
        }
    }
    Ok((pixels, side, side))
}

/// Draws a text as a QR picture and reads it back, as a camera scan would.
///
/// @param text The text to send through a QR code.
/// @return The text as read back.
/// @throws String If the code cannot be drawn or read.
fn through_qr(text: &str) -> Result<String, String> {
    let (pixels, width, height) = qr_luma(text, 3)?;
    scan_luma(&pixels, width, height)
        .into_iter()
        .next()
        .ok_or_else(|| "self test: a QR code could not be read back".to_string())
}

/// One line of a verification report: what was checked and how it went.
pub struct Check {
    /// What was checked, as a short sentence for the screen.
    pub name: String,
    /// True if the check passed.
    pub ok: bool,
    /// What was found: a count on success, the reason on failure.
    pub detail: String,
}

/// The most groups of shards `verify_backup` tries one by one. Above this it
/// tests a smaller, fixed selection instead (see there). 5-of-10 is 252 groups.
pub const MAX_VERIFY_GROUPS: usize = 300;

/// Lists every way to choose `choose` numbers out of 0..`total`, in order.
///
/// @param total How many items there are.
/// @param choose How many to pick. Must be at most `total`.
/// @param limit Stop after this many groups.
/// @return The groups found, and whether that is all of them.
fn groups_of(total: usize, choose: usize, limit: usize) -> (Vec<Vec<usize>>, bool) {
    let mut groups = Vec::new();
    let mut current: Vec<usize> = (0..choose).collect();
    loop {
        if groups.len() == limit {
            return (groups, false);
        }
        groups.push(current.clone());
        // Find the rightmost position that can still move up, move it, and
        // reset everything to its right. This is the usual "next combination".
        let mut position = choose;
        loop {
            if position == 0 {
                return (groups, true);
            }
            position -= 1;
            if current[position] < total - choose + position {
                break;
            }
        }
        current[position] += 1;
        for later in position + 1..choose {
            current[later] = current[later - 1] + 1;
        }
    }
}

/// Tries to recover a backup with the given shards, the way the Recover tab
/// does, with every code pushed through a QR picture and the QR reader.
///
/// @param backup The backup to recover.
/// @param shard_indexes Which of its shards to use.
/// @return The recovered secret.
/// @throws String The reason recovery failed.
fn recover_through_qr(backup: &MadeBackup, shard_indexes: &[usize]) -> Result<Vec<u8>, String> {
    let mut recovery = Recovery::new();
    for payload in &backup.main_qr_payloads {
        recovery.add_text(&through_qr(payload)?)?;
    }
    for &index in shard_indexes {
        let shard = &backup.shards[index];
        recovery.add_text(&through_qr(&shard.qr_payload)?)?;
        recovery.unlock_shard(&shard.checksum, &shard.codewords.join(" "))?;
    }
    recovery.recover()
}

/// Proves that a freshly made backup really works, before anyone relies on it.
///
/// It does what the holders would do later: reads every QR code back from a
/// picture, unlocks every shard with its codewords, and recovers the secret
/// with each possible group of shards, comparing the result byte for byte with
/// the original. It also checks that too few shards are refused.
///
/// What it cannot check: paper. It tests the documents as they are in memory,
/// not a printout (a smudged print or a mistyped codeword shows up only when
/// the page is scanned in the Recover tab).
///
/// If there are more than `MAX_VERIFY_GROUPS` possible groups, it tests each
/// run of neighbouring shards instead (shards 1..N, 2..N+1, and so on, wrapping
/// round), so that every shard is still used, and says so in the report.
///
/// @param backup The backup to test.
/// @param secret The secret it was made from.
/// @return One `Check` per thing tested. All `ok` means the backup works.
pub fn verify_backup(backup: &MadeBackup, secret: &[u8]) -> Vec<Check> {
    let mut checks = Vec::new();
    let mut add = |name: &str, result: Result<String, String>| {
        let (ok, detail) = match result {
            Ok(detail) => (true, detail),
            Err(detail) => (false, detail),
        };
        checks.push(Check {
            name: name.to_string(),
            ok,
            detail,
        });
    };
    let total = backup.shards.len();
    let quorum = backup.quorum_size as usize;

    // 1. The PDFs exist and are PDFs.
    let pdfs_ok = backup.main_pdf.starts_with(b"%PDF")
        && backup
            .shards
            .iter()
            .all(|shard| shard.pdf.starts_with(b"%PDF"));
    add(
        "The PDF files were made",
        if pdfs_ok {
            Ok(format!("{} files", total + 1))
        } else {
            Err("a file is missing or is not a PDF".into())
        },
    );

    // 2. Every QR code can be read back and says what it should.
    let mut unreadable = Vec::new();
    for (index, payload) in backup.main_qr_payloads.iter().enumerate() {
        if through_qr(payload).ok().as_deref() != Some(payload.as_str()) {
            unreadable.push(format!("main document code {}", index + 1));
        }
    }
    for (index, shard) in backup.shards.iter().enumerate() {
        if through_qr(&shard.qr_payload).ok().as_deref() != Some(shard.qr_payload.as_str()) {
            unreadable.push(format!("key shard {}", index + 1));
        }
    }
    add(
        "Every QR code reads back correctly",
        if unreadable.is_empty() {
            Ok(format!("{} codes", backup.main_qr_payloads.len() + total))
        } else {
            Err(format!("could not be read: {}", unreadable.join(", ")))
        },
    );

    // 3. Every shard opens with its own codewords.
    let mut locked = Vec::new();
    for (index, shard) in backup.shards.iter().enumerate() {
        let mut recovery = Recovery::new();
        let opened = recovery
            .add_text(&shard.qr_payload)
            .and_then(|_| recovery.unlock_shard(&shard.checksum, &shard.codewords.join(" ")));
        if let Err(reason) = opened {
            locked.push(format!("key shard {} ({})", index + 1, reason));
        }
    }
    add(
        "Every key shard opens with its codewords",
        if locked.is_empty() {
            Ok(format!("{} shards", total))
        } else {
            Err(locked.join("; "))
        },
    );

    // 4. Each group of `quorum` shards gives back exactly the secret.
    let (mut groups, all) = groups_of(total, quorum, MAX_VERIFY_GROUPS);
    if !all {
        groups = (0..total)
            .map(|start| (0..quorum).map(|step| (start + step) % total).collect())
            .collect();
    }
    let mut failed = Vec::new();
    for group in &groups {
        let names: Vec<String> = group.iter().map(|index| (index + 1).to_string()).collect();
        match recover_through_qr(backup, group) {
            Ok(recovered) if recovered == secret => {}
            Ok(_) => failed.push(format!(
                "shards {} gave a different secret",
                names.join("+")
            )),
            Err(reason) => failed.push(format!("shards {}: {}", names.join("+"), reason)),
        }
    }
    add(
        "The secret comes back exactly",
        if failed.is_empty() {
            Ok(if all {
                format!(
                    "all {} possible groups of {} shard(s) tried",
                    groups.len(),
                    quorum
                )
            } else {
                format!(
                    "{} groups of {} neighbouring shards tried (too many groups to try all)",
                    groups.len(),
                    quorum
                )
            })
        } else {
            Err(failed.join("; "))
        },
    );

    // 5. One shard too few must not be enough.
    if quorum > 1 {
        let too_few: Vec<usize> = (0..quorum - 1).collect();
        add(
            "Too few shards are refused",
            match recover_through_qr(backup, &too_few) {
                Err(_) => Ok(format!("{} shard(s) could not recover it", quorum - 1)),
                Ok(_) => Err(format!("{} shard(s) recovered the secret", quorum - 1)),
            },
        );
    }

    checks
}

/// Runs the whole process once with a throwaway secret and checks the result.
///
/// It splits a secret 2-of-3, pushes every code through a real QR picture and
/// the QR reader, recovers with two shards, and checks that wrong codewords
/// and a single shard are refused. It also runs a hand-off. The browser app
/// offers this as a button, so anyone can check that their phone's copy works
/// before trusting it with a real secret.
///
/// @return A short report of what was checked.
/// @throws String The first check that failed.
pub fn self_test() -> Result<String, String> {
    let secret = b"tenon self test: not a real secret";
    let backup = make_backup(secret, 2, 3, false)?;

    let mut recovery = Recovery::new();
    for payload in &backup.main_qr_payloads {
        recovery.add_text(&through_qr(payload)?)?;
    }
    let first = &backup.shards[0];
    recovery.add_text(&through_qr(&first.qr_payload)?)?;

    if recovery
        .unlock_shard(&first.checksum, "wrong words")
        .is_ok()
    {
        return Err("self test: wrong codewords were accepted".into());
    }
    recovery.unlock_shard(&first.checksum, &first.codewords.join(" "))?;
    if recovery.recover().is_ok() {
        return Err("self test: one shard alone recovered a 2-of-3 secret".into());
    }

    let third = &backup.shards[2];
    recovery.add_text(&through_qr(&third.qr_payload)?)?;
    recovery.unlock_shard(&third.checksum, &third.codewords.join(" "))?;
    if recovery.recover()? != secret {
        return Err("self test: the recovered secret is different".into());
    }

    let mut receiver = Receiver::new();
    let received = receiver
        .add_text(&through_qr(&handoff_shard(&backup.shards[1]))?)?
        .ok_or("self test: the hand-off did not produce a PDF")?;
    if !received.pdf.starts_with(b"%PDF") {
        return Err("self test: the hand-off PDF is not a PDF".into());
    }

    Ok(format!(
        "OK. Split 2-of-3, read {} QR codes, recovered with 2 shards, refused 1 shard and wrong \
         codewords, handed off 1 shard. PDFs: {} bytes (main), {} bytes (shard).",
        backup.main_qr_payloads.len() + 3,
        backup.main_pdf.len(),
        backup.shards[0].pdf.len()
    ))
}

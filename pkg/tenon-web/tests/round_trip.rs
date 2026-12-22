//! round_trip.rs: tests for `tenon_web::session`, run with `cargo test`.
//!
//! Project: tenon (fork of paperback).
//!
//! These tests use the public functions the same way the web page does. They
//! check the promises the README makes: enough shards recover the secret, too
//! few do not, wrong or mixed pages are refused, and QR codes survive being
//! drawn and read back.
//!
//! @author Claude (Anthropic), written for and prompted by William Munnich
//! @date Last edited 2026-12-21

use tenon_web::session::{
    check_version, generate_secret, handoff_main, handoff_shard, make_backup, make_break_glass,
    qr_luma, qr_svg, scan_luma, self_test, verify_backup, version_code, MadeBackup, Receiver,
    Recovery, Scanned, BREAK_GLASS_NOTICE, MAX_SECRET_BYTES, RECOVERY_SHEET, SHEET_MAX_COLUMNS,
};

/// Feeds the main document and the chosen shards into a new recovery.
///
/// @param backup The backup to recover from.
/// @param shard_indexes Which shards to scan and unlock.
/// @return The recovery, ready for `recover()`.
fn recovery_with(backup: &MadeBackup, shard_indexes: &[usize]) -> Recovery {
    let mut recovery = Recovery::new();
    for payload in &backup.main_qr_payloads {
        recovery.add_text(payload).expect("main part accepted");
    }
    for &index in shard_indexes {
        let shard = &backup.shards[index];
        recovery
            .add_text(&shard.qr_payload)
            .expect("shard accepted");
        recovery
            .unlock_shard(&shard.checksum, &shard.codewords.join(" "))
            .expect("codewords accepted");
    }
    recovery
}

/// Every pair of shards from a 2-of-3 split recovers the secret.
#[test]
fn every_quorum_recovers() {
    let secret = b"correct horse battery staple";
    let backup = make_backup(secret, 2, 3, false).unwrap();
    assert_eq!(backup.shards.len(), 3);
    for pair in [[0, 1], [0, 2], [1, 2]] {
        assert_eq!(recovery_with(&backup, &pair).recover().unwrap(), secret);
    }
}

/// One shard of a 2-of-3 split is refused.
#[test]
fn too_few_shards_are_refused() {
    let backup = make_backup(b"secret", 2, 3, false).unwrap();
    let recovery = recovery_with(&backup, &[0]);
    assert!(!recovery.status().ready);
    assert!(recovery.recover().is_err());
}

/// A sealed backup still recovers normally.
#[test]
fn sealed_backup_recovers() {
    let backup = make_backup(b"sealed secret", 3, 3, true).unwrap();
    assert_eq!(
        recovery_with(&backup, &[0, 1, 2]).recover().unwrap(),
        b"sealed secret"
    );
}

/// Wrong codewords do not unlock a shard, and the shard stays waiting.
#[test]
fn wrong_codewords_are_refused() {
    let backup = make_backup(b"secret", 2, 2, false).unwrap();
    let mut recovery = Recovery::new();
    recovery.add_text(&backup.shards[0].qr_payload).unwrap();
    let other_words = backup.shards[1].codewords.join(" ");
    assert!(recovery
        .unlock_shard(&backup.shards[0].checksum, &other_words)
        .is_err());
    assert_eq!(recovery.status().locked_shards.len(), 1);
}

/// A shard from a different backup is refused when it is unlocked.
#[test]
fn shard_from_another_backup_is_refused() {
    let ours = make_backup(b"ours", 2, 2, false).unwrap();
    let theirs = make_backup(b"theirs", 2, 2, false).unwrap();
    let mut recovery = recovery_with(&ours, &[0]);
    let foreign = &theirs.shards[0];
    recovery.add_text(&foreign.qr_payload).unwrap();
    assert!(recovery
        .unlock_shard(&foreign.checksum, &foreign.codewords.join(" "))
        .is_err());
    assert!(recovery.recover().is_err());
}

/// Scanning the same code twice is reported and not counted twice.
#[test]
fn duplicates_are_reported() {
    let backup = make_backup(b"secret", 2, 2, false).unwrap();
    let mut recovery = Recovery::new();
    let shard = &backup.shards[0];
    assert!(matches!(
        recovery.add_text(&shard.qr_payload).unwrap(),
        Scanned::Shard { .. }
    ));
    assert_eq!(
        recovery.add_text(&shard.qr_payload).unwrap(),
        Scanned::Duplicate
    );
    assert_eq!(recovery.status().locked_shards.len(), 1);
}

/// Text that is not ours gives an error instead of a crash.
#[test]
fn foreign_text_is_refused() {
    let mut recovery = Recovery::new();
    for text in ["", "https://example.com", "9123456789", "Pb", "TENON1 S x"] {
        assert!(recovery.add_text(text).is_err(), "accepted {:?}", text);
    }
}

/// The largest allowed secret splits into several QR codes and recovers;
/// one byte more is refused.
#[test]
fn size_limits() {
    let secret = vec![0x5a; MAX_SECRET_BYTES];
    let backup = make_backup(&secret, 2, 2, false).unwrap();
    assert!(backup.main_qr_payloads.len() > 1);
    assert_eq!(recovery_with(&backup, &[0, 1]).recover().unwrap(), secret);

    assert!(make_backup(&vec![0; MAX_SECRET_BYTES + 1], 2, 2, false).is_err());
    assert!(make_backup(b"", 2, 2, false).is_err());
    assert!(make_backup(b"x", 3, 2, false).is_err());
    assert!(make_backup(b"x", 0, 2, false).is_err());
}

/// Every QR text of a backup survives being drawn as a picture and read back.
#[test]
fn qr_codes_read_back() {
    let backup = make_backup(&vec![7u8; 1500], 2, 2, false).unwrap();
    let mut texts = backup.main_qr_payloads.clone();
    texts.push(backup.shards[0].qr_payload.clone());
    texts.push(handoff_shard(&backup.shards[0]));
    for text in texts {
        let (pixels, width, height) = qr_luma(&text, 3).unwrap();
        assert_eq!(scan_luma(&pixels, width, height), vec![text.clone()]);
        assert!(qr_svg(&text).unwrap().starts_with("<svg"));
    }
}

/// A shard handed off phone to phone becomes a PDF, and the main document too.
#[test]
fn handoff_builds_pdfs() {
    let backup = make_backup(&vec![1u8; 2000], 2, 3, false).unwrap();

    let mut receiver = Receiver::new();
    let shard = receiver
        .add_text(&handoff_shard(&backup.shards[1]))
        .unwrap()
        .expect("one code is a whole shard");
    assert_eq!(shard.kind, "key_shard");
    assert!(shard.file_name.contains(&backup.shards[1].id));
    assert!(shard.pdf.starts_with(b"%PDF"));

    let mut receiver = Receiver::new();
    let mut main = None;
    // Reverse order: codes may be scanned in any order.
    for code in handoff_main(&backup).iter().rev() {
        main = receiver.add_text(code).unwrap();
    }
    let main = main.expect("all codes scanned");
    assert_eq!(main.kind, "main_document");
    assert!(main.file_name.contains(&backup.document_id));

    assert!(Receiver::new().add_text("9123").is_err());
}

/// Generated secrets are 43 characters, differ every time, and accept input.
#[test]
fn generated_secrets_are_fresh() {
    let first = generate_secret(b"").unwrap();
    let second = generate_secret(b"").unwrap();
    let third = generate_secret(&[1, 2, 3]).unwrap();
    assert_eq!(first.len(), 43);
    assert_ne!(first, second);
    assert_ne!(second, third);
    assert!(first
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
}

/// The built-in self test (the one the web page offers) passes.
#[test]
fn built_in_self_test_passes() {
    let report = self_test().unwrap();
    assert!(report.starts_with("OK"), "{}", report);
}

/// The printed recovery sheet obeys its layout rules, and every PDF carries it.
///
/// Whether the sheet's steps are *correct* is checked separately by
/// `./build.sh check-paper` (an independent implementation of the steps).
#[test]
fn recovery_sheet_is_printable_and_printed() {
    for (number, line) in RECOVERY_SHEET.lines().enumerate() {
        assert!(line.is_ascii(), "line {} is not plain ASCII", number + 1);
        assert!(
            line.len() <= SHEET_MAX_COLUMNS,
            "line {} is longer than {} characters",
            number + 1,
            SHEET_MAX_COLUMNS
        );
    }

    /// Counts the pages of a PDF made by printpdf (each page object is
    /// written as "/Type/Page" or "/Type /Page"; "/Pages" is the page list).
    fn page_count(pdf: &[u8]) -> usize {
        let text = String::from_utf8_lossy(pdf);
        text.match_indices("/Type")
            .filter(|(at, _)| {
                let rest = text[at + 5..].trim_start();
                rest.starts_with("/Page") && !rest.starts_with("/Pages")
            })
            .count()
    }
    let backup = make_backup(b"secret", 2, 2, false).unwrap();
    assert!(
        page_count(&backup.main_pdf) >= 2,
        "main document has no sheet"
    );
    assert!(
        page_count(&backup.shards[0].pdf) >= 2,
        "key shard has no sheet"
    );
}

/// A break-glass set is opened by its one shard alone, is separate from the
/// normal set, and its shard cannot stand in for a normal shard.
#[test]
fn break_glass_set_opens_alone_and_stays_separate() {
    let secret = b"break glass secret";
    let normal = make_backup(secret, 2, 3, false).unwrap();
    let glass = make_break_glass(secret).unwrap();

    assert_eq!(glass.quorum_size, 1);
    assert_eq!(glass.shards.len(), 1);
    assert_ne!(glass.document_id, normal.document_id);
    assert_eq!(recovery_with(&glass, &[0]).recover().unwrap(), secret);

    // One normal shard plus the break-glass shard must not open the normal set.
    let mut mixed = recovery_with(&normal, &[0]);
    let foreign = &glass.shards[0];
    mixed.add_text(&foreign.qr_payload).unwrap();
    assert!(mixed
        .unlock_shard(&foreign.checksum, &foreign.codewords.join(" "))
        .is_err());
    assert!(mixed.recover().is_err());

    for line in BREAK_GLASS_NOTICE.lines() {
        assert!(line.is_ascii() && line.len() <= SHEET_MAX_COLUMNS);
    }
}

/// The verification report passes for good backups and names the problem for
/// a damaged one.
#[test]
fn verify_backup_passes_good_and_catches_bad() {
    let secret = b"verify me";
    for (quorum, shards) in [(1, 1), (2, 3), (3, 5)] {
        let backup = make_backup(secret, quorum, shards, false).unwrap();
        let checks = verify_backup(&backup, secret);
        assert!(
            checks.iter().all(|check| check.ok),
            "{}-of-{}",
            quorum,
            shards
        );
    }

    // Wrong codewords on one shard: reported, with that shard named.
    let mut damaged = make_backup(secret, 2, 3, false).unwrap();
    damaged.shards[1].codewords = damaged.shards[0].codewords.clone();
    let checks = verify_backup(&damaged, secret);
    let bad: Vec<_> = checks.iter().filter(|check| !check.ok).collect();
    assert!(!bad.is_empty());
    assert!(bad.iter().any(|check| check.detail.contains("key shard 2")));

    // A different secret than the one claimed: reported.
    let backup = make_backup(secret, 2, 3, false).unwrap();
    let checks = verify_backup(&backup, b"something else");
    assert!(checks
        .iter()
        .any(|check| !check.ok && check.detail.contains("different secret")));

    // Many shards: falls back to neighbouring groups and still passes.
    let big = make_backup(secret, 6, 12, false).unwrap();
    let checks = verify_backup(&big, secret);
    assert!(checks.iter().all(|check| check.ok));
    assert!(checks
        .iter()
        .any(|check| check.detail.contains("neighbouring")));
}

/// The version check says yes to this version's codes and no, with the
/// version to use, to a page from another format.
#[test]
fn version_check_accepts_own_and_names_other_versions() {
    let own = check_version(&version_code());
    assert!(own.ok && own.message.contains("correct version"));

    let other = check_version("TENON1 V 9.9.9 paperback-v7");
    assert!(!other.ok);
    assert!(other.message.contains("incorrect version"));
    assert!(other.message.contains("tenon 9.9.9") && other.message.contains("tag v9.9.9"));

    // Same format from a different tenon release still fits.
    assert!(check_version("TENON1 V 0.0.1 paperback-v0").ok);

    let backup = make_backup(b"x", 2, 3, false).unwrap();
    assert!(check_version(&backup.main_qr_payloads[0]).ok);
    assert!(check_version(&backup.shards[0].qr_payload).ok);
    assert!(check_version(&handoff_shard(&backup.shards[0])).ok);

    assert!(!check_version("https://example.com").ok);
    assert!(!check_version("TENON1 V 1.0.0").ok);
}

/// Opens a new recovery holding one locked shard.
///
/// @param payload The shard's QR text.
/// @return The recovery and the shard's checksum.
fn recovery_with_locked(payload: &str) -> (Recovery, String) {
    let mut recovery = Recovery::new();
    match recovery.add_text(payload).unwrap() {
        Scanned::Shard { checksum } => (recovery, checksum),
        other => panic!("expected a shard, got {:?}", other),
    }
}

/// Codewords typed the way people type them (capitals, numbered, one per
/// line, commas) open the shard; real mistakes are refused with a message
/// that points at the mistake.
#[test]
fn codewords_are_forgiving_about_form_and_clear_about_mistakes() {
    let backup = make_backup(b"typing test", 2, 3, false).unwrap();
    let shard = &backup.shards[0];
    let right = shard.codewords.join(" ");

    let numbered: String = shard
        .codewords
        .iter()
        .enumerate()
        .map(|(i, word)| format!("{}. {},\n", i + 1, word.to_uppercase()))
        .collect();
    let (mut recovery, checksum) = recovery_with_locked(&shard.qr_payload);
    recovery.unlock_shard(&checksum, &numbered).unwrap();

    // One misspelled word ("zz" is in no codeword): the message names its position.
    let mut typo = shard.codewords.clone();
    typo[7] = format!("{}zz", typo[7]);
    let (mut recovery, checksum) = recovery_with_locked(&shard.qr_payload);
    let error = recovery
        .unlock_shard(&checksum, &typo.join(" "))
        .unwrap_err();
    assert!(error.contains("word 8"), "{}", error);
    // After a wrong try the right words still work.
    recovery.unlock_shard(&checksum, &right).unwrap();

    // A word missing.
    let (mut recovery, checksum) = recovery_with_locked(&shard.qr_payload);
    let error = recovery
        .unlock_shard(&checksum, &shard.codewords[..23].join(" "))
        .unwrap_err();
    assert!(error.contains("23") && error.contains("24"), "{}", error);

    // Another shard's codewords: valid words, wrong shard.
    let (mut recovery, checksum) = recovery_with_locked(&shard.qr_payload);
    let error = recovery
        .unlock_shard(&checksum, &backup.shards[1].codewords.join(" "))
        .unwrap_err();
    assert!(
        error.contains("not the codewords of this key shard"),
        "{}",
        error
    );

    // Nothing typed.
    let (mut recovery, checksum) = recovery_with_locked(&shard.qr_payload);
    let error = recovery.unlock_shard(&checksum, "  ").unwrap_err();
    assert!(error.contains("24 codewords"), "{}", error);
}

/// Pasted code text may contain spaces and line breaks; a cut-off text is
/// refused. Hand-off codes work in recovery too, and the page's version code
/// is recognised instead of failing as "damaged".
#[test]
fn recovery_accepts_spaced_text_and_handoff_codes() {
    let backup = make_backup(b"paste test", 2, 3, false).unwrap();
    let payload = &backup.shards[0].qr_payload;

    let mut spaced = String::new();
    for (i, c) in payload.chars().enumerate() {
        spaced.push(c);
        if i % 4 == 3 {
            spaced.push_str(if i % 40 == 39 { "\n" } else { " " });
        }
    }
    let mut recovery = Recovery::new();
    assert!(matches!(
        recovery.add_text(&spaced).unwrap(),
        Scanned::Shard { .. }
    ));

    let mut recovery = Recovery::new();
    assert!(recovery.add_text(&payload[..200]).is_err());

    // A whole recovery done from hand-off codes only.
    let mut recovery = Recovery::new();
    for code in handoff_main(&backup) {
        recovery.add_text(&code).unwrap();
    }
    for shard in &backup.shards[..2] {
        assert!(matches!(
            recovery.add_text(&handoff_shard(shard)).unwrap(),
            Scanned::ShardUnlocked { .. }
        ));
    }
    assert_eq!(recovery.recover().unwrap(), b"paste test");

    let mut recovery = Recovery::new();
    assert_eq!(
        recovery.add_text(&version_code()).unwrap(),
        Scanned::Version
    );
    let error = recovery.add_text("TENON1 E abc").unwrap_err();
    assert!(error.contains("randomness"), "{}", error);
}

/// A shard of a different backup is refused when it is unlocked, with the
/// reason, and can then be taken out again.
#[test]
fn mixed_backups_are_refused_with_a_reason() {
    let first = make_backup(b"first", 2, 3, false).unwrap();
    let second = make_backup(b"second", 2, 3, false).unwrap();
    let mut recovery = Recovery::new();
    for (backup, expect_ok) in [(&first, true), (&second, false)] {
        let shard = &backup.shards[0];
        let checksum = match recovery.add_text(&shard.qr_payload).unwrap() {
            Scanned::Shard { checksum } => checksum,
            other => panic!("expected a shard, got {:?}", other),
        };
        let result = recovery.unlock_shard(&checksum, &shard.codewords.join(" "));
        assert_eq!(result.is_ok(), expect_ok);
        if let Err(error) = result {
            assert!(error.contains("different backup"), "{}", error);
            recovery.drop_locked(&checksum);
        }
    }
    let status = recovery.status();
    assert_eq!(
        (status.locked_shards.len(), status.unlocked_shards.len()),
        (0, 1)
    );
}

/// A break-glass document handed off by QR code keeps its break-glass name
/// on the receiving device, and a printed-page code shown to Receive is
/// explained.
#[test]
fn break_glass_handoff_stays_marked() {
    let glass = make_break_glass(b"emergency").unwrap();
    let mut receiver = Receiver::new();
    let shard = receiver
        .add_text(&handoff_shard(&glass.shards[0]))
        .unwrap()
        .unwrap();
    assert!(shard.file_name.starts_with("BREAK-GLASS-key_shard-"));
    let mut main = None;
    for code in handoff_main(&glass) {
        main = receiver.add_text(&code).unwrap();
    }
    assert!(main
        .unwrap()
        .file_name
        .starts_with("BREAK-GLASS-main_document-"));

    let error = Receiver::new()
        .add_text(&glass.shards[0].qr_payload)
        .err()
        .unwrap();
    assert!(error.contains("Recover tab"), "{}", error);
}

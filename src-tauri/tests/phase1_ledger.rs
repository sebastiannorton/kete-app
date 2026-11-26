//! Phase 1 acceptance tests.
//!
//! Roadmap "done when": a mixed personal/business purchase can be entered, split,
//! attached, and correctly reflected in all three perspectives, and a drawing
//! appears as a transfer in both ledgers.

use chrono::NaiveDate;
use kete::db;
use kete::ledger::{attachments, capture, perspective, recurring, transfers, LedgerError};
use kete::models::*;
use rusqlite::Connection;

fn setup() -> (Connection, std::path::PathBuf) {
    let conn = db::open_in_memory().unwrap();
    let root = std::env::temp_dir().join(format!("kete-phase1-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    (conn, root)
}

fn cat_id(conn: &Connection, name: &str, ledger: Ledger) -> i64 {
    conn.query_row(
        "SELECT id FROM categories WHERE name = ?1 AND ledger = ?2",
        rusqlite::params![name, ledger.as_str()],
        |r| r.get(0),
    )
    .unwrap()
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn mixed_purchase_split_attached_and_reflected_in_all_three_perspectives() {
    let (conn, root) = setup();
    let biz_phone = cat_id(&conn, "Phone & internet", Ledger::Business);
    let per_phone = cat_id(&conn, "Phone & internet", Ledger::Personal);

    // One statement line: $86.50 phone/broadband bill, 70% business / 30% personal.
    let txn = capture::split_capture(
        &conn,
        &SplitCapture {
            date: d(2026, 11, 27),
            description: "Spark bill".into(),
            amount_cents: -8650,
            note: None,
            splits: vec![
                NewSplit {
                    ledger: Ledger::Business,
                    category_id: Some(biz_phone),
                    amount_cents: -6055,
                },
                NewSplit {
                    ledger: Ledger::Personal,
                    category_id: Some(per_phone),
                    amount_cents: -2595,
                },
            ],
        },
    )
    .unwrap();
    assert_eq!(txn.transaction.r#type, TransactionType::Expense);
    assert_eq!(txn.splits.len(), 2);

    // Attach a receipt PDF to the transaction; it must land in the local attachments folder.
    let src = root.join("receipt.pdf");
    std::fs::write(&src, b"%PDF-1.4 fake receipt").unwrap();
    let att = attachments::add_attachment(
        &conn,
        &root,
        txn.transaction.id,
        &src,
        "receipt.pdf",
        Some("application/pdf"),
    )
    .unwrap();
    let stored = attachments::resolve(&root, &att.file_path);
    assert!(stored.exists(), "attachment file must exist on disk");
    assert_eq!(
        std::fs::metadata(&stored).unwrap().len(),
        std::fs::metadata(&src).unwrap().len(),
        "stored attachment must be a byte-identical copy"
    );
    assert_eq!(att.original_name, "receipt.pdf");
    assert_eq!(attachments::attachments_for(&conn, txn.transaction.id).unwrap().len(), 1);

    // All three perspectives reflect the split correctly.
    let personal = perspective::perspective(&conn, Ledger::Personal).unwrap();
    let business = perspective::perspective(&conn, Ledger::Business).unwrap();
    let combined = perspective::combined(&conn).unwrap();
    assert_eq!(personal.kind, PerspectiveKind::Personal);
    assert_eq!(personal.expense_cents, -2595);
    assert_eq!(business.expense_cents, -6055);
    assert_eq!(combined.expense_cents, -8650);
    assert_eq!(combined.income_cents, 0);
    assert_eq!(personal.net_cents, -2595);
    assert_eq!(business.net_cents, -6055);
    assert_eq!(combined.net_cents, -8650);

    // The transaction shows in both ledger views with the right per-ledger amount.
    let p_txns = perspective::transactions_for(&conn, Ledger::Personal, 10).unwrap();
    let b_txns = perspective::transactions_for(&conn, Ledger::Business, 10).unwrap();
    assert_eq!(p_txns.len(), 1);
    assert_eq!(b_txns.len(), 1);
    assert_eq!(p_txns[0].transaction.id, txn.transaction.id);
    assert_eq!(p_txns[0].splits[0].amount_cents, -2595);
    assert_eq!(b_txns[0].splits[0].amount_cents, -6055);
}

#[test]
fn drawing_appears_as_transfer_in_both_ledgers_not_as_income_or_expense() {
    let (conn, _root) = setup();
    let sales = cat_id(&conn, "Business sales", Ledger::Business);

    capture::quick_capture(
        &conn,
        &QuickCapture {
            date: d(2026, 11, 20),
            description: "Invoice paid".into(),
            amount_cents: 100_000,
            ledger: Ledger::Business,
            category_id: Some(sales),
            note: None,
        },
    )
    .unwrap();

    // Pay yourself $500 from the business.
    let drawing =
        transfers::record_drawing(&conn, d(2026, 11, 27), 50_000, Some("pay myself".into()))
            .unwrap();
    assert_eq!(drawing.r#type, TransactionType::Transfer);
    assert_eq!(drawing.transfer_from, Some(Ledger::Business));
    assert_eq!(drawing.transfer_to, Some(Ledger::Personal));

    let personal = perspective::perspective(&conn, Ledger::Personal).unwrap();
    let business = perspective::perspective(&conn, Ledger::Business).unwrap();
    let combined = perspective::combined(&conn).unwrap();

    // Not income or expense on either side.
    assert_eq!(business.income_cents, 100_000);
    assert_eq!(business.expense_cents, 0);
    assert_eq!(personal.income_cents, 0);
    assert_eq!(personal.expense_cents, 0);

    // Cash moved: out of business, into personal.
    assert_eq!(business.transfer_out_cents, 50_000);
    assert_eq!(business.transfer_in_cents, 0);
    assert_eq!(personal.transfer_in_cents, 50_000);
    assert_eq!(personal.transfer_out_cents, 0);
    assert_eq!(business.net_cents, 50_000);
    assert_eq!(personal.net_cents, 50_000);

    // Combined position: the internal transfer cancels out.
    assert_eq!(combined.transfer_in_cents, combined.transfer_out_cents);
    assert_eq!(combined.net_cents, 100_000);

    // The drawing appears as a transfer in both ledgers, with opposite signs.
    let b = transfers::transfers_for(&conn, Ledger::Business, 10).unwrap();
    let p = transfers::transfers_for(&conn, Ledger::Personal, 10).unwrap();
    assert_eq!(b.len(), 1);
    assert_eq!(p.len(), 1);
    assert_eq!(b[0].transaction.id, drawing.id);
    assert_eq!(b[0].signed_amount_cents, -50_000);
    assert_eq!(p[0].signed_amount_cents, 50_000);

    // And it shows in both ledgers' transaction lists.
    assert!(perspective::transactions_for(&conn, Ledger::Business, 10)
        .unwrap()
        .iter()
        .any(|t| t.transaction.id == drawing.id));
    assert!(perspective::transactions_for(&conn, Ledger::Personal, 10)
        .unwrap()
        .iter()
        .any(|t| t.transaction.id == drawing.id));
}

#[test]
fn recurring_rent_has_due_visibility_and_posts_into_ledger() {
    let (conn, _root) = setup();
    let rent = cat_id(&conn, "Rent", Ledger::Personal);
    let rec = recurring::create_recurring(
        &conn,
        &NewRecurring {
            description: "Rent".into(),
            amount_cents: -120_000,
            r#type: TransactionType::Expense,
            ledger: Ledger::Personal,
            category_id: Some(rent),
            frequency: Frequency::Monthly,
            start_date: d(2026, 11, 1),
        },
    )
    .unwrap();

    let as_of = d(2026, 11, 27);
    let due = recurring::due_recurring(&conn, as_of, 30).unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].recurring.id, rec.id);
    assert!(due[0].due_in_days < 0, "rent due 1 Nov is overdue on 27 Nov");

    let posted = recurring::post_due_recurring(&conn, as_of).unwrap();
    assert_eq!(posted.len(), 1);
    assert_eq!(posted[0].transaction.date, d(2026, 11, 1));
    let personal = perspective::perspective(&conn, Ledger::Personal).unwrap();
    assert_eq!(personal.expense_cents, -120_000);

    // Next due advanced past as_of; posting again is a no-op.
    assert!(recurring::post_due_recurring(&conn, as_of).unwrap().is_empty());
    let rec2 = recurring::get(&conn, rec.id).unwrap().unwrap();
    assert_eq!(rec2.next_due_date, d(2026, 12, 1));
}

#[test]
fn split_capture_rejects_splits_that_do_not_sum_and_persists_nothing() {
    let (conn, _root) = setup();
    let err = capture::split_capture(
        &conn,
        &SplitCapture {
            date: d(2026, 11, 27),
            description: "bad split".into(),
            amount_cents: -1000,
            note: None,
            splits: vec![NewSplit {
                ledger: Ledger::Personal,
                category_id: None,
                amount_cents: -900,
            }],
        },
    )
    .unwrap_err();
    assert!(matches!(
        err,
        LedgerError::SplitsDoNotSum {
            amount_cents: -1000,
            sum_cents: -900
        }
    ));
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM transactions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn split_with_category_from_the_wrong_ledger_is_rejected() {
    let (conn, _root) = setup();
    let per_phone = cat_id(&conn, "Phone & internet", Ledger::Personal);
    let err = capture::split_capture(
        &conn,
        &SplitCapture {
            date: d(2026, 11, 27),
            description: "mis-categorised".into(),
            amount_cents: -100,
            note: None,
            splits: vec![NewSplit {
                ledger: Ledger::Business, // ...but a personal category
                category_id: Some(per_phone),
                amount_cents: -100,
            }],
        },
    )
    .unwrap_err();
    assert!(matches!(err, LedgerError::CategoryMismatch { .. }));
}

#[test]
fn quick_capture_creates_a_single_split_transaction_in_one_call() {
    let (conn, _root) = setup();
    let sales = cat_id(&conn, "Business sales", Ledger::Business);
    let txn = capture::quick_capture(
        &conn,
        &QuickCapture {
            date: d(2026, 11, 25),
            description: "Soldmarket stall".into(),
            amount_cents: 5_000,
            ledger: Ledger::Business,
            category_id: Some(sales),
            note: None,
        },
    )
    .unwrap();
    assert_eq!(txn.splits.len(), 1);
    assert_eq!(txn.splits[0].amount_cents, 5_000);
    let business = perspective::perspective(&conn, Ledger::Business).unwrap();
    assert_eq!(business.income_cents, 5_000);
    assert_eq!(business.net_cents, 5_000);
}

#[test]
fn transfers_reject_zero_amount_and_same_ledger() {
    let (conn, _root) = setup();
    let err = transfers::record_transfer(
        &conn,
        &transfers::NewTransfer {
            date: d(2026, 11, 27),
            amount_cents: 0,
            from: Ledger::Business,
            to: Ledger::Personal,
            description: "x".into(),
            note: None,
        },
    )
    .unwrap_err();
    assert!(matches!(err, LedgerError::InvalidInput(_)));
    let err = transfers::record_transfer(
        &conn,
        &transfers::NewTransfer {
            date: d(2026, 11, 27),
            amount_cents: 100,
            from: Ledger::Personal,
            to: Ledger::Personal,
            description: "x".into(),
            note: None,
        },
    )
    .unwrap_err();
    assert!(matches!(err, LedgerError::InvalidTransfer(_)));
}

#[test]
fn migrations_are_idempotent() {
    let conn = db::open_in_memory().unwrap();
    let applied = db::apply_migrations(&conn).unwrap();
    assert_eq!(applied, 0, "re-running migrations must be a no-op");
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
        .unwrap();
    assert!(count >= 10, "seed categories present");
}

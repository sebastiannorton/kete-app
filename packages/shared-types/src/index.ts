// TypeScript mirror of src-tauri/src/models/*. Keep in sync with the Rust structs.
// (serde rename_all = "lowercase" on the Rust side -> string literals below.)

export type Ledger = "personal" | "business";
export type CategoryKind = "income" | "expense";
export type TransactionType = "expense" | "income" | "transfer";
export type Frequency = "weekly" | "fortnightly" | "monthly" | "yearly";
export type PerspectiveKind = "personal" | "business" | "combined";
export type Mode = "simple" | "advanced";

export interface Category {
  id: number;
  name: string;
  ledger: Ledger;
  kind: CategoryKind;
  ir3_code: string | null;
}

export interface Transaction {
  id: number;
  date: string; // ISO YYYY-MM-DD
  description: string;
  /** Signed cents: negative = money out, positive = money in; transfers store positive magnitude. */
  amount_cents: number;
  type: TransactionType;
  transfer_from: Ledger | null;
  transfer_to: Ledger | null;
  note: string | null;
  created_at: string;
}

export interface Split {
  id: number;
  transaction_id: number;
  ledger: Ledger;
  category_id: number | null;
  amount_cents: number;
}

export interface TransactionWithSplits {
  transaction: Transaction;
  splits: Split[];
}

export interface NewSplit {
  ledger: Ledger;
  category_id: number | null;
  amount_cents: number;
}

export interface QuickCapture {
  date: string;
  description: string;
  amount_cents: number;
  ledger: Ledger;
  category_id: number | null;
  note: string | null;
}

export interface SplitCapture {
  date: string;
  description: string;
  amount_cents: number;
  note: string | null;
  splits: NewSplit[];
}

export interface Attachment {
  id: number;
  transaction_id: number;
  file_path: string; // relative to the attachments root
  original_name: string;
  mime_type: string | null;
  size_bytes: number;
  added_at: string;
}

export interface Recurring {
  id: number;
  description: string;
  amount_cents: number;
  type: TransactionType;
  ledger: Ledger;
  category_id: number | null;
  frequency: Frequency;
  next_due_date: string;
  active: boolean;
}

export interface NewRecurring {
  description: string;
  amount_cents: number;
  type: TransactionType;
  ledger: Ledger;
  category_id: number | null;
  frequency: Frequency;
  start_date: string;
}

export interface RecurringDue {
  recurring: Recurring;
  /** negative = overdue */
  due_in_days: number;
}

export interface Perspective {
  kind: PerspectiveKind;
  income_cents: number;
  expense_cents: number; // negative
  transfer_in_cents: number;
  transfer_out_cents: number;
  net_cents: number;
}

export interface TransferView {
  transaction: Transaction;
  signed_amount_cents: number;
}

export interface Settings {
  mode: Mode | null; // null until first run (onboarding)
  invoicing_enabled: boolean;
  gst_registered: boolean;
  attachments_root: string | null;
  invoice_archive_root: string | null;
  backup_root: string | null;
  trading_name: string | null;
  gst_number: string | null;
}

export interface Tooltip {
  id: string;
  title: string;
  /** what it does, in plain language */
  what: string;
  /** why you would use it */
  why: string;
  /** when you would not */
  when_not: string;
}

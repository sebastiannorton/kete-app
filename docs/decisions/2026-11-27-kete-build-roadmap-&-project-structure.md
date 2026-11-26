# Kete: Build Roadmap & Project Structure

**Product:** Offline desktop financial companion for small-operation NZ sole traders and individuals.
**Platforms:** macOS and Windows.
**Core promise:** Your data never leaves your device. The business exists to serve your life, and the app shows you both.

---

## 1. Product principles

1. **Data sovereignty.** No accounts, no cloud, no telemetry, no network code compiled into the app at all. Every export is a file the user owns and can put anywhere (USB, Google Drive, paper printout). Restore must be one click and verified.
2. **Data integrity.** Tax figures are never a black box. Every number ships with a calculation receipt: the rule, the rates used, the plain-language formula, and the formula with actual values substituted. NZ rates live in a versioned data file citing the IRD schedule and tax year.
3. **The business serves the person.** Personal and business finances are equal partners in the app, clearly separated, and shown together. The dashboard answers "how is my business serving my life?", not just "business number go up".
4. **Plain, honest language.** NZ spelling. Every option, toggle, and export has a tooltip (question-mark icon) explaining in simple terms what it does, why you would use it, and when you would not. No accounting jargon without a plain-language translation.
5. **Nothing hidden.** Features are either fully working or not present. Simple mode hides complexity without lying about it.

## 2. Personas

| Persona | Profile | What Kete must nail |
|---|---|---|
| **Side hustler** | Under $60k, not GST-registered, usually has a PAYE day job | Correct tax on top of salary, GST threshold tripwire, painless IR3 |
| **Established sole trader** | $60k–150k, GST-registered | Invoicing, GST returns, provisional tax timing, deduction helpers |
| **Out of scope** | $150k+ revenue | Do not chase; they will graduate to Xero/hnry |

### Persona assumptions baked into decisions
- Most sub-$60k users have a salary job. The tax engine must accept salary income and PAYE already deducted, and compute marginal tax correctly. Student loan repayments (SL on total income) must be handled or clearly flagged.
- Users open the app weekly at best. Capture speed beats customisation.
- The once-a-year IR3 moment is the feature people recommend the app for. Everything builds toward it.

## 3. Settled feature decisions

### Modes and toggles
- **Simple mode / Advanced mode**, chosen at first run and changeable in settings.
- **Invoicing toggle.** Off = all invoicing UI, settings, and dashboard widgets hidden. On = full invoicing present.
- **GST toggle.** Drives GST handling in ledgers, tax engine, and legal invoice compliance.
- **Advanced-only features:** depreciation, forecasting suite. Visible and enabled only in Advanced mode.
- Rule: hide, never remove. Advanced features keep their data intact when switching back to Simple.

### Personal + business, together
- Three dashboard perspectives: **Personal**, **Business**, and **Combined position**.
- Business metrics and goals, and lifestyle metrics and goals, are separate and equally weighted.
- **Drawings/transfers** are a first-class transaction type: paying yourself moves money from business to personal without falsely counting as expense or income on either side.
- Concrete human framing: the dashboard shows what the business funds in the person's life (goal progress, drawings taken, set-aside buffer), not just profit trends.
- Optional "time spent on business" input enables an honest profit-per-hour figure.

### Ledgers and capture
- Fast capture: under 10 seconds for a basic transaction.
- **Split transactions:** one statement line divisible across personal/business and across categories (e.g. 70% business / 30% personal phone bill).
- Recurring transactions (rent, subscriptions, insurance) with due-date visibility.
- **Receipt attachments:** drag a photo or PDF onto a transaction; stored in a local attachments folder referenced by the ledger.
- Bank CSV import with a learning mapper (remembers column mappings and category rules per bank).

### Tax engine
- Income tax with day-job income + PAYE entered; correct marginal calculation.
- ACC earners' levy; provisional tax (standard/estimation/ratio methods selectable, method named on the receipt); student loan repayments.
- **GST threshold tripwire:** rolling 12-month turnover tracker with escalating warnings as the user approaches the registration threshold.
- Provisional tax timing calendar widget on the dashboard with payment dates and amounts.
- Calculation receipts everywhere, exportable; tax rates in a versioned JSON data package citing the IRD schedule and tax year, with an update mechanism delivered as a file (see Phase 8).

### Invoicing (toggle-gated)
- Trading name + logo, customisable invoice layout.
- Quotes/estimates that convert to invoices.
- **Legal compliance enforced when GST is on:** GST number, "tax invoice" wording, date, description, GST-inclusive/exclusive amounts.
- Export to PDF; every exported PDF is automatically stored in a user-chosen **invoice archive folder** (fully exportable itself).
- Unpaid invoices appear as money owed on the dashboard; marking an invoice paid creates the income transaction in the ledger automatically.
- **Record-an-external-invoice:** quick entry for invoices written on paper or elsewhere, so Kete is complementary, not the forced source of truth.
- **Customers:** add as you go, with a save-for-later vs one-off choice; import from CSV; view, export, and delete the contact list at will.

### Deduction helpers
- Home office: fixed-rate method or floor-area apportionment.
- Vehicle: KM logbook using IRD kilometre rates.
- Phone/internet percentage split.
- Category set aligned to the IR3 expense schedule so the tax pack maps directly.

### AI integration (Phase 9)
- **Context Pack export (primary):** a self-contained markdown/JSON file with financial summaries and calculation receipts, in full or sanitised (names, account numbers, vendor details stripped). Works with any chatbot including chatgpt.com.
- **Local MCP server (secondary, opt-in):** loopback-only (127.0.0.1) with a per-session token shown in the app. For desktop harness users (Claude Desktop, VS Code agents).

## 4. Architecture

```mermaid
flowchart TD
  UI["Frontend: React + TypeScript + Vite (port of existing HTML layout)"]
  Core["Tauri 2 shell (macOS + Windows)"]
  Rust["Rust backend (no HTTP client compiled in)"]
  DB[("SQLite (local, single file)")]
  Tax["Tax engine + calculation receipts"]
  TaxData[("Versioned NZ tax rates JSON, IRD-cited")]
  Files[("Local folders: attachments, invoice archive, backups")]
  Import["CSV import + learning mapper"]
  Invoice["Invoice generator + PDF"]
  MCP["Optional loopback MCP server (off by default)"]
  UI --> Core --> Rust
  Rust --> DB
  Rust --> Tax --> TaxData
  Rust --> Import
  Rust --> Invoice --> Files
  Rust --> Files
  MCP --> DB
```

**Stack decisions**

| Layer | Choice | Why |
|---|---|---|
| Desktop shell | Tauri 2 | ~5–15 MB bundles, native webviews, Rust backend, network-free by construction |
| Backend | Rust (rusqlite for SQLite) | Fast, safe file I/O and CSV parsing; zero network capability is a compile-time guarantee |
| Frontend | React + TypeScript + Vite | Preserves the existing HTML app's layout and functionality as components; widest ecosystem and AI-coding familiarity |
| Data | SQLite single-file DB + JSON snapshot format | Reliable, inspectable, trivially backed up; JSON snapshot remains the migration format |
| Tax data | Versioned JSON package, bundled and updatable via file | User can see exactly which tax year's rates produced their numbers |
| PDF | Typst (Rust) or webview print-to-PDF, decided in Phase 4 | Deterministic, offline PDF invoices |
| Tests | Rust unit tests for tax engine with golden cases; Playwright smoke tests for UI | The tax engine is the thing that must never silently break |

## 5. Project structure

```
kete/
├── src-tauri/                  # Rust backend
│   ├── src/
│   │   ├── main.rs             # Tauri entry, feature-flag registration
│   │   ├── db/
│   │   │   ├── mod.rs           # connection, migrations
│   │   │   └── schema/          # ordered migration files
│   │   ├── models/              # transaction, split, invoice, customer, goal...
│   │   ├── ledger/              # capture, splits, transfers/drawings, recurring
│   │   ├── import/              # CSV engine, learning mapper, bank profiles
│   │   ├── tax/
│   │   │   ├── engine.rs        # income tax, ACC, SL, provisional
│   │   │   ├── gst.rs           # threshold tripwire, GST returns
│   │   │   ├── receipts.rs      # calculation receipt objects
│   │   │   └── tests/           # golden-case fixtures
│   │   ├── invoicing/
│   │   │   ├── generator.rs     # quote/invoice composition
│   │   │   ├── compliance.rs     # GST legal requirements enforcement
│   │   │   └── pdf.rs           # PDF render + archive folder writing
│   │   ├── deductions/          # home office, vehicle KM, phone/internet
│   │   ├── backup/              # full backup, restore + verify, exports
│   │   ├── ai/
│   │   │   ├── context_pack.rs  # full + sanitised exports
│   │   │   └── mcp.rs           # loopback MCP, feature-flagged, default off
│   │   └── settings/            # modes, toggles, tooltip content registry
│   ├── tauri.conf.json
│   └── Cargo.toml
├── src/                         # React frontend
│   ├── views/
│   │   ├── dashboard/           # Personal / Business / Combined perspectives
│   │   ├── ledger/
│   │   ├── invoices/
│   │   ├── tax/
│   │   ├── settings/
│   │   └── onboarding/          # first-run: modes, GST, day-job income
│   ├── components/              # Tooltip, QuickCapture, SplitEditor...
│   ├── lib/                     # types matching Rust models (Tauri commands)
│   └── styles/                  # port of existing app styling
├── packages/
│   ├── tax-data-nz/             # versioned rates JSON + citation metadata
│   └── shared-types/            # TS types generated from Rust structs
├── docs/
│   ├── decisions/               # dated decision log (like this document)
│   ├── tax-receipts-spec/       # receipt object format + examples
│   └── privacy-guarantees.md    # what "offline" means, verifiable claims
└── .github/workflows/           # build, test, sign, release (macOS + Windows)
```

## 6. Build phases

### Phase 0: Foundations (scaffold + guarantees)
Repo, CI (build + test on macOS and Windows), Tauri 2 shell with a placeholder of the existing HTML layout, SQLite schema and migrations, settings and mode framework (Simple/Advanced, invoicing/GST toggles), tooltip content registry (single source, plain-language copy), tax-data package schema with citation fields.
**Done when:** the shell builds and runs offline on both platforms, modes persist, and the privacy-guarantees doc states what "offline" means and how it is verified.

### Phase 1: Ledgers and capture
Personal/business/combined ledgers, quick capture under 10 seconds, split transactions across ledgers and categories, drawings/transfers, recurring transactions, receipt attachments in a local attachments folder.
**Done when:** a mixed personal/business purchase can be entered, split, attached, and correctly reflected in all three perspectives, and a drawing appears as a transfer in both ledgers.

### Phase 2: Bank CSV import
Column-mapping UI, learning mapper with per-bank memory, category rules, deduplication, import preview with confidence indicators.
**Done when:** an unmapped bank CSV imports, learns its mapping, and a re-import of the same bank needs under a minute of user attention.

### Phase 3: Tax engine
Day-job income + PAYE input, marginal income tax, ACC, student loan, provisional tax with selectable method, GST threshold tripwire, provisional tax timing calendar widget, calculation receipts everywhere, versioned rates with IRD citations visible in the UI.
**Done when:** golden-case tests (side hustler with salary; GST-registered trader at $90k) match IRD-calculated expectations, and every figure in the tax view opens a receipt showing the formula with substituted values.

### Phase 4: Invoicing
Invoicing toggle wiring (full hide when off), customers (add/save-or-one-off/import/export/delete), trading name + logo, quotes that convert, GST legal compliance enforcement, PDF export, invoice archive folder, unpaid invoices as money owed, mark-paid flow into the ledger, record-an-external-invoice quick entry.
**Done when:** a GST-registered user can create a compliant invoice from a saved customer, export the PDF (archived automatically), mark it paid, and see income plus receivables update everywhere.

### Phase 5: Dashboard, goals, and forecasting
Three dashboard perspectives, lifestyle vs business metrics and goals, multiple tracked goals, combined position view (what the business funds in your life), optional time tracking for profit-per-hour, simple 12-month projection for everyone, advanced forecasting and depreciation visible only in Advanced mode.
**Done when:** a user can set a personal goal (e.g. savings target) and a business goal, and see both alongside the combined position without switching to Advanced.

### Phase 6: Tax-time pack
One-click IR3-ready tax pack: ledgers, income/expense summaries mapped to the IR3 schedule, GST summary if registered, all calculation receipts, audit trail, exportable as CSV + PDF.
**Done when:** the pack contains everything an accountant or IRD needs, with the math shown, generated in one click.

### Phase 7: Data sovereignty suite
Full one-click backup to any user-chosen folder (SQLite + attachments + invoice archive + settings) with restore-and-verify, JSON snapshot export/import retained for migration, plain-language tooltips on every export with "why you would / would not" guidance.
**Done when:** a user can back up to a USB drive, wipe the app, restore, and verify byte-level data integrity with no data loss.

### Phase 8: Desktop packaging and updates
Code signing (Apple Developer ID + notarisation; Windows EV cert), .dmg and .msi installers, **manual offline update**: tax-data and app updates delivered as downloadable files the user installs deliberately, no auto-updater, no phoning home.
**Done when:** a clean macOS and Windows machine installs the signed app, and the app's network-free status is verified (no outbound connections over a full month of use patterns).

### Phase 9: AI integration
Context Pack export (full + sanitised) from the settings area, opt-in loopback MCP server with per-session token, tooltip explaining exactly what each exposes and the limits of browser-based chatbots.
**Done when:** a sanitised Context Pack answers tax questions correctly in a web chatbot, and the MCP server serves a desktop harness strictly over loopback with token auth, default off.

## 7. Deferred / out of scope

- Mobile companion app (later roadmap; noted, not planned)
- Bank API integrations, cloud sync, accounts, e-invoicing, payroll, automatic IRD filing
- Auto-update over the network (incompatible with the offline guarantee)
- Multi-user / shared access
- Users above $150k revenue (accept graduation to other platforms)

## 8. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Tax engine errors silently wrong | Golden-case tests per release; receipts make errors visible to users; versioned rates with citations |
| Mode/toggle matrix becomes untestable | Only three toggles (mode, invoicing, GST); hide-don't-remove rule; test matrix per phase covers toggle states |
| Data loss from single-device reality | Phase 7 backup with verify; dashboard nudge if no backup in N days |
| "Business serving your life" becomes vague decoration | Concrete inputs only: drawings, goals, hours, set-aside; no vanity metrics |
| PDF/invoice scope creep toward full accounting | Invoicing stays generation + storage; complementary positioning is explicit in UX copy |
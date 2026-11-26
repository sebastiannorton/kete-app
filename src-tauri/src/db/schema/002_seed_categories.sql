-- 002_seed_categories: starter category set. IR3 schedule mapping (ir3_code) is filled in Phase 6.

INSERT INTO categories (name, ledger, kind, ir3_code) VALUES
    ('Salary / wages',        'personal', 'income',  NULL),
    ('Business sales',        'business', 'income',  NULL),
    ('Groceries',             'personal', 'expense', NULL),
    ('Rent',                  'personal', 'expense', NULL),
    ('Phone & internet',      'personal', 'expense', NULL),
    ('Phone & internet',      'business', 'expense', NULL),
    ('Vehicle expenses',      'business', 'expense', NULL),
    ('Home office',           'business', 'expense', NULL),
    ('Other',                 'personal', 'expense', NULL),
    ('Other',                 'business', 'expense', NULL);

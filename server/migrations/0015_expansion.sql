-- Espansione 6: maestria di classe, mestieri, mercato, mercanti, posta, nemesi.

-- Seconda scuola, reazione, carattere e storia di ogni unità.
ALTER TABLE roster ADD COLUMN second TEXT;
ALTER TABLE roster ADD COLUMN reflex TEXT;
ALTER TABLE roster ADD COLUMN temper TEXT;
ALTER TABLE roster ADD COLUMN story TEXT NOT NULL DEFAULT '';

-- Il nome con cui un'unità ha combattuto: anche gli avversari dell'IA ne hanno uno.
ALTER TABLE match_units ADD COLUMN name TEXT;

-- Punti di maestria e talenti scelti, per unità e classe.
CREATE TABLE roster_jobs (
    roster_id  INTEGER NOT NULL REFERENCES roster(id) ON DELETE CASCADE,
    class      TEXT    NOT NULL,
    points     INTEGER NOT NULL DEFAULT 0,
    talents    TEXT    NOT NULL DEFAULT '0.0.0',
    PRIMARY KEY (roster_id, class)
);

-- Esperienza nei mestieri della bottega.
CREATE TABLE crafts (
    account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    craft       TEXT    NOT NULL,
    xp          INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account_id, craft)
);

-- Mercato fra giocatori. `seller_id` nullo: inserzione di un mercante (`merchant`).
-- `good`: chiave dell'oggetto, oppure `m.<materiale>`.
CREATE TABLE market_listings (
    id          INTEGER PRIMARY KEY,
    seller_id   INTEGER REFERENCES accounts(id) ON DELETE CASCADE,
    merchant    TEXT,
    good        TEXT    NOT NULL,
    qty         INTEGER NOT NULL CHECK (qty >= 0),
    -- Prezzo di uno (vendita) o base d'asta (tutto il lotto).
    price       INTEGER NOT NULL CHECK (price > 0),
    auction     INTEGER NOT NULL DEFAULT 0,
    buyout      INTEGER,
    bid         INTEGER,
    bidder_id   INTEGER REFERENCES accounts(id) ON DELETE SET NULL,
    bidder_ai   TEXT,
    bids        INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL,
    ends_at     INTEGER NOT NULL,
    status      TEXT    NOT NULL DEFAULT 'open'
);
CREATE INDEX market_open ON market_listings(status, ends_at);
CREATE INDEX market_seller ON market_listings(seller_id, status);

-- Richieste d'acquisto: le monete sono già versate (qty × price).
CREATE TABLE market_orders (
    id          INTEGER PRIMARY KEY,
    account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    want        TEXT    NOT NULL,
    qty         INTEGER NOT NULL CHECK (qty >= 0),
    price       INTEGER NOT NULL CHECK (price > 0),
    created_at  INTEGER NOT NULL,
    ends_at     INTEGER NOT NULL,
    status      TEXT    NOT NULL DEFAULT 'open'
);
CREATE INDEX market_orders_open ON market_orders(status, ends_at);

-- Storico delle vendite (prezzo di uno).
CREATE TABLE market_sales (
    id         INTEGER PRIMARY KEY,
    good       TEXT    NOT NULL,
    grp        TEXT    NOT NULL,
    qty        INTEGER NOT NULL,
    price      INTEGER NOT NULL,
    seller_id  INTEGER,
    buyer      TEXT    NOT NULL,
    at         INTEGER NOT NULL
);
CREATE INDEX market_sales_grp ON market_sales(grp, at);

-- Posta: consegne del mercato, ricavi, doni, trofei.
CREATE TABLE mail (
    id          INTEGER PRIMARY KEY,
    account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    subject     TEXT    NOT NULL,
    body        TEXT    NOT NULL DEFAULT '',
    coins       INTEGER NOT NULL DEFAULT 0,
    -- [[bene, quantità], ...]
    goods       TEXT    NOT NULL DEFAULT '[]',
    created_at  INTEGER NOT NULL,
    claimed_at  INTEGER
);
CREATE INDEX mail_account ON mail(account_id, claimed_at);

-- Fiducia dei mercanti.
CREATE TABLE merchant_trust (
    account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    merchant    TEXT    NOT NULL,
    points      INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account_id, merchant)
);

-- La visita di oggi a un mercante: cosa si è già comprato, prezzi concordati,
-- pazienza rimasta, borsa del mercante, commessa consegnata.
CREATE TABLE merchant_visits (
    account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    merchant    TEXT    NOT NULL,
    day         INTEGER NOT NULL,
    state       TEXT    NOT NULL DEFAULT '{}',
    PRIMARY KEY (account_id, merchant)
);

-- Nemesi: avversari che si ricordano del giocatore.
CREATE TABLE nemeses (
    id          INTEGER PRIMARY KEY,
    account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    setup       TEXT    NOT NULL,
    name        TEXT    NOT NULL,
    class       TEXT    NOT NULL,
    people      TEXT    NOT NULL,
    temper      TEXT    NOT NULL,
    story       TEXT    NOT NULL DEFAULT '',
    level       INTEGER NOT NULL,
    -- Scontri vinti e persi contro il giocatore.
    wins        INTEGER NOT NULL DEFAULT 1,
    losses      INTEGER NOT NULL DEFAULT 0,
    -- Vittime tra le unità del giocatore.
    kills       INTEGER NOT NULL DEFAULT 0,
    born_at     INTEGER NOT NULL,
    last_at     INTEGER NOT NULL,
    beaten_at   INTEGER
);
CREATE INDEX nemeses_account ON nemeses(account_id, beaten_at);

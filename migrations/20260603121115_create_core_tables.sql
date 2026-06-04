CREATE TABLE customers (
    id UUID PRIMARY KEY,
    business_id UUID NOT NULL REFERENCES businesses(id),

    name TEXT NOT NULL,
    email TEXT NOT NULL,

    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE invoices (
    id UUID PRIMARY KEY,

    business_id UUID NOT NULL REFERENCES businesses(id),

    customer_id UUID NOT NULL REFERENCES customers(id),

    state TEXT NOT NULL CHECK (
        state IN ('DRAFT', 'OPEN', 'PAID', 'VOID', 'UNCOLLECTIBLE')
    ),
    total_cents BIGINT NOT NULL,

    due_date TIMESTAMP NOT NULL,

    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);


CREATE TABLE invoice_line_items (
    id UUID PRIMARY KEY,

    invoice_id UUID NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,

    description TEXT NOT NULL,

    quantity INTEGER NOT NULL,

    unit_amount_cents BIGINT NOT NULL
);

CREATE TABLE payment_attempts (
    id UUID PRIMARY KEY,
    invoice_id UUID NOT NULL REFERENCES invoices(id) on DELETE CASCADE,
    status TEXT NOT NULL,
    psp_reference TEXT,
    failure_code TEXT,

    idempotency_key TEXT NOT NULL UNIQUE,

    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE webhook_endpoints (
    id UUID PRIMARY KEY,

    business_id UUID NOT NULL REFERENCES businesses(id),

    url TEXT NOT NULL,

    secret TEXT NOT NULL,

    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE webhook_events (
    id UUID PRIMARY KEY,
    business_id UUID NOT NULL REFERENCES businesses(id),
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    status TEXT NOT NULL,
    retry_count INTEGER NOT NULL DEFAULT 0,
    next_retry_at TIMESTAMP NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_webhook_retry
ON webhook_events(status, next_retry_at);


CREATE INDEX idx_customers_business
ON customers(business_id);
CREATE INDEX idx_invoice_business
ON invoices(business_id);

CREATE INDEX idx_invoice_state
ON invoices(state);
CREATE INDEX idx_payment_invoice
ON payment_attempts(invoice_id);

CREATE TABLE idempotency_keys (
    id UUID PRIMARY KEY,

    key TEXT UNIQUE NOT NULL,

    request_hash TEXT NOT NULL,

    response_body JSONB,

    status_code INTEGER,

    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
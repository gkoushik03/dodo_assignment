# DESIGN.md

# Dodo Invoice Service Design

## Overview

This service provides invoice creation, payment processing, idempotent payment handling, and webhook delivery for businesses.

Goals:

* Correct money handling using integer cents
* Safe payment processing
* No duplicate charges
* Reliable webhook delivery
* Clear invoice state transitions
* PostgreSQL-backed persistence

---

# 1. Data Model

## businesses

Stores merchant accounts.

| Column       | Type      |
| ------------ | --------- |
| id           | UUID      |
| name         | TEXT      |
| api_key_hash | TEXT      |
| created_at   | TIMESTAMP |

Indexes:

* Primary Key(id)
* Unique(api_key_hash)

Reasoning:

API keys are stored as hashes instead of plaintext to reduce exposure if the database is leaked.

At 100x scale:

* Separate authentication service
* Key rotation table
* Audit logging

---

## customers

| Column      | Type      |
| ----------- | --------- |
| id          | UUID      |
| business_id | UUID      |
| name        | TEXT      |
| email       | TEXT      |
| created_at  | TIMESTAMP |

Indexes:

* Primary Key(id)
* Index(business_id)

Reasoning:

Customers are scoped to a single business.

---

## invoices

| Column             | Type      |
| ------------------ | --------- |
| id                 | UUID      |
| business_id        | UUID      |
| customer_id        | UUID      |
| total_amount_cents | BIGINT    |
| state              | TEXT      |
| due_date           | TIMESTAMP |
| created_at         | TIMESTAMP |

Indexes:

* Primary Key(id)
* Index(business_id)
* Index(state)

Reasoning:

Totals are stored in cents to avoid floating-point errors.

---

## invoice_line_items

| Column            | Type    |
| ----------------- | ------- |
| id                | UUID    |
| invoice_id        | UUID    |
| description       | TEXT    |
| quantity          | INTEGER |
| unit_amount_cents | BIGINT  |

Indexes:

* Primary Key(id)
* Index(invoice_id)

---

## payment_attempts

| Column        | Type      |
| ------------- | --------- |
| id            | UUID      |
| invoice_id    | UUID      |
| psp_reference | TEXT      |
| status        | TEXT      |
| failure_code  | TEXT      |
| created_at    | TIMESTAMP |

Indexes:

* Primary Key(id)
* Index(invoice_id)

Reasoning:

All payment activity is recorded.

---

## idempotency_keys

| Column        | Type      |
| ------------- | --------- |
| id            | UUID      |
| business_id   | UUID      |
| key           | TEXT      |
| request_hash  | TEXT      |
| response_body | JSONB     |
| created_at    | TIMESTAMP |

Indexes:

* Unique(business_id, key)

Reasoning:

Prevents duplicate processing.

---

## webhook_endpoints

| Column      | Type |
| ----------- | ---- |
| id          | UUID |
| business_id | UUID |
| url         | TEXT |
| secret      | TEXT |

---

## webhook_events

| Column        | Type      |
| ------------- | --------- |
| id            | UUID      |
| business_id   | UUID      |
| event_type    | TEXT      |
| payload       | JSONB     |
| status        | TEXT      |
| retry_count   | INTEGER   |
| next_retry_at | TIMESTAMP |
| created_at    | TIMESTAMP |

Indexes:

* Primary Key(id)
* Index(status, next_retry_at)

Reasoning:

Allows asynchronous webhook retries.

---

# 2. Invoice State Machine

```mermaid
stateDiagram-v2

Draft --> Open : Invoice Created

Open --> Paid : Payment Success

Open --> Uncollectible : Repeated Payment Failures

Open --> Void : Business Voids Invoice

Paid --> [*]

Void --> [*]

Uncollectible --> [*]
```

Terminal States:

* Paid
* Void
* Uncollectible

Invalid transitions are rejected with HTTP 409 Conflict.

Example:

Paid → Open

is not allowed.

---

# 3. Payment Correctness & Failure Modes

## A. Concurrent Payment Requests

Scenario:

Two clients call:

POST /invoices/{id}/pay

simultaneously.

Mechanism:

SELECT ... FOR UPDATE

on the invoice row.

Outcome:

* One request acquires lock
* Second request waits
* Only one payment attempt succeeds
* No double charge occurs

Reasoning:

Row-level locking is simple and reliable.

---

## B. PSP Timeout

Token:

tok_timeout

Behavior:

PSP sleeps for 30 seconds.

Service behavior:

* Request timeout after 5 seconds
* Payment attempt marked pending
* Invoice remains open

Client receives:

HTTP 202 Accepted

Worker later resolves final outcome.

---

## C. PSP Success But Service Crashes

Scenario:

PSP returns success.

Service crashes before database update.

Protection:

Idempotency key ensures retry safety.

Repeated request returns same logical payment operation.

No double charge is created.

---

## D. Idempotency Key Reused With Different Body

Example:

Same key

Different card token.

Response:

HTTP 409 Conflict

Reason:

Prevents accidental misuse.

---

## E. Paying Already Paid Invoice

Response:

HTTP 409 Conflict

Message:

Invoice already paid.

No PSP request is sent.

---

# 4. Webhook Design

Events:

* invoice.created
* invoice.paid
* invoice.payment_failed

Delivery:

Asynchronous worker.

API responses never wait for webhook delivery.

Signing:

HMAC-SHA256

Header:

X-Dodo-Signature

Signed Content:

timestamp + request body

Replay Protection:

Timestamp validation.

Requests older than 5 minutes are rejected.

Retry Schedule:

Attempt 1 → Immediate

Attempt 2 → 1 minute

Attempt 3 → 5 minutes

Attempt 4 → 15 minutes

Attempt 5 → 1 hour

After final failure:

status = dead

Businesses may reconcile events through API queries.

---

# 5. API Key Model

Generation:

Random 256-bit secret.

Storage:

SHA256 hash only.

Transmission:

Authorization: Bearer

Rotation:

Create new key.

Deactivate old key.

Revocation:

Delete or disable key record.

Leak Impact:

Only one business is affected because keys are scoped per business.

---

# 6. What I Cut And Why

## Refunds

Not required by assignment.

## Partial Payments

Not required by assignment.

## Multi-Currency

Assignment specifies USD only.

## Subscription Billing

Explicitly out of scope.

## Email Notifications

Webhook system already covers notifications.

---

# 7. Production Readiness Gap

## Observability

Need OpenTelemetry, metrics, and tracing.

## Rate Limiting

Protect against abuse and accidental traffic spikes.

## Audit Logging

Critical business operations should be permanently auditable.

---

# Conclusion

The design prioritizes correctness, payment safety, clear state transitions, idempotency, and reliable asynchronous webhook delivery while keeping the implementation intentionally small and aligned with the assignment requirements.

# AI_USAGE.md

## AI Tools Used

### ChatGPT

Used for:

* Reviewing PostgreSQL schema design
* Reviewing SQLx worker implementation
* Discussing idempotency design
* Reviewing webhook retry architecture
* Reviewing Docker Compose setup
* Refining README and DESIGN documentation
* Discussing invoice state machine design

### GitHub Copilot / Cursor (if used)

Used for:

* Rust boilerplate generation
* SQL query autocompletion
* Struct and handler scaffolding
* Minor refactoring suggestions

---

# Decisions I Made Independently

## Decision 1: Use Integer Cents for Money

AI suggestion:

Store amounts as decimal values.

My decision:

Store all monetary values as integer cents.

Reason:

Avoids floating-point precision errors and aligns with payment industry best practices.

---

## Decision 2: Asynchronous Webhook Delivery

AI suggestion:

Send webhooks directly inside API handlers.

My decision:

Store webhook events and process them through a background worker.

Reason:

Webhook failures should never block invoice creation or payment processing.

---

## Decision 3: Row-Level Locking for Payments

AI suggestion:

Use optimistic concurrency.

My decision:

Use PostgreSQL row-level locking (SELECT FOR UPDATE).

Reason:

The assignment focuses on preventing duplicate charges. Row-level locking is simpler and provides strong correctness guarantees.

---

# One Thing AI Got Wrong

While implementing SQLx queries, AI suggested using compile-time checked sqlx::query! macros inside Docker builds.

This caused build failures because SQLx attempted to connect to PostgreSQL during compilation.

I corrected this by either:

* Using sqlx::query instead of sqlx::query!
* Or preparing SQLx offline metadata before building

I verified correctness by successfully building and running the service inside Docker.

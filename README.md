# Dodo Invoice Service

## Overview

A backend invoice and payment processing service built in Rust with PostgreSQL.

The system allows businesses to:

* Create and manage customers
* Create invoices with line items
* Process invoice payments through a mock Payment Service Provider (PSP)
* Receive signed webhook notifications
* Handle payment retries and failures safely
* Prevent duplicate payments using idempotency keys

---

## Architecture

Components:

1. Invoice Service (Rust)
2. PostgreSQL Database
3. Mock PSP Service
4. Background Worker for Webhook Delivery

Flow:

Client → Invoice Service → PostgreSQL

Client → Invoice Service → Mock PSP

Invoice Service → Webhook Queue → Worker → Business Webhook Endpoint

---

## Tech Stack

* Rust
* Tokio
* Axum
* SQLx
* PostgreSQL
* Docker Compose

---

## Running the Project

### Prerequisites

* Docker Desktop
* Docker Compose

### Start Services

```bash
docker compose up --build
```

Services:

| Service         | Port |
| --------------- | ---- |
| Invoice Service | 3000 |
| Mock PSP        | 3001 |
| PostgreSQL      | 5432 |

---

## Database Migrations

Migrations run automatically when the database starts.

To run manually:

```bash
sqlx migrate run
```

---

## API Authentication

Authentication uses API Keys.

Example:

```http
Authorization: Bearer dodo_test_key
```

---

# Example API Calls

## Create Customer

```bash
curl -X POST http://localhost:3000/customers \
-H "Authorization: Bearer dodo_test_key" \
-H "Content-Type: application/json" \
-d '{
  "name":"John Doe",
  "email":"john@example.com"
}'
```

---

## Create Invoice

```bash
curl -X POST http://localhost:3000/invoices \
-H "Authorization: Bearer dodo_test_key" \
-H "Content-Type: application/json" \
-d '{
  "customer_id":"<customer_id>",
  "line_items":[
    {
      "description":"Laptop",
      "quantity":1,
      "unit_amount_cents":100000
    }
  ]
}'
```

---

## Successful Payment

```bash
curl -X POST http://localhost:3000/invoices/<invoice_id>/pay \
-H "Authorization: Bearer dodo_test_key" \
-H "Idempotency-Key: pay-success-001" \
-H "Content-Type: application/json" \
-d '{
  "card_token":"tok_success"
}'
```

---

## Failed Payment

```bash
curl -X POST http://localhost:3000/invoices/<invoice_id>/pay \
-H "Authorization: Bearer dodo_test_key" \
-H "Idempotency-Key: pay-failed-001" \
-H "Content-Type: application/json" \
-d '{
  "card_token":"tok_card_declined"
}'
```

---

## Mock PSP Tokens

| Token                  | Behavior         |
| ---------------------- | ---------------- |
| tok_success            | Payment Success  |
| tok_card_declined      | Payment Failed   |
| tok_insufficient_funds | Payment Failed   |
| tok_timeout            | Delayed Response |
| tok_network_error      | PSP Error        |

---

## Testing

Run tests:

```bash
cargo test
```

Included:

* Concurrent payment test
* Idempotency test
* PSP timeout test

---

## Demo Video

Video Link: 
https://www.loom.com/share/be347ab2c389402aacf7be15dcf3882a
---

## Project Structure

```text
app/
 ├── src/
 │   ├── auth/
 │   ├── customers/
 │   ├── invoices/
 │   ├── payments/
 │   ├── webhooks/
 │   ├── worker/
 │   └── main.rs
 │
 ├── migrations/
 │
 ├── DESIGN.md
 ├── AI_USAGE.md
 ├── API_DOCS.md
 └── README.md
```

#� �d�o�d�o�_�a�s�s�i�g�n�m�e�n�t�
�
�

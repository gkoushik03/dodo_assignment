# API_DOCS.md

# Authentication

All endpoints require:

```http
Authorization: Bearer <api_key>
```

---

# Error Format

```json
{
  "error": {
    "code": "invalid_state",
    "message": "Invoice is already paid"
  }
}
```

---

# Create Customer

POST /customers

Request:

```json
{
  "name": "John Doe",
  "email": "john@example.com"
}
```

Response:

```json
{
  "id": "uuid",
  "name": "John Doe",
  "email": "john@example.com"
}
```

---

# Get Customer

GET /customers/{id}

Response:

```json
{
  "id": "uuid",
  "name": "John Doe",
  "email": "john@example.com"
}
```

---

# List Customers

GET /customers

Response:

```json
[
  {
    "id": "uuid",
    "name": "John Doe",
    "email": "john@example.com"
  }
]
```

---

# Create Invoice

POST /invoices

Request:

```json
{
  "customer_id": "uuid",
  "line_items": [
    {
      "description": "Laptop",
      "quantity": 1,
      "unit_amount_cents": 100000
    }
  ]
}
```

Response:

```json
{
  "id": "uuid",
  "state": "open",
  "total_amount_cents": 100000
}
```

---

# Get Invoice

GET /invoices/{id}

Response:

```json
{
  "id": "uuid",
  "customer_id": "uuid",
  "state": "open",
  "total_amount_cents": 100000
}
```

---

# List Invoices

GET /invoices?state=open

Response:

```json
[
  {
    "id": "uuid",
    "state": "open"
  }
]
```

---

# Pay Invoice

POST /invoices/{id}/pay

Headers:

```http
Idempotency-Key: unique-key
```

Request:

```json
{
  "card_token": "tok_success"
}
```

Response:

```json
{
  "payment_attempt_id": "uuid",
  "status": "succeeded"
}
```

Possible statuses:

* succeeded
* failed
* pending

---

# Register Webhook

POST /webhooks

Request:

```json
{
  "url": "https://example.com/webhook"
}
```

Response:

```json
{
  "id": "uuid"
}
```

---

# Webhook Events

## invoice.created

```json
{
  "event": "invoice.created",
  "invoice_id": "uuid"
}
```

## invoice.paid

```json
{
  "event": "invoice.paid",
  "invoice_id": "uuid"
}
```

## invoice.payment_failed

```json
{
  "event": "invoice.payment_failed",
  "invoice_id": "uuid"
}
```

---

# Webhook Signature

Header:

```http
X-Dodo-Signature
```

Algorithm:

```text
HMAC-SHA256
```

Payload:

```text
timestamp + request_body
```

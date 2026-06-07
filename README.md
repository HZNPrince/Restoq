# Restoq: AI Inventory Signal Engine

Restoq is a Rust backend for event-driven retail inventory intelligence. It ingests inventory events, derives current stock state, exposes low-latency lookup APIs, and produces explainable restock recommendations.

The project is designed as a production-minded modular monolith: the domain logic is testable in memory, while Redis, Kafka, and Postgres can be enabled through environment variables.

## Architecture

```text
Client / POS / Mobile App
        |
        v
Axum HTTP API
        |
        v
InventoryService
        |
        +--> in-memory state for local dev
        +--> Postgres event store + stock snapshots
        +--> Redis hot stock cache
        +--> Kafka inventory.events producer

Kafka Consumer Worker
        |
        v
InventoryService::apply_event
```

## Why Event-Driven Inventory

Inventory is naturally append-only:

- `SALE`
- `STOCK_RECEIVED`
- `RETURN`
- `DAMAGE`
- `MANUAL_ADJUSTMENT`

Keeping events separate from stock snapshots gives auditability, replayability, analytics, and a clean path to Kafka-based processing.

## API

```text
GET  /api/health
POST /api/events
GET  /api/events?limit=25
GET  /api/stock/{sku}
GET  /api/recommendations/restock
GET  /api/metrics/summary
```

## Run Locally

In-memory only:

```bash
cargo run
```

With Redis/Postgres infrastructure:

```bash
cp .env.example .env
docker compose up -d
cargo run
```

Kafka support is behind a Cargo feature because `rdkafka` builds native `librdkafka`.
Install CMake first, then run:

```bash
cargo run --features kafka
```

## Example Event

```bash
curl -X POST http://localhost:7878/api/events \
  -H "Content-Type: application/json" \
  -d '{
    "sku": "BLACK-SHIRT-M",
    "product_name": "Black Shirt",
    "category": "Apparel",
    "variant": "M / Black",
    "event_type": "STOCK_RECEIVED",
    "quantity": 10,
    "unit_cost": 400,
    "sale_price": 799
  }'
```

Then simulate a sale:

```bash
curl -X POST http://localhost:7878/api/events \
  -H "Content-Type: application/json" \
  -d '{
    "sku": "BLACK-SHIRT-M",
    "product_name": "Black Shirt",
    "category": "Apparel",
    "variant": "M / Black",
    "event_type": "SALE",
    "quantity": 8,
    "sale_price": 799
  }'
```

Check stock:

```bash
curl http://localhost:7878/api/stock/BLACK-SHIRT-M
```

Check restock recommendations:

```bash
curl http://localhost:7878/api/recommendations/restock
```

## Design Notes

- `main.rs` wires infrastructure and starts the server.
- `handlers/` stays thin and handles HTTP boundaries.
- `domain/` contains inventory and recommendation contracts.
- `services/` owns business rules.
- `infra/` wraps Postgres, Redis, and Kafka adapters.
- `workers/` contains background consumers.

Redis is used as a cache/read model, not the source of truth. Kafka is used as the event pipeline. Postgres stores durable events and stock snapshots when configured.

# goquant-oracle
Rust Oracle Aggregator – Assignment (GoQuant)
Overview

This backend service provides a simple price oracle that:

Fetches mock data from two sources (Pyth & Switchboard)

Aggregates prices using a median-based model

Exposes clean HTTP endpoints using Axum

Includes unit tests for price aggregation and consensus logic

This project is implemented fully in Rust with async support using Tokio.

#Project Structure:
backend/
│
├── src/
│   ├── main.rs               # HTTP server + routes
│   ├── types.rs              # PriceData, enums
│   ├── price_aggregator.rs   # median aggregator
│   ├── pyth_client.rs        # mock price fetcher
│   ├── switchboard_client.rs # mock price fetcher
│   └── oracle_manager.rs     # combines sources + returns aggregated price
│
├── Cargo.toml
└── README.md

#Endpoints
Health Check:
GET /health

Response:

{ "status": "ok" }

#Get Price
GET /oracle/price/:symbol

Example:

GET /oracle/price/BTC

Response:

{
  "symbol": "BTC",
  "price": 101.0,
  "timestamp": 1765148639
}


Unit Tests

Run tests:

cargo test


Output:

3 passed; 0 failed


Tests cover:

Median calculation

Single-source fallback

Empty list behavior

▶️ Running the Server
cargo run


Server starts on:

http://localhost:8080


Use Codespaces forwarded ports to view:

/health

/oracle/price/BTC



Conclusion

This backend demonstrates the ability to:

Build structured Rust services

Implement oracle-style data aggregation

Follow clean code and modular design

Write maintainable, testable Rust

Document software professionally



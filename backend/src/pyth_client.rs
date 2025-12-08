use crate::types::PriceData;

pub fn fetch_price(symbol: &str) -> Option<PriceData> {
    // MOCK: pretend to fetch from Pyth
    Some(PriceData {
        symbol: symbol.to_string(),
        price: 100.0, // mock price
        confidence: 0.5,
        timestamp: chrono::Utc::now().timestamp(),
    })
}

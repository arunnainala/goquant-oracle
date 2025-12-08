use crate::types::PriceData;

pub fn fetch_price(symbol: &str) -> Option<PriceData> {
    // mock data
    Some(PriceData {
        symbol: symbol.to_string(),
        price: 102.0,
        confidence: 0.7,
        timestamp: chrono::Utc::now().timestamp(),
    })
}

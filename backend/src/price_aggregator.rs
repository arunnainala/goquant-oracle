use crate::types::PriceData;

/// Very simple median-based aggregator.
/// In a real system you would also apply deviation checks etc.
pub fn aggregate_prices(mut prices: Vec<PriceData>) -> Option<PriceData> {
    if prices.is_empty() {
        return None;
    }

    // sort by price
    prices.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());

    let mid = prices.len() / 2;
    let median = if prices.len() % 2 == 0 {
        // even count -> average of two middle prices
        let p1 = &prices[mid - 1];
        let p2 = &prices[mid];
        (p1.price + p2.price) / 2.0
    } else {
        prices[mid].price
    };

    // just return a PriceData based on median and the middle element's metadata
    let base = &prices[mid];

    Some(PriceData {
        symbol: base.symbol.clone(),
        price: median,
        confidence: base.confidence,
        timestamp: base.timestamp,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::PriceData;

    fn mk(symbol: &str, price: f64) -> PriceData {
        PriceData {
            symbol: symbol.to_string(),
            price,
            confidence: 0.5,
            timestamp: 0,
        }
    }

    #[test]
    fn test_median_two_values() {
        let prices = vec![mk("BTC", 100.0), mk("BTC", 102.0)];
        let result = aggregate_prices(prices).expect("should have consensus");
        assert_eq!(result.symbol, "BTC");
        assert_eq!(result.price, 101.0);
    }

    #[test]
    fn test_single_value() {
        let prices = vec![mk("BTC", 150.0)];
        let result = aggregate_prices(prices).expect("should have consensus");
        assert_eq!(result.price, 150.0);
    }

    #[test]
    fn test_empty_returns_none() {
        let prices: Vec<PriceData> = vec![];
        let result = aggregate_prices(prices);
        assert!(result.is_none());
    }
}

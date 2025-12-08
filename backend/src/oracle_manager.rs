use crate::{
    price_aggregator::aggregate_prices,
    pyth_client,
    switchboard_client,
    types::PriceData,
};

pub fn get_price(symbol: &str) -> Option<PriceData> {
    let mut prices = Vec::new();

    if let Some(p) = pyth_client::fetch_price(symbol) {
        prices.push(p);
    }

    if let Some(s) = switchboard_client::fetch_price(symbol) {
        prices.push(s);
    }

    aggregate_prices(prices)
}


mod constants;
mod models;
mod utils;

use anyhow::Result;
use tabled::Tabled;

use crate::utils::{fetch_api_data, get_table};

const CURRENCIES: [&str; 7] = ["USD", "ECU", "CAD", "MXN", "MLC", "CLA", "USD_Zelle.CUP"];

#[tokio::main]
async fn main() -> Result<()> {
    let response = fetch_api_data().await?;
    let stats = response.page_props.trmi_exchange.data.api.statistics;

    let table = get_table(CURRENCIES.map(|currency| {
        stats
            .get(currency)
            .map(|stats| TableRow::new(currency.to_string(), stats.avg, stats.min, stats.max))
    }));

    println!("{}", table);

    Ok(())
}

#[derive(Tabled)]
struct TableRow {
    currency: String,
    average: String,
    min: String,
    max: String,
}

impl TableRow {
    pub fn new(currency: String, average: f64, min: f64, max: f64) -> Self {
        Self {
            currency,
            average: format!("{:.2}", average),
            min: format!("{:.2}", min),
            max: format!("{:.2}", max),
        }
    }
}

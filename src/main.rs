mod constants;
mod models;
mod utils;

use anyhow::Result;
use tabled::Tabled;

use crate::utils::{adjust_gbp, fetch_api_data, get_table};

#[tokio::main]
async fn main() -> Result<()> {
    let response = fetch_api_data().await?;

    let currencies = response.page_props.monedas;
    let stats = response.page_props.trmi_exchange.data.api.statistics;

    let mut data: Vec<(String, f64, f64, f64)> = currencies
        .iter()
        .filter_map(|moneda| {
            stats
                .get(&moneda.short_db)
                .map(|stats| (moneda.short_show.clone(), stats.avg, stats.min, stats.max))
        })
        .collect();

    adjust_gbp(&mut data);

    let table = get_table(
        data.into_iter()
            .map(|(currency, average, min, max)| TableRow::new(currency, average, min, max)),
    );

    println!("{}", table);

    Ok(())
}

#[derive(Tabled)]
struct TableRow {
    #[tabled(rename = "Currency")]
    currency: String,
    #[tabled(rename = "Average")]
    average: String,
    #[tabled(rename = "Minimum")]
    min: String,
    #[tabled(rename = "Maximum")]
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

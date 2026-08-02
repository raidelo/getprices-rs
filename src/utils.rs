use anyhow::Result;
use tabled::{Table, Tabled};

use crate::{
    constants::{API_ENDPOINT, BASE_URL, REFERER_ENDPOINT},
    models::RawResponse,
};

pub async fn fetch_api_data() -> Result<RawResponse, reqwest::Error> {
    reqwest::Client::new()
        .get(format!("{}{}", BASE_URL, API_ENDPOINT))
        .header(
            reqwest::header::REFERER,
            format!("{}{}", BASE_URL, REFERER_ENDPOINT),
        )
        .send()
        .await?
        .json()
        .await
}

pub fn get_table<I, T>(iter: I) -> Table
where
    I: IntoIterator<Item = T>,
    T: Tabled,
{
    let mut table = tabled::Table::new(iter);
    table.with(tabled::settings::Style::rounded());

    table.with(tabled::settings::Alignment::right());
    table.modify(
        tabled::settings::object::Column::from(0),
        tabled::settings::Alignment::center(),
    );

    table
}

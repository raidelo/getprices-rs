use anyhow::Result;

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

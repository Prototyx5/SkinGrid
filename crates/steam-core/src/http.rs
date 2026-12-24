//! Requêtes HTTP : client partagé, nouvelles tentatives et erreurs précises.

use crate::{Error, Result};
use reqwest::{header, Client, RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;
use std::{sync::OnceLock, time::Duration};
use tokio::time::sleep;

const ATTEMPTS: u32 = 3;
const TIMEOUT: Duration = Duration::from_secs(25);
/// Au-delà, mieux vaut prévenir la personne que la faire attendre.
const MAX_PAUSE: Duration = Duration::from_secs(10);

/// Le client garde ses connexions ouvertes d'une requête à l'autre.
pub fn client() -> Result<Client> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client.clone());
    }
    let client = Client::builder().connect_timeout(Duration::from_secs(10)).build()?;
    Ok(CLIENT.get_or_init(|| client).clone())
}

/// Envoie une lecture, et recommence si l'échec a des chances d'être passager.
pub async fn send(request: RequestBuilder) -> Result<Response> {
    let request = request.timeout(TIMEOUT);
    let mut attempt = 1;
    loop {
        // Une lecture n'a pas de corps : elle peut toujours être copiée.
        let copy = request.try_clone().ok_or(Error::BadResponse)?;
        let result = copy.send().await;
        let pause = match &result {
            Ok(response) if is_passing(response.status()) => retry_after(response),
            Err(error) if error.is_timeout() || error.is_connect() || error.is_request() => None,
            _ => return Ok(result?),
        }
        .unwrap_or(Duration::from_millis(400) * 3u32.pow(attempt - 1));
        if attempt == ATTEMPTS || pause > MAX_PAUSE {
            return Ok(result?);
        }
        sleep(pause).await;
        attempt += 1;
    }
}

fn is_passing(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

fn retry_after(response: &Response) -> Option<Duration> {
    let seconds = response.headers().get(header::RETRY_AFTER)?.to_str().ok()?.parse().ok()?;
    Some(Duration::from_secs(seconds))
}

/// Lit une réponse JSON. Un contenu inattendu n'est pas un problème de connexion.
pub async fn json<T: DeserializeOwned>(response: Response) -> Result<T> {
    let bytes = response.bytes().await?;
    serde_json::from_slice(&bytes).map_err(|_| Error::BadResponse)
}

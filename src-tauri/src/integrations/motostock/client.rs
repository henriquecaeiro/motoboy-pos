use std::time::Duration;

use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::{Method, StatusCode, Url};
use serde::{de::DeserializeOwned, Serialize};

use crate::integrations::motostock::error::MotoStockError;
use crate::integrations::motostock::models::{
    error_detail, ApiHealth, AssistantHealth, AssistantRequest, AssistantResponse,
    InventorySnapshotBatchRequest, InventorySnapshotBatchResponse, MotoStockProductCatalog,
    PredictionRequest, PredictionResponse, RecommendationsResponse, RecommendationsSummary,
    RefreshRequest, RefreshResponse, SaleBatchRequest, SaleBatchResponse,
};
use crate::models::motostock::MotoStockSettings;

pub const DEFAULT_API_BASE_URL: &str = "http://127.0.0.1:8000";
pub const DEFAULT_API_TIMEOUT_SECONDS: u64 = 15;
pub fn validate_base_url(raw_url: &str) -> Result<String, MotoStockError> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() || trimmed.contains(['\r', '\n', '`', '|', ';']) || trimmed.contains("$(")
    {
        return Err(MotoStockError::InvalidUrl(
            "use uma URL http:// ou https:// válida".into(),
        ));
    }

    let parsed =
        Url::parse(trimmed).map_err(|_| MotoStockError::InvalidUrl("formato inválido".into()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(MotoStockError::InvalidUrl(
            "somente os esquemas http e https são permitidos".into(),
        ));
    }
    if parsed.host_str().is_none() || parsed.username() != "" || parsed.password().is_some() {
        return Err(MotoStockError::InvalidUrl(
            "a URL precisa ter um host e não pode conter credenciais".into(),
        ));
    }

    Ok(trimmed.trim_end_matches('/').to_string())
}

pub fn validate_timeout(seconds: u64) -> Result<(), MotoStockError> {
    if (1..=120).contains(&seconds) {
        Ok(())
    } else {
        Err(MotoStockError::InvalidTimeout)
    }
}

pub struct MotoStockClient {
    client: Client,
    base_url: Url,
}

impl MotoStockClient {
    pub fn from_settings(settings: &MotoStockSettings) -> Result<Self, MotoStockError> {
        let base_url = validate_base_url(&settings.api_base_url)?;
        validate_timeout(settings.api_timeout_seconds)?;
        let parsed_url = Url::parse(&format!("{base_url}/"))
            .map_err(|_| MotoStockError::InvalidUrl("formato inválido".into()))?;
        let client = Client::builder()
            .timeout(Duration::from_secs(settings.api_timeout_seconds))
            .build()
            .map_err(|_| MotoStockError::ClientBuild)?;

        Ok(Self {
            client,
            base_url: parsed_url,
        })
    }

    pub fn check_health(&self) -> Result<ApiHealth, MotoStockError> {
        self.get_json("health")
    }

    pub fn check_assistant_health(&self) -> Result<AssistantHealth, MotoStockError> {
        let response = self.send::<()>(Method::GET, "assistant/health", None)?;
        let status = response.status();
        let body = self.read_body(response)?;
        if status == StatusCode::SERVICE_UNAVAILABLE {
            return serde_json::from_str(&body).map_err(|_| MotoStockError::InvalidResponse);
        }
        if !status.is_success() {
            return Err(self.http_error(status, &body));
        }
        serde_json::from_str(&body).map_err(|_| MotoStockError::InvalidResponse)
    }

    pub fn list_products(&self) -> Result<MotoStockProductCatalog, MotoStockError> {
        self.get_json("products")
    }

    pub fn send_sales_batch(
        &self,
        payload: &SaleBatchRequest,
    ) -> Result<SaleBatchResponse, MotoStockError> {
        self.post_json("sales/batch", payload)
    }

    pub fn send_inventory_batch(
        &self,
        payload: &InventorySnapshotBatchRequest,
    ) -> Result<InventorySnapshotBatchResponse, MotoStockError> {
        self.post_json("inventory/snapshots/batch", payload)
    }

    pub fn predict(
        &self,
        payload: &PredictionRequest,
    ) -> Result<PredictionResponse, MotoStockError> {
        self.post_json("predict", payload)
    }

    pub fn get_latest_recommendations(
        &self,
        horizon_days: Option<i64>,
    ) -> Result<Option<RecommendationsResponse>, MotoStockError> {
        let path = match horizon_days {
            Some(horizon) => format!("recommendations/latest?horizon_days={horizon}"),
            None => "recommendations/latest".into(),
        };
        let response = self.send::<()>(Method::GET, &path, None)?;
        let status = response.status();
        let body = self.read_body(response)?;
        if status == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !status.is_success() {
            return Err(self.http_error(status, &body));
        }
        serde_json::from_str(&body)
            .map(Some)
            .map_err(|_| MotoStockError::InvalidResponse)
    }

    pub fn refresh_recommendations(
        &self,
        horizon_days: i64,
    ) -> Result<RefreshResponse, MotoStockError> {
        self.post_json("recommendations/refresh", &RefreshRequest { horizon_days })
    }

    pub fn get_recommendations_summary(
        &self,
        horizon_days: i64,
    ) -> Result<RecommendationsSummary, MotoStockError> {
        self.get_json(&format!(
            "recommendations/summary?horizon_days={horizon_days}"
        ))
    }

    pub fn ask_assistant(&self, message: &str) -> Result<AssistantResponse, MotoStockError> {
        self.post_json(
            "assistant/chat",
            &AssistantRequest {
                message: message.to_string(),
            },
        )
    }

    fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, MotoStockError> {
        let response = self.send::<()>(Method::GET, path, None)?;
        self.parse_success(response)
    }

    fn post_json<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        payload: &B,
    ) -> Result<T, MotoStockError> {
        let response = self.send(Method::POST, path, Some(payload))?;
        self.parse_success(response)
    }

    fn send<B: Serialize>(
        &self,
        method: Method,
        path: &str,
        payload: Option<&B>,
    ) -> Result<Response, MotoStockError> {
        let url = self
            .base_url
            .join(path)
            .map_err(|_| MotoStockError::InvalidUrl("endpoint inválido".into()))?;
        let mut request = self.client.request(method, url);
        if let Some(payload) = payload {
            request = request.json(payload);
        }
        self.send_request(request)
    }

    fn send_request(&self, request: RequestBuilder) -> Result<Response, MotoStockError> {
        request.send().map_err(|error| {
            if error.is_timeout() {
                MotoStockError::Timeout
            } else {
                MotoStockError::Connection
            }
        })
    }

    fn parse_success<T: DeserializeOwned>(&self, response: Response) -> Result<T, MotoStockError> {
        let status = response.status();
        let body = self.read_body(response)?;
        if !status.is_success() {
            return Err(self.http_error(status, &body));
        }
        serde_json::from_str(&body).map_err(|_| MotoStockError::InvalidResponse)
    }

    fn read_body(&self, response: Response) -> Result<String, MotoStockError> {
        response
            .text()
            .map_err(|_| MotoStockError::UnexpectedResponse)
    }

    fn http_error(&self, status: StatusCode, body: &str) -> MotoStockError {
        let message = error_detail(body).unwrap_or_else(|| match status {
            StatusCode::NOT_FOUND => "recurso não encontrado".into(),
            StatusCode::UNPROCESSABLE_ENTITY => "dados rejeitados pela API".into(),
            StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT => "serviço upstream indisponível".into(),
            _ => "resposta HTTP não esperada".into(),
        });
        MotoStockError::Http {
            status: status.as_u16(),
            message,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::{
        validate_base_url, validate_timeout, MotoStockClient, DEFAULT_API_BASE_URL,
        DEFAULT_API_TIMEOUT_SECONDS,
    };
    use crate::integrations::motostock::error::MotoStockError;
    use crate::integrations::motostock::models::{SaleBatchRequest, SaleBatchResponse};
    use crate::models::motostock::MotoStockSettings;

    fn mock_client(
        status: &str,
        body: &str,
        delay_ms: u64,
        timeout_seconds: u64,
    ) -> MotoStockClient {
        let listener = TcpListener::bind("127.0.0.1:0").expect("mock server should bind");
        let address = listener.local_addr().expect("mock server address");
        let status = status.to_string();
        let body = body.to_string();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("mock server should accept");
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request);
            thread::sleep(std::time::Duration::from_millis(delay_ms));
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream
                .write_all(response.as_bytes())
                .expect("mock response should write");
        });
        MotoStockClient::from_settings(&MotoStockSettings {
            api_base_url: format!("http://{address}"),
            api_timeout_seconds: timeout_seconds,
        })
        .expect("mock client should build")
    }

    #[test]
    fn validates_safe_http_urls() {
        let validated = validate_base_url(DEFAULT_API_BASE_URL);
        assert!(validated.is_ok());
        assert_eq!(validated.ok().as_deref(), Some(DEFAULT_API_BASE_URL));
        assert!(validate_base_url("file:///tmp/motostock").is_err());
        assert!(validate_base_url("http://localhost:8000/$(whoami)").is_err());
        assert!(validate_base_url("http://user:pass@localhost:8000").is_err());
    }

    #[test]
    fn validates_reasonable_timeouts() {
        assert!(validate_timeout(DEFAULT_API_TIMEOUT_SECONDS).is_ok());
        assert!(validate_timeout(0).is_err());
        assert!(validate_timeout(121).is_err());
    }

    #[test]
    fn parses_mock_json_response() {
        let client = mock_client(
            "200 OK",
            r#"{"count":1,"products":["Bag Delivery 45L"]}"#,
            0,
            5,
        );
        let catalog = client.list_products().expect("catalog should parse");
        assert_eq!(catalog.count, 1);
        assert_eq!(catalog.products[0], "Bag Delivery 45L");
    }

    #[test]
    fn maps_http_422_to_safe_error() {
        let client = mock_client(
            "422 Unprocessable Content",
            r#"{"detail":"dados rejeitados pela API"}"#,
            0,
            5,
        );
        let result: Result<SaleBatchResponse, MotoStockError> =
            client.send_sales_batch(&SaleBatchRequest { sales: vec![] });
        match result {
            Err(MotoStockError::Http { status, message }) => {
                assert_eq!(status, 422);
                assert_eq!(message, "dados rejeitados pela API");
            }
            _ => panic!("expected safe HTTP error"),
        }
    }

    #[test]
    fn rejects_invalid_json_without_exposing_body() {
        let client = mock_client("200 OK", "not-json", 0, 5);
        let result = client.list_products();
        assert!(matches!(result, Err(MotoStockError::InvalidResponse)));
    }

    #[test]
    fn maps_timeout_to_friendly_error() {
        let client = mock_client("200 OK", r#"{"status":"ok","model_loaded":true}"#, 1200, 1);
        let result = client.check_health();
        assert!(matches!(result, Err(MotoStockError::Timeout)));
    }
}

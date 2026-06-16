use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::header::{
    HeaderMap, HeaderValue, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, LOCATION,
};
use reqwest::redirect::Policy;
use url::{Host, Url};

use crate::error::AppError;

const HTTP_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_REDIRECT_HOPS: usize = 3;
const MAX_RESPONSE_BYTES: u64 = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedNetworkUrl {
    pub url: String,
    pub host: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionalRequestHeaders {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkRequest {
    pub url: String,
    pub conditional_headers: Option<ConditionalRequestHeaders>,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkResponse {
    pub status: u16,
    pub location: Option<String>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchTextResult {
    Modified {
        body: String,
        final_url: String,
        etag: Option<String>,
        last_modified: Option<String>,
    },
    NotModified {
        final_url: String,
    },
}

pub trait NetworkTransport {
    fn get(&self, request: NetworkRequest) -> Result<NetworkResponse, AppError>;
}

#[derive(Debug, Clone, Copy)]
pub struct ReqwestNetworkTransport;

impl NetworkTransport for ReqwestNetworkTransport {
    fn get(&self, request: NetworkRequest) -> Result<NetworkResponse, AppError> {
        let client = Client::builder()
            .timeout(request.timeout)
            .redirect(Policy::none())
            .build()
            .map_err(|_| AppError::network("Network client could not be initialized."))?;
        let mut builder = client.get(&request.url);

        if let Some(headers) = request.conditional_headers {
            if let Some(etag) = headers.etag {
                if let Ok(value) = HeaderValue::from_str(&etag) {
                    builder = builder.header(IF_NONE_MATCH, value);
                }
            }
            if let Some(last_modified) = headers.last_modified {
                if let Ok(value) = HeaderValue::from_str(&last_modified) {
                    builder = builder.header(IF_MODIFIED_SINCE, value);
                }
            }
        }

        let mut response = builder
            .send()
            .map_err(|_| AppError::network("Network source could not be fetched."))?;
        let status = response.status().as_u16();
        let location = header_to_string(response.headers(), LOCATION.as_str());
        let etag = header_to_string(response.headers(), ETAG.as_str());
        let last_modified = header_to_string(response.headers(), LAST_MODIFIED.as_str());
        let mut body = Vec::new();
        response
            .by_ref()
            .take(MAX_RESPONSE_BYTES + 1)
            .read_to_end(&mut body)
            .map_err(|_| AppError::network("Network source response could not be read."))?;

        Ok(NetworkResponse {
            status,
            location,
            etag,
            last_modified,
            body,
        })
    }
}

pub fn validate_https_network_url(raw_url: &str) -> Result<ValidatedNetworkUrl, AppError> {
    let parsed =
        Url::parse(raw_url.trim()).map_err(|_| AppError::validation("Source URL is invalid."))?;

    if parsed.scheme() != "https" {
        return Err(AppError::validation("Source URL must use https."));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::validation(
            "Source URL must not contain embedded credentials.",
        ));
    }

    let host = parsed
        .host()
        .ok_or_else(|| AppError::validation("Source URL must include a host."))?;
    validate_host(&host)?;

    Ok(ValidatedNetworkUrl {
        url: parsed.to_string(),
        host: host.to_string(),
    })
}

pub fn fetch_https_text<T: NetworkTransport>(
    transport: &T,
    raw_url: &str,
    conditional_headers: Option<ConditionalRequestHeaders>,
) -> Result<FetchTextResult, AppError> {
    let mut current = validate_https_network_url(raw_url)?.url;
    let mut redirects = 0;

    loop {
        let response = transport.get(NetworkRequest {
            url: current.clone(),
            conditional_headers: conditional_headers.clone(),
            timeout: HTTP_TIMEOUT,
        })?;

        match response.status {
            200..=299 => {
                if response.body.len() as u64 > MAX_RESPONSE_BYTES {
                    return Err(AppError::network("Network source response is too large."));
                }
                let body = String::from_utf8(response.body).map_err(|_| {
                    AppError::validation("Network source response must be UTF-8 text.")
                })?;
                return Ok(FetchTextResult::Modified {
                    body,
                    final_url: current,
                    etag: response.etag,
                    last_modified: response.last_modified,
                });
            }
            304 => {
                return Ok(FetchTextResult::NotModified { final_url: current });
            }
            300..=399 => {
                if redirects >= MAX_REDIRECT_HOPS {
                    return Err(AppError::network(
                        "Network source redirected too many times.",
                    ));
                }
                let location = response
                    .location
                    .ok_or_else(|| AppError::network("Network source redirect had no location."))?;
                current = redirect_target(&current, &location)?;
                redirects += 1;
            }
            _ => {
                return Err(AppError::network(
                    "Network source returned an unsupported HTTP status.",
                ));
            }
        }
    }
}

fn validate_host(host: &Host<&str>) -> Result<(), AppError> {
    match host {
        Host::Domain(domain) => validate_domain(domain),
        Host::Ipv4(address) => validate_ip(IpAddr::V4(*address)),
        Host::Ipv6(address) => validate_ip(IpAddr::V6(*address)),
    }
}

fn validate_domain(domain: &str) -> Result<(), AppError> {
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    if domain == "localhost" || domain.ends_with(".localhost") {
        return Err(AppError::validation(
            "Source URL host must not target localhost.",
        ));
    }

    Ok(())
}

fn validate_ip(address: IpAddr) -> Result<(), AppError> {
    let blocked = match address {
        IpAddr::V4(address) => is_blocked_ipv4(address),
        IpAddr::V6(address) => is_blocked_ipv6(address),
    };

    if blocked {
        return Err(AppError::validation(
            "Source URL host is not allowed by the network boundary.",
        ));
    }

    Ok(())
}

fn is_blocked_ipv4(address: Ipv4Addr) -> bool {
    address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_unspecified()
        || address.octets()[0] == 0
        || address == Ipv4Addr::new(169, 254, 169, 254)
}

fn is_blocked_ipv6(address: Ipv6Addr) -> bool {
    address.is_loopback()
        || address.is_unspecified()
        || ((address.segments()[0] & 0xffc0) == 0xfe80)
        || ((address.segments()[0] & 0xfe00) == 0xfc00)
}

fn redirect_target(current_url: &str, location: &str) -> Result<String, AppError> {
    let base = Url::parse(current_url)
        .map_err(|_| AppError::network("Network source redirect base was invalid."))?;
    let target = base
        .join(location.trim())
        .map_err(|_| AppError::network("Network source redirect target was invalid."))?;
    validate_https_network_url(target.as_str()).map(|validated| validated.url)
}

fn header_to_string(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn accepts_public_https_url() {
        let url = validate_https_network_url("https://example.com/catalog.json")
            .expect("public https url should pass");

        assert_eq!(url.host, "example.com");
    }

    #[test]
    fn rejects_non_https_urls() {
        let err = validate_https_network_url("http://example.com/catalog.json")
            .expect_err("http should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn rejects_loopback_and_private_hosts() {
        for url in [
            "https://localhost/catalog.json",
            "https://127.0.0.1/catalog.json",
            "https://10.0.0.8/catalog.json",
            "https://172.16.0.8/catalog.json",
            "https://192.168.1.8/catalog.json",
            "https://[::1]/catalog.json",
            "https://[fe80::1]/catalog.json",
            "https://169.254.169.254/latest/meta-data/",
        ] {
            let err = validate_https_network_url(url).expect_err("url should be denied");
            assert_eq!(err.code, "VALIDATION_ERROR");
        }
    }

    #[test]
    fn rejects_embedded_credentials() {
        let err = validate_https_network_url("https://token@example.com/catalog.json")
            .expect_err("embedded credentials should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[derive(Debug)]
    struct FakeTransport {
        responses: RefCell<Vec<Result<NetworkResponse, AppError>>>,
        requests: RefCell<Vec<NetworkRequest>>,
    }

    impl FakeTransport {
        fn new(responses: Vec<Result<NetworkResponse, AppError>>) -> Self {
            Self {
                responses: RefCell::new(responses),
                requests: RefCell::new(Vec::new()),
            }
        }
    }

    impl NetworkTransport for FakeTransport {
        fn get(&self, request: NetworkRequest) -> Result<NetworkResponse, AppError> {
            self.requests.borrow_mut().push(request);
            self.responses.borrow_mut().remove(0)
        }
    }

    fn response(status: u16, location: Option<&str>, body: &str) -> NetworkResponse {
        NetworkResponse {
            status,
            location: location.map(ToString::to_string),
            etag: Some("\"catalog-v1\"".to_string()),
            last_modified: Some("Tue, 16 Jun 2026 00:00:00 GMT".to_string()),
            body: body.as_bytes().to_vec(),
        }
    }

    #[test]
    fn fetch_https_text_rechecks_redirect_target() {
        let transport = FakeTransport::new(vec![
            Ok(response(302, Some("https://example.com/catalog.json"), "")),
            Ok(response(200, None, r#"{"items":[]}"#)),
        ]);

        let result = fetch_https_text(&transport, "https://example.test/start.json", None)
            .expect("redirected response should load");

        assert_eq!(
            result,
            FetchTextResult::Modified {
                body: r#"{"items":[]}"#.to_string(),
                final_url: "https://example.com/catalog.json".to_string(),
                etag: Some("\"catalog-v1\"".to_string()),
                last_modified: Some("Tue, 16 Jun 2026 00:00:00 GMT".to_string()),
            }
        );
        assert_eq!(transport.requests.borrow().len(), 2);
    }

    #[test]
    fn fetch_https_text_rejects_private_redirect_target() {
        let transport = FakeTransport::new(vec![Ok(response(
            302,
            Some("https://127.0.0.1/catalog.json"),
            "",
        ))]);

        let err = fetch_https_text(&transport, "https://example.test/start.json", None)
            .expect_err("private redirect target should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn fetch_https_text_sends_conditional_headers() {
        let transport = FakeTransport::new(vec![Ok(NetworkResponse {
            status: 304,
            location: None,
            etag: None,
            last_modified: None,
            body: Vec::new(),
        })]);

        let result = fetch_https_text(
            &transport,
            "https://example.test/catalog.json",
            Some(ConditionalRequestHeaders {
                etag: Some("\"catalog-v1\"".to_string()),
                last_modified: Some("Tue, 16 Jun 2026 00:00:00 GMT".to_string()),
            }),
        )
        .expect("not modified should be handled");

        assert_eq!(
            result,
            FetchTextResult::NotModified {
                final_url: "https://example.test/catalog.json".to_string()
            }
        );
        assert_eq!(
            transport.requests.borrow()[0].conditional_headers,
            Some(ConditionalRequestHeaders {
                etag: Some("\"catalog-v1\"".to_string()),
                last_modified: Some("Tue, 16 Jun 2026 00:00:00 GMT".to_string()),
            })
        );
    }

    #[test]
    fn fetch_https_text_rejects_large_body() {
        let large_body = "x".repeat((MAX_RESPONSE_BYTES + 1) as usize);
        let transport = FakeTransport::new(vec![Ok(NetworkResponse {
            status: 200,
            location: None,
            etag: None,
            last_modified: None,
            body: large_body.into_bytes(),
        })]);

        let err = fetch_https_text(&transport, "https://example.test/catalog.json", None)
            .expect_err("oversized body should fail");

        assert_eq!(err.code, "NETWORK_ERROR");
    }
}

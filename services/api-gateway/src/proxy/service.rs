use crate::config::Upstreams;
use anyhow::{Result, bail};
use api_gateway_domain::{Breaker, Upstream};
use axum::{
    body::Body,
    extract::Request,
    http::{HeaderMap, HeaderName, HeaderValue, header},
    response::Response,
};
use std::{
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

const HOP_BY_HOP: [&str; 8] = [
    "connection",
    "keep-alive",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

/// Reverse proxy with one circuit breaker per upstream service.
pub struct Proxy {
    client: reqwest::Client,
    upstreams: Upstreams,
    breakers: Vec<Mutex<Breaker>>,
}

fn forwardable(headers: &HeaderMap, drop_host: bool) -> HeaderMap {
    let mut out = HeaderMap::new();
    for (name, value) in headers {
        if HOP_BY_HOP.contains(&name.as_str()) || (drop_host && name == header::HOST) {
            continue;
        }
        out.append(name.clone(), value.clone());
    }
    out
}

impl Proxy {
    pub fn new(upstreams: Upstreams) -> Result<Self> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .read_timeout(Duration::from_secs(5))
            .pool_idle_timeout(Duration::from_secs(30))
            .pool_max_idle_per_host(10)
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            client,
            upstreams,
            breakers: Upstream::ALL
                .iter()
                .map(|_| Mutex::new(Breaker::default()))
                .collect(),
        })
    }

    pub async fn forward(
        &self,
        upstream: Upstream,
        req: Request,
        client_ip: IpAddr,
        request_id: &str,
    ) -> Result<Response> {
        let breaker = &self.breakers[upstream.index()];
        if !breaker.lock().unwrap().allow(Instant::now()) {
            bail!("upstream circuit open");
        }

        let base = self.upstreams.get(upstream);
        let mut url = base.clone();
        let joined = format!(
            "{}/{}",
            base.path().trim_end_matches('/'),
            req.uri().path().trim_start_matches('/')
        );
        url.set_path(&joined);
        url.set_query(req.uri().query());

        let (parts, body) = req.into_parts();
        let mut headers = forwardable(&parts.headers, true);
        let forwarded = match parts
            .headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
        {
            Some(prior) => format!("{prior}, {client_ip}"),
            None => client_ip.to_string(),
        };
        if let Ok(value) = HeaderValue::from_str(&forwarded) {
            headers.insert(HeaderName::from_static("x-forwarded-for"), value);
        }
        if let Ok(value) = HeaderValue::from_str(request_id) {
            headers.insert(HeaderName::from_static("x-request-id"), value);
        }
        let has_body = parts
            .headers
            .get(header::CONTENT_LENGTH)
            .is_some_and(|v| v != "0")
            || parts.headers.contains_key(header::TRANSFER_ENCODING);
        let mut request = self.client.request(parts.method, url).headers(headers);
        if has_body {
            request = request.body(reqwest::Body::wrap_stream(body.into_data_stream()));
        }

        let result = request.send().await;
        let success = result
            .as_ref()
            .is_ok_and(|response| response.status().as_u16() < 500);
        breaker.lock().unwrap().record(Instant::now(), success);
        let upstream_response = result?;

        let mut response = Response::builder().status(upstream_response.status());
        if let Some(out) = response.headers_mut() {
            *out = forwardable(upstream_response.headers(), false);
            if let Ok(value) = HeaderValue::from_str(request_id) {
                out.insert(HeaderName::from_static("x-request-id"), value);
            }
        }
        Ok(response.body(Body::from_stream(upstream_response.bytes_stream()))?)
    }
}

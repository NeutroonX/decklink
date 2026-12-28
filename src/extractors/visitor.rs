use std::{
    convert::Infallible,
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::request::Parts,
};
use loco_rs::{app::AppContext, prelude::RemoteIP};

/// The address a request comes from.
///
/// Loco believes the `X-Forwarded-For` header no matter who sends it. A visitor who reaches the
/// server directly could pretend to be somebody new with every request. So the header counts only
/// when the connection comes from this machine, where the proxy is. A host whose own proxy is the
/// only way to the server, such as Vercel, says so with the setting `only_behind_proxy`.
pub struct Visitor(pub IpAddr);

impl FromRequestParts<AppContext> for Visitor {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self, Infallible> {
        let settings = ctx.config.settings.as_ref();
        let setting = settings.and_then(|settings| settings.get("only_behind_proxy"));
        Self::of(parts, setting == Some(&true.into())).await
    }
}

impl Visitor {
    async fn of(parts: &mut Parts, only_behind_proxy: bool) -> Result<Self, Infallible> {
        let sender = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(address)| address.ip().to_canonical());
        let is_proxy = only_behind_proxy || sender.as_ref().is_some_and(IpAddr::is_loopback);
        let address = match RemoteIP::from_request_parts(parts, &()).await? {
            RemoteIP::Forwarded(visitor) if is_proxy => Some(visitor),
            _ => sender,
        };
        // Requests without any address share one, and with it one count of wrong passwords.
        Ok(Self(address.unwrap_or(Ipv4Addr::UNSPECIFIED.into())))
    }
}

#[cfg(test)]
mod tests {
    use axum::http::Request;
    use loco_rs::controller::middleware::remote_ip::ClientIpSource;

    use super::*;

    /// Who the server takes for the visitor when `sender` connects and names `forwarded`.
    async fn visitor(sender: &str, forwarded: &str) -> String {
        seen(sender, forwarded, false).await
    }

    async fn seen(sender: &str, forwarded: &str, only_behind_proxy: bool) -> String {
        let sender = SocketAddr::new(sender.parse().unwrap(), 50_000);
        let (mut parts, ()) = Request::builder()
            .extension(ClientIpSource::RightmostXForwardedFor)
            .extension(ConnectInfo(sender))
            .header("x-forwarded-for", forwarded)
            .body(())
            .unwrap()
            .into_parts();
        let Ok(Visitor(address)) = Visitor::of(&mut parts, only_behind_proxy).await;
        address.to_string()
    }

    #[tokio::test]
    async fn the_proxy_on_this_machine_says_who_the_visitor_is() {
        for proxy in ["127.0.0.1", "::1", "::ffff:127.0.0.1"] {
            assert_eq!(visitor(proxy, "203.0.113.7").await, "203.0.113.7");
        }
    }

    /// Some proxies add the real address to whatever the visitor sent.
    #[tokio::test]
    async fn only_the_last_address_comes_from_the_proxy() {
        let forwarded = "198.51.100.1, 203.0.113.7";
        assert_eq!(visitor("127.0.0.1", forwarded).await, "203.0.113.7");
    }

    #[tokio::test]
    async fn nobody_else_can_pretend_to_be_a_visitor() {
        for sender in [
            "203.0.113.7",
            "2001:db8::7",
            "192.168.1.20",
            "10.0.0.5",
            "fd00::5",
        ] {
            assert_eq!(visitor(sender, "198.51.100.1").await, sender);
        }
    }

    #[tokio::test]
    async fn where_only_a_proxy_can_connect_it_may_be_anywhere() {
        assert_eq!(seen("10.0.0.5", "203.0.113.7", true).await, "203.0.113.7");
        assert_eq!(seen("10.0.0.5", "somebody", true).await, "10.0.0.5");
    }

    #[tokio::test]
    async fn without_a_usable_header_the_visitor_is_the_sender() {
        assert_eq!(visitor("127.0.0.1", "somebody").await, "127.0.0.1");
    }
}

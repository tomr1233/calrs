//! ExpressNext's favicons and web manifest, baked into the binary.
//!
//! On cp-1 Caddy served these from /srv/calrs-icons in front of calrs, which has no
//! routes for them. In the cluster nothing sits in front that can serve files, so the
//! binary serves them itself. The files are `assets/expressnext/`; `base.html` links them.

use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};

/// Every path `icon` answers. The router registers each one, so no other route
/// (the legacy `/{slug}` booking page in particular) ever sees them.
pub const PATHS: [&str; 7] = [
    "/favicon.ico",
    "/favicon-16x16.png",
    "/favicon-32x32.png",
    "/apple-touch-icon.png",
    "/android-chrome-192x192.png",
    "/android-chrome-512x512.png",
    "/site.webmanifest",
];

fn file(path: &str) -> Option<(&'static [u8], &'static str)> {
    Some(match path {
        "/favicon.ico" => (
            include_bytes!("../../assets/expressnext/favicon.ico"),
            "image/vnd.microsoft.icon",
        ),
        "/favicon-16x16.png" => (
            include_bytes!("../../assets/expressnext/favicon-16x16.png"),
            "image/png",
        ),
        "/favicon-32x32.png" => (
            include_bytes!("../../assets/expressnext/favicon-32x32.png"),
            "image/png",
        ),
        "/apple-touch-icon.png" => (
            include_bytes!("../../assets/expressnext/apple-touch-icon.png"),
            "image/png",
        ),
        "/android-chrome-192x192.png" => (
            include_bytes!("../../assets/expressnext/android-chrome-192x192.png"),
            "image/png",
        ),
        "/android-chrome-512x512.png" => (
            include_bytes!("../../assets/expressnext/android-chrome-512x512.png"),
            "image/png",
        ),
        "/site.webmanifest" => (
            include_bytes!("../../assets/expressnext/site.webmanifest"),
            "application/manifest+json",
        ),
        _ => return None,
    })
}

pub async fn icon(uri: Uri) -> Response {
    match file(uri.path()) {
        Some((body, content_type)) => (
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "public, max-age=86400"),
            ],
            body,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_has_a_file() {
        for p in PATHS {
            let (body, _) = file(p).unwrap_or_else(|| panic!("no file for {p}"));
            assert!(!body.is_empty(), "{p} is empty");
        }
        assert!(file("/robots.txt").is_none());
    }
}

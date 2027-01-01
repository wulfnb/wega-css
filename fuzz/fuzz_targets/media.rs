//! Media query lists, and matching them.
#![no_main]
use libfuzzer_sys::fuzz_target;
use wega_css_parser::{MediaContext, matches_media, parse_media_query_list};

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let queries = parse_media_query_list(text);
        matches_media(&queries, &MediaContext::default());
    }
});

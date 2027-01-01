//! Selector lists from style sheets and querySelector, and their serialization.
#![no_main]
use libfuzzer_sys::fuzz_target;
use wega_css_selectors::*;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = parse_selector_list(text);
        let _ = supports_selector(text);
        let _ = serialize_selector_list(text);
        let _ = serialize_nested_selector_list(text);
    }
});

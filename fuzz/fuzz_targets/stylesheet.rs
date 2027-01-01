//! Style sheets, including typed values, media conditions and selectors inside them.
#![no_main]
use libfuzzer_sys::fuzz_target;
use wega_css_parser::StyleSheet;

fuzz_target!(|data: &[u8]| {
    if let Ok(css) = std::str::from_utf8(data) {
        let _ = StyleSheet::parse(css).finish();
    }
});

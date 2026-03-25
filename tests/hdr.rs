#![cfg(feature = "std")]
#[cfg(test)]
use ai_imagesize::{size, ImageSize};

#[test]
#[cfg(feature = "hdr")]
fn hdr_test() {
    let dim = size("tests/images/hdr/test.hdr").unwrap();
    assert_eq!(
        dim,
        ImageSize {
            width: 100,
            height: 67
        }
    );
}

#![cfg(feature = "std")]
#[cfg(test)]
use ai_imagesize::{size, ImageSize};

#[test]
#[cfg(feature = "dds")]
fn dds_test() {
    let dim = size("tests/images/dds/test.dds").unwrap();
    assert_eq!(
        dim,
        ImageSize {
            width: 100,
            height: 67
        }
    );
}

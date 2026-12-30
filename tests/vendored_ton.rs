//! What a contract's own data must not do to the vendored `ton` crate, whose test data is not vendored.

use ton::tep::jetton::JettonMetadata;
use ton::tep::metadata::{META_DECIMALS, Metadata as _, MetadataDict};
use ton::tep::snake_data::SnakeData;
use ton::ton_core::types::tlb_core::TLBRef;

#[test]
fn jetton_decimals_that_are_no_number_are_left_out() -> Result<(), ton::errors::TonError> {
    for (text, expected) in [("6", Some(6)), ("256", None), ("-1", None), ("", None), ("x", None)] {
        let mut dict = MetadataDict::new();
        let _ = dict.insert(META_DECIMALS.clone(), TLBRef::new(SnakeData::from(text)));
        assert_eq!(JettonMetadata::from_data(&dict, None)?.decimals, expected, "{text}");
    }
    Ok(())
}

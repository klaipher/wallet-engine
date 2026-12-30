//! Bytes a stranger chooses, through the exported entry points that need no network: a `signData` cell with its TL-B
//! schema, a `BoC`, a `ton://transfer` link and an address. Each must answer or refuse, never panic.
#![no_main]

use libfuzzer_sys::fuzz_target;
use wallet_engine::{Boc, decode_ton_connect_sign_data_cell, is_valid_ton_address, parse_ton_transfer_link};

fuzz_target!(|data: &[u8]| {
    let Some((&selector, rest)) = data.split_first() else {
        return;
    };
    match selector % 3 {
        0 => {
            // The schema is what comes before the first zero byte, the cell what follows it.
            let at = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
            let (schema, cell) = rest.split_at(at);
            let cell = cell.get(1..).unwrap_or_default().to_vec();
            drop(decode_ton_connect_sign_data_cell(String::from_utf8_lossy(schema).into_owned(), cell, selector & 4 != 0));
        }
        1 => drop(Boc::try_from(rest.to_vec())),
        _ => {
            let text = String::from_utf8_lossy(rest).into_owned();
            drop(parse_ton_transfer_link(text.clone()));
            let _ = is_valid_ton_address(text);
        }
    }
});

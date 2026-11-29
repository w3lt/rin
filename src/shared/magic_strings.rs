//! This file contains the magic strings used in the codebase.

macro_rules! hub_rin_wd {
    () => {
        "/home/hub/rin"
    };
}

#[cfg(feature = "host")]
pub const HUB_RIN_WD: &str = hub_rin_wd!();
pub const HUB_RIN_CONFIG_PATH: &str = concat!(hub_rin_wd!(), "/rin.json");
pub const HUB_RIN_TOKEN_PATH: &str = concat!(hub_rin_wd!(), "/tokens.json");
pub const HUB_RIN_DB_PATH: &str = concat!(hub_rin_wd!(), "/hub.db");

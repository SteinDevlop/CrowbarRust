//! cr-mdl::v44_49::phy — lectura de colisión PHY (v44–49).

use crate::common::reader::{Companion, DecodeError};
use cr_domain::model::{Collision, Solid};

pub fn read_collision(
    _data: &[u8],
    _phy_checksum: i32,
) -> Result<(Collision, Option<i32>), DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Phy,
        offset: 0,
        reason: "not implemented",
    })
}

pub fn read_solids(
    _data: &[u8],
    _solid_offset: i32,
    _solid_count: i32,
) -> Result<Vec<Solid>, DecodeError> {
    Err(DecodeError::Corrupt {
        file: Companion::Phy,
        offset: 0,
        reason: "not implemented",
    })
}

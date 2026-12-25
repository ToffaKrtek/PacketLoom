#![allow(unused)]

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PacketError {
    #[error("CreateError")]
    CreateError
}

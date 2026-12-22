use num_derive::FromPrimitive;
use num_traits::FromPrimitive;
use solana_program::{msg, program_error::ProgramError};
use thiserror::Error;

/// Errors that may be returned by the Engraver program.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq, FromPrimitive)]
#[repr(u32)]
pub enum MplEngraverError {
    /// The instruction passed in was invalid.
    #[error("Invalid Instruction")]
    InvalidInstruction = 0,
    /// The account was not owned by the expected program.
    #[error("Invalid Account owner")]
    InvalidAccountOwner = 1,
    /// The mint does not match the metadata account.
    #[error("The mint does not match the metadata account")]
    MintMetadataMismatch = 2,
    /// The mint does not match the token account.
    #[error("The mint does not match the token account")]
    MintTokenMismatch = 3,
    /// The edition supply is not zero.
    #[error("The edition supply is not zero")]
    EditionSupplyMismatch = 4,
    /// The derived PDA is not valid.
    #[error("The derived PDA is not valid")]
    DerivedKeyInvalid = 5,
}

impl From<MplEngraverError> for ProgramError {
    fn from(e: MplEngraverError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

/// Log a readable message for an error returned by the program.
pub(crate) fn print_error(error: &ProgramError) {
    match error {
        ProgramError::Custom(code) => match MplEngraverError::from_u32(*code) {
            Some(error) => msg!("{}", error),
            None => msg!("Error: Unknown"),
        },
        error => msg!("Error: {}", error),
    }
}

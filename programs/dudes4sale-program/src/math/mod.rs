use anchor_lang::prelude::*;

pub fn percentage(n: u64, percent: u64) -> Result<u64> {
    let Some(first) = n.checked_mul(percent) else {
        return Err(MathError::MulError.into());
    };

    let Some(profit) = first.checked_div(100) else {
        return Err(MathError::MulError.into());
    };

    Ok(profit)
}

#[error_code]
pub enum MathError {
    #[msg("MulError")]
    MulError,
    #[msg("DivError")]
    DivError,
    #[msg("SubError")]
    SubError,
    #[msg("AddError")]
    AddError,
}

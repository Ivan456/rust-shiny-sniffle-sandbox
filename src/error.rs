use thiserror::Error;

#[derive(Debug, Error)]
pub enum PaymentError {
    #[error("Insufficient funds for withdrawal")]
    InsufficientFunds,
    #[error("Account is locked")]
    AccountLocked,
}

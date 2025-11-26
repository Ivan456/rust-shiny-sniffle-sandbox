use crate::error::PaymentError;
use rust_decimal::Decimal;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Account {
    pub client: u16,
    pub available: Decimal,
    pub held: Decimal,
    pub total: Decimal,
    pub locked: bool,
}

impl Account {
    pub fn new(client_id: u16) -> Self {
        Self {
            client: client_id,
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            total: Decimal::ZERO,
            locked: false,
        }
    }

    pub fn deposit(&mut self, amount: Decimal) -> Result<(), PaymentError> {
        if self.locked {
            return Err(PaymentError::AccountLocked);
        }
        self.available += amount;
        self.total += amount;
        Ok(())
    }

    pub fn withdraw(&mut self, amount: Decimal) -> Result<(), PaymentError> {
        if self.locked {
            return Err(PaymentError::AccountLocked);
        }
        if self.available < amount {
            return Err(PaymentError::InsufficientFunds);
        }
        self.available -= amount;
        self.total -= amount;
        Ok(())
    }

    pub fn hold_funds(&mut self, amount: Decimal) -> Result<(), PaymentError> {
        if self.locked {
            return Err(PaymentError::AccountLocked);
        }
        if self.available < amount {
            return Err(PaymentError::InsufficientFunds);
        }
        self.available -= amount;
        self.held += amount;
        Ok(())
    }

    pub fn release_funds(&mut self, amount: Decimal) {
        self.held -= amount;
        self.available += amount;
    }

    pub fn chargeback(&mut self, amount: Decimal) {
        self.held -= amount;
        self.total -= amount;
        self.locked = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_account() {
        let account = Account::new(1);
        assert_eq!(account.client, 1);
        assert_eq!(account.available, Decimal::ZERO);
        assert_eq!(account.held, Decimal::ZERO);
        assert_eq!(account.total, Decimal::ZERO);
        assert!(!account.locked);
    }

    #[test]
    fn test_deposit() {
        let mut account = Account::new(1);
        assert!(account.deposit(Decimal::new(100, 1)).is_ok());
        assert_eq!(account.available, Decimal::new(100, 1));
        assert_eq!(account.total, Decimal::new(100, 1));
    }

    #[test]
    fn test_withdraw_sufficient_funds() {
        let mut account = Account::new(1);
        account.deposit(Decimal::new(100, 1)).unwrap();
        assert!(account.withdraw(Decimal::new(50, 1)).is_ok());
        assert_eq!(account.available, Decimal::new(50, 1));
        assert_eq!(account.total, Decimal::new(50, 1));
    }

    #[test]
    fn test_withdraw_insufficient_funds() {
        let mut account = Account::new(1);
        account.deposit(Decimal::new(50, 1)).unwrap();
        assert!(account.withdraw(Decimal::new(100, 1)).is_err());
        assert_eq!(account.available, Decimal::new(50, 1));
    }

    #[test]
    fn test_hold_funds() {
        let mut account = Account::new(1);
        account.deposit(Decimal::new(100, 1)).unwrap();
        assert!(account.hold_funds(Decimal::new(100, 1)).is_ok());
        assert_eq!(account.available, Decimal::ZERO);
        assert_eq!(account.held, Decimal::new(100, 1));
        assert_eq!(account.total, Decimal::new(100, 1));
    }

    #[test]
    fn test_release_funds() {
        let mut account = Account::new(1);
        account.deposit(Decimal::new(100, 1)).unwrap();
        account.hold_funds(Decimal::new(100, 1)).unwrap();
        account.release_funds(Decimal::new(100, 1));
        assert_eq!(account.available, Decimal::new(100, 1));
        assert_eq!(account.held, Decimal::ZERO);
    }

    #[test]
    fn test_chargeback() {
        let mut account = Account::new(1);
        account.deposit(Decimal::new(100, 1)).unwrap();
        account.hold_funds(Decimal::new(100, 1)).unwrap();
        account.chargeback(Decimal::new(100, 1));
        assert_eq!(account.available, Decimal::ZERO);
        assert_eq!(account.held, Decimal::ZERO);
        assert_eq!(account.total, Decimal::ZERO);
        assert!(account.locked);
    }

    #[test]
    fn test_locked_account_rejects_operations() {
        let mut account = Account::new(1);
        account.deposit(Decimal::new(100, 1)).unwrap();
        account.hold_funds(Decimal::new(100, 1)).unwrap();
        account.chargeback(Decimal::new(100, 1));

        assert!(account.deposit(Decimal::new(50, 1)).is_err());
        assert!(account.withdraw(Decimal::new(10, 1)).is_err());
    }
}

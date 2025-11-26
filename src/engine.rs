use crate::account::Account;
use crate::types::{Transaction, TransactionRecord, TransactionType};
use rust_decimal::Decimal;
use std::collections::HashMap;

pub struct PaymentEngine {
    accounts: HashMap<u16, Account>,
    transactions: HashMap<u32, Transaction>,
}

impl PaymentEngine {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
            transactions: HashMap::new(),
        }
    }

    fn get_or_create_account(&mut self, client_id: u16) -> &mut Account {
        self.accounts
            .entry(client_id)
            .or_insert_with(|| Account::new(client_id))
    }

    fn process_deposit(&mut self, client_id: u16, tx_id: u32, amount: Decimal) {
        let account = self.get_or_create_account(client_id);

        if let Err(e) = account.deposit(amount) {
            eprintln!("Warning: Failed to process deposit tx {}: {}", tx_id, e);
            return;
        }

        self.transactions.insert(
            tx_id,
            Transaction {
                client_id,
                amount,
                disputed: false,
            },
        );
    }

    fn process_withdrawal(&mut self, client_id: u16, tx_id: u32, amount: Decimal) {
        let account = self.get_or_create_account(client_id);

        if let Err(e) = account.withdraw(amount) {
            eprintln!("Warning: Failed to process withdrawal tx {}: {}", tx_id, e);
            return;
        }

        self.transactions.insert(
            tx_id,
            Transaction {
                client_id,
                amount,
                disputed: false,
            },
        );
    }

    fn process_dispute(&mut self, client_id: u16, tx_id: u32) {
        let transaction = match self.transactions.get(&tx_id) {
            Some(tx) => tx.clone(),
            None => {
                eprintln!(
                    "Warning: Cannot dispute tx {} - transaction not found",
                    tx_id
                );
                return;
            }
        };

        if transaction.client_id != client_id {
            eprintln!("Warning: Cannot dispute tx {} - client mismatch", tx_id);
            return;
        }

        if transaction.disputed {
            eprintln!("Warning: Cannot dispute tx {} - already disputed", tx_id);
            return;
        }

        let account = self.get_or_create_account(client_id);
        if let Err(e) = account.hold_funds(transaction.amount) {
            eprintln!("Warning: Failed to hold funds for dispute tx {}: {}", tx_id, e);
        } else {
            if let Some(tx) = self.transactions.get_mut(&tx_id) {
                tx.disputed = true;
            }
        }
    }

    fn process_resolve(&mut self, client_id: u16, tx_id: u32) {
        let transaction = match self.transactions.get(&tx_id) {
            Some(tx) => tx.clone(),
            None => {
                eprintln!(
                    "Warning: Cannot resolve tx {} - transaction not found",
                    tx_id
                );
                return;
            }
        };

        if transaction.client_id != client_id {
            eprintln!("Warning: Cannot resolve tx {} - client mismatch", tx_id);
            return;
        }

        if !transaction.disputed {
            eprintln!(
                "Warning: Cannot resolve tx {} - not under dispute",
                tx_id
            );
            return;
        }

        let account = self.get_or_create_account(client_id);
        account.release_funds(transaction.amount);

        if let Some(tx) = self.transactions.get_mut(&tx_id) {
            tx.disputed = false;
        }
    }

    fn process_chargeback(&mut self, client_id: u16, tx_id: u32) {
        let transaction = match self.transactions.get(&tx_id) {
            Some(tx) => tx.clone(),
            None => {
                eprintln!(
                    "Warning: Cannot chargeback tx {} - transaction not found",
                    tx_id
                );
                return;
            }
        };

        if transaction.client_id != client_id {
            eprintln!(
                "Warning: Cannot chargeback tx {} - client mismatch",
                tx_id
            );
            return;
        }

        if !transaction.disputed {
            eprintln!(
                "Warning: Cannot chargeback tx {} - not under dispute",
                tx_id
            );
            return;
        }

        let account = self.get_or_create_account(client_id);
        account.chargeback(transaction.amount);

        if let Some(tx) = self.transactions.get_mut(&tx_id) {
            tx.disputed = false;
        }
    }

    pub fn process_transaction(&mut self, record: TransactionRecord) {
        match record.tx_type {
            TransactionType::Deposit => {
                if let Some(amount) = record.amount {
                    self.process_deposit(record.client, record.tx, amount);
                } else {
                    eprintln!("Warning: Deposit tx {} missing amount", record.tx);
                }
            }
            TransactionType::Withdrawal => {
                if let Some(amount) = record.amount {
                    self.process_withdrawal(record.client, record.tx, amount);
                } else {
                    eprintln!("Warning: Withdrawal tx {} missing amount", record.tx);
                }
            }
            TransactionType::Dispute => {
                self.process_dispute(record.client, record.tx);
            }
            TransactionType::Resolve => {
                self.process_resolve(record.client, record.tx);
            }
            TransactionType::Chargeback => {
                self.process_chargeback(record.client, record.tx);
            }
        }
    }

    pub fn get_accounts(&self) -> Vec<Account> {
        let mut accounts: Vec<_> = self.accounts.values().cloned().collect();
        accounts.sort_by_key(|a| a.client);
        accounts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_deposit() {
        let mut engine = PaymentEngine::new();
        engine.process_deposit(1, 1, Decimal::new(100, 1));

        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, Decimal::new(100, 1));
        assert_eq!(account.total, Decimal::new(100, 1));
    }

    #[test]
    fn test_dispute_resolve_flow() {
        let mut engine = PaymentEngine::new();
        engine.process_deposit(1, 1, Decimal::new(100, 1));
        engine.process_dispute(1, 1);

        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, Decimal::ZERO);
        assert_eq!(account.held, Decimal::new(100, 1));

        engine.process_resolve(1, 1);

        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, Decimal::new(100, 1));
        assert_eq!(account.held, Decimal::ZERO);
    }

    #[test]
    fn test_dispute_chargeback_flow() {
        let mut engine = PaymentEngine::new();
        engine.process_deposit(1, 1, Decimal::new(100, 1));
        engine.process_dispute(1, 1);
        engine.process_chargeback(1, 1);

        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.total, Decimal::ZERO);
        assert!(account.locked);
    }

    #[test]
    fn test_multiple_clients() {
        let mut engine = PaymentEngine::new();
        engine.process_deposit(1, 1, Decimal::new(100, 1));
        engine.process_deposit(2, 2, Decimal::new(200, 1));

        assert_eq!(engine.accounts.get(&1).unwrap().total, Decimal::new(100, 1));
        assert_eq!(engine.accounts.get(&2).unwrap().total, Decimal::new(200, 1));
    }
}

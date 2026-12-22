use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum EscrowStatus {
    Pending,
    Funded,
    Completed,
    Disputed,
    Refunded,
    Arbitrated(bool),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EscrowTransaction {
    pub id: String,
    pub payer: String,
    pub payee: String,
    pub amount: f64,
    pub status: EscrowStatus,
    pub arbitrator: Option<String>,
}

pub struct EscrowManager {
    pub transactions: std::collections::HashMap<String, EscrowTransaction>,
}

impl EscrowManager {
    pub fn new() -> Self {
        Self { transactions: std::collections::HashMap::new() }
    }

    pub fn create_transaction(&mut self, payer: String, payee: String, amount: f64) -> String {
        let id = Uuid::new_v4().to_string();
        let tx = EscrowTransaction {
            id: id.clone(),
            payer,
            payee,
            amount,
            status: EscrowStatus::Pending,
            arbitrator: None,
        };
        self.transactions.insert(id.clone(), tx);
        id
    }

    pub fn fund(&mut self, id: &str) -> bool {
        if let Some(tx) = self.transactions.get_mut(id) {
            if tx.status == EscrowStatus::Pending {
                tx.status = EscrowStatus::Funded;
                return true;
            }
        }
        false
    }

    pub fn release(&mut self, id: &str) -> bool {
        if let Some(tx) = self.transactions.get_mut(id) {
            if tx.status == EscrowStatus::Funded {
                tx.status = EscrowStatus::Completed;
                return true;
            }
        }
        false
    }

    pub fn dispute(&mut self, id: &str, arbitrator_id: String) -> bool {
        if let Some(tx) = self.transactions.get_mut(id) {
            if tx.status == EscrowStatus::Funded {
                tx.status = EscrowStatus::Disputed;
                tx.arbitrator = Some(arbitrator_id);
                return true;
            }
        }
        false
    }

    pub fn resolve_dispute(&mut self, id: &str, release_to_payee: bool) -> bool {
        if let Some(tx) = self.transactions.get_mut(id) {
            if tx.status == EscrowStatus::Disputed {
                tx.status = EscrowStatus::Arbitrated(release_to_payee);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn funded_manager() -> (EscrowManager, String) {
        let mut m = EscrowManager::new();
        let id = m.create_transaction("payer".to_string(), "payee".to_string(), 1.0);
        assert!(m.fund(&id));
        (m, id)
    }

    #[test]
    fn test_fund_only_pending() {
        let mut m = EscrowManager::new();
        let id = m.create_transaction("a".to_string(), "b".to_string(), 5.0);
        assert!(m.fund(&id));
        // Second fund must not rewind state.
        assert!(!m.fund(&id));
        assert!(!m.fund("missing-id"));
    }

    #[test]
    fn test_full_lifecycle() {
        let (mut m, id) = funded_manager();
        assert!(m.dispute(&id, "arbiter".to_string()));
        // Disputed escrow cannot be funded or disputed again.
        assert!(!m.fund(&id));
        assert!(!m.dispute(&id, "arbiter".to_string()));
        assert!(m.resolve_dispute(&id, true));
        assert_eq!(
            m.transactions.get(&id).unwrap().status,
            EscrowStatus::Arbitrated(true)
        );
        // Terminal states stay terminal.
        assert!(!m.fund(&id));
        assert!(!m.release(&id));
    }
}

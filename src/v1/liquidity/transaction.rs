use super::account::PoolAccount;

#[derive(Debug)]
pub struct PoolTransaction {
    pub account_id: u16,
    pub amount: u64,
    pub message: String,
}

pub fn create_transaction(
    acc: &mut PoolAccount,
    amount: u64,
    message: String,
) -> Result<PoolTransaction, String> {
    match acc.withdraw(amount) {
        Ok(_) => Ok(PoolTransaction {
            account_id: acc.id,
            amount,
            message,
        }),
        Err(err) => Err(err),
    }
}

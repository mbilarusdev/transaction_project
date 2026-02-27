#[derive(Debug)]
pub struct PoolAccount {
    pub id: u16,
    pub name: String,
    pub balance: u64,
}

impl PoolAccount {
    pub fn withdraw(&mut self, amount: u64) -> Result<(), String> {
        match self.balance.checked_sub(amount) {
            Some(new_balance) => {
                self.balance = new_balance;
                Ok(())
            }
            None => Err(format!(
                "Недостаточно средств! Баланс: {}, запрашиваемо: {}",
                self.balance, amount
            )),
        }
    }
}
impl Drop for PoolAccount {
    fn drop(&mut self) {
        println!(
            ">>> Аккаунт '{}' только что был удален из памяти!",
            self.name
        );
    }
}

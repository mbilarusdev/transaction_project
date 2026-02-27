use transaction_project::v1::liquidity;

fn main() {
    let tx_result;

    {
        let mut account = liquidity::PoolAccount {
            id: 12,
            name: String::from("My account"),
            balance: 150,
        };

        tx_result = liquidity::create_transaction(&mut account, 350, String::from("From Bob"));
    }

    println!("{tx_result:?}")
}

use alloy_primitives::{address, U256};
use oz_rust_workshop::{compute_hashes, AddressHashes};

// Issue here is that we're hashing the public key with known constants. Currently there are ~320 million addresses on Ethereum
// This means we can easily brute force all existing addresses to find the original public key
fn main() {
    // list of eligible accounts (default accounts from `anvil`)
    let eligible_addresses = vec![address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266")];

    // Ethereum mainnet chain ID
    let chain_id = U256::from(1);

    let mut address_hashes_vec: Vec<AddressHashes> = Vec::with_capacity(eligible_addresses.len());
    for address in eligible_addresses {
        let address_hashes = compute_hashes!(address, chain_id);
        address_hashes_vec.push(address_hashes.clone());

        println!("address_hashes: {:#?}", address_hashes);
    }
}

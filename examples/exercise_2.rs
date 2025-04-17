use alloy_primitives::{address, U256};
use oz_rust_workshop::{compute_hashes, AddressHashes};

// This program helps a user create a signature: the signature is composed of two parts
// 1. hash(public key + chain ID)
// 2. hash(public key + constant message)
// 3. the final hash the user will submit is the hash(hash1 + hash2)
// This makes it impossible to reverse compute the public key from the hash
fn main() {
    let eligible_addresses = vec![
        address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"),
        address!("0x70997970C51812dc3A010C7d01b50e0d17dc79C8"),
        address!("0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC"),
        address!("0x90F79bf6EB2c4f870365E785982E1f101E93b906"),
        address!("0x15d34AAf54267DB7D7c367839AAf71A00a2C6A65"),
    ];

    // Ethereum mainnet chain ID
    let chain_id = U256::from(1);

    let mut address_hashes_vec: Vec<AddressHashes> = Vec::with_capacity(eligible_addresses.len());
    for address in eligible_addresses {
        let address_hashes = compute_hashes!(address, chain_id);
        address_hashes_vec.push(address_hashes.clone());
    }
    println!("address_hashes_vec: {:#?}", address_hashes_vec);
}

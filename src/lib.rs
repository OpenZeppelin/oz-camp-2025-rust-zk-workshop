use alloy_primitives::{keccak256, Address, FixedBytes, Uint};

/// Struct containing the various hashes derived from an address
#[derive(Debug, Clone)]
pub struct AddressHashes {
    pub address_chain_hash: FixedBytes<32>,
    pub address_eligible_hash: FixedBytes<32>,
    pub final_hash: FixedBytes<32>,
}

/// Computes address hashes by combining address with chain ID and "eligible" string
pub fn compute_hashes(address: &Address, chain_id: &Uint<256, 4>) -> AddressHashes {
    // Create hash of (address + chain id)
    let address_chain_hash = {
        let mut data = Vec::new();
        data.extend_from_slice(&address.to_vec());
        data.extend_from_slice(&chain_id.to_be_bytes::<32>());
        keccak256(&data)
    };

    // Create hash of (address + "eligible")
    let address_eligible_hash = {
        let mut data = Vec::new();
        data.extend_from_slice(&address.to_vec());
        data.extend_from_slice(b"eligible");
        keccak256(&data)
    };

    // Concatenate both hashes and hash them again
    let final_hash = {
        let mut data = Vec::new();
        data.extend_from_slice(&address_chain_hash.to_vec());
        data.extend_from_slice(&address_eligible_hash.to_vec());
        keccak256(&data)
    };

    AddressHashes {
        address_chain_hash,
        address_eligible_hash,
        final_hash,
    }
}

// You can also export the macro if you want to use it directly
#[macro_export]
macro_rules! compute_hashes {
    ($address:expr, $chain_id:expr) => {{
        $crate::compute_hashes(&$address, &$chain_id)
    }};
}

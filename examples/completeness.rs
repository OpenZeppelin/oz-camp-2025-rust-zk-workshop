use num_bigint::BigUint;

struct RangeProofSystem {
    bit_limit: usize,
}

impl RangeProofSystem {
    fn new(bit_limit: usize) -> Self {
        RangeProofSystem {
            bit_limit: bit_limit - 1,
        }
    }

    fn generate_proof(&self, secret: &BigUint) -> Option<Vec<u8>> {
        // COMPLETENESS BUG: Incorrect bit length calculation
        // This doesn't properly handle the case where the highest bit is set
        let bit_length = secret.bits() as usize;

        if bit_length > self.bit_limit {
            // If secret exceeds bit limit, reject it
            return None;
        }

        // Create a commitment to the secret
        // (In a real system, this would involve cryptographic operations)
        let proof = secret.to_bytes_be();
        Some(proof)
    }

    fn verify_proof(&self, proof: &[u8], claimed_range: &BigUint) -> bool {
        // Convert proof back to number
        let secret = BigUint::from_bytes_be(proof);

        // Check if secret is in the claimed range
        &secret <= claimed_range
    }
}

fn main() {
    // Create a system that accepts 8-bit numbers
    let system = RangeProofSystem::new(8);

    // Valid case: 120 is representable in 7 bits
    let valid_secret = BigUint::from(120u32);
    let valid_range = BigUint::from(255u32); // 2^8 - 1

    if let Some(proof) = system.generate_proof(&valid_secret) {
        assert!(system.verify_proof(&proof, &valid_range));
        println!("Valid proof accepted correctly");
    }

    // COMPLETENESS BUG: 128 requires 8 bits but might be rejected
    // The bit_length calculation can be off by 1 for certain values
    let edge_secret = BigUint::from(128u32); // 2^7 = 10000000 in binary

    // This should generate a valid proof, but might fail due to incorrect bit counting
    match system.generate_proof(&edge_secret) {
        Some(_proof) => println!("Edge case proof generated correctly"),
        None => println!("COMPLETENESS BUG: Valid secret rejected incorrectly"),
    }
}

use num_bigint::BigUint;

struct RangeProofSystem {
    bit_limit: usize,
}

impl RangeProofSystem {
    fn new(bits: usize) -> Self {
        RangeProofSystem {
            bit_limit: bits - 1,
        }
    }

    fn generate_proof(&self, secret: &BigUint) -> Option<Vec<u8>> {
        let bit_length = secret.bits() as usize;

        if bit_length > self.bit_limit {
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

    let valid_secret = BigUint::from(120u32);
    let valid_range = BigUint::from(255u32);

    if let Some(proof) = system.generate_proof(&valid_secret) {
        assert!(system.verify_proof(&proof, &valid_range));
        println!("Valid proof accepted correctly");
    }
}

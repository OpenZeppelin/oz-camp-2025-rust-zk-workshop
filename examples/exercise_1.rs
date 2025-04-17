use std::u64;

const MODULUS: u64 = 184467420737095;

struct ProofSystem {
    // System parameters
    modulus: u64,
}

impl ProofSystem {
    fn new(modulus: u64) -> Self {
        ProofSystem { modulus }
    }

    fn verify_proof(&self, statement: u64, proof: u64) -> bool {
        let verification = (proof * proof) % self.modulus;

        // Check if proof^2 mod modulus equals statement
        verification == statement
    }
}

fn main() {
    let system = ProofSystem::new(MODULUS);

    let valid_statement = 1765627901634;
    let valid_proof = 13646723;
    assert!(system.verify_proof(valid_statement, valid_proof));
}

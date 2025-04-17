struct ProofSystem {
    // System parameters
    modulus: u64,
}

impl ProofSystem {
    fn new(modulus: u64) -> Self {
        ProofSystem { modulus }
    }

    fn verify_proof(&self, statement: u64, proof: u64) -> bool {
        // SOUNDNESS BUG: Insufficient overflow checking
        let verification = (proof * proof) % self.modulus;

        // Check if proof^2 mod modulus equals statement
        verification == statement
    }
}

fn main() {
    let system = ProofSystem::new(7); // Small modulus for example

    // Valid case: 4 is a square mod 7 (2^2 = 4)
    let valid_statement = 4;
    let valid_proof = 2;
    assert!(system.verify_proof(valid_statement, valid_proof));

    // EXPLOIT: Integer overflow can cause false verification
    // The calculation (proof * proof) might overflow before modulus is applied
    let false_statement = 4; // 4 is not a square mod 7
    let malicious_proof = u64::MAX - 1; // Carefully chosen to cause overflow

    // This should return false (3 is not a square mod 7)
    // But might return true due to overflow during (proof * proof)
    let result = system.verify_proof(false_statement, malicious_proof);
    println!("Verifier convinced of false statement: {}", result);
}

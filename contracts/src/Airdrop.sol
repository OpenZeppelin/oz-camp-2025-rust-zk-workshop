// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.13;

import "@openzeppelin-contracts-5.0.2/utils/structs/EnumerableSet.sol";

contract Airdrop {
    error UserNotEligible();
    using EnumerableSet for EnumerableSet.Bytes32Set;

    EnumerableSet.Bytes32Set private eligibleHashes;

    constructor(bytes32[] memory _eligibleHashes) {
        for (uint i = 0; i < _eligibleHashes.length; i++) {
            bytes32 hash = _eligibleHashes[i];
            eligibleHashes.add(hash);
        }
    }

    /**
     * @notice A user should post a proof that they have knowledge of the signature of an eligible public key
     * @dev Imagine there's no front running
     * @param user address is not connected to the eligible address from the proof.
     *             A user with wallet A can submit that the know the hash of another wallet X they own.
     * @param addressChainHash first part of the proof
     * @param addressEligibleHash second part of the proof
     */
    function claimAirdrop(
        address user,
        bytes32 addressChainHash,
        bytes32 addressEligibleHash
    ) external view {
        bool success = _verifyEligibilityProof(
            addressChainHash,
            addressEligibleHash
        );

        require(success, UserNotEligible());

        // Issue: even if the proof is valid, the contract should use a nullifier to ensure that a user doesn't claim more than once

        // proceed sending user the tokens
    }

    /// @notice Verify proof to check if signature is eligible
    function _verifyEligibilityProof(
        bytes32 addressChainHash,
        bytes32 addressEligibleHash
    ) private view returns (bool) {
        bytes32 combinedHash = keccak256(
            abi.encodePacked(addressChainHash, addressEligibleHash)
        );

        return eligibleHashes.contains(combinedHash);
    }
}

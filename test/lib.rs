#![doc = "LiteSVM tests for deploy/fail.so (run with `make test` or `cargo test`)."]

#[cfg(test)]
mod fail_tests {
    use litesvm::LiteSVM;
    use solana_instruction::Instruction;
    use solana_keypair::Keypair;
    use solana_message::Message;
    use solana_native_token::LAMPORTS_PER_SOL;
    use solana_pubkey::Pubkey;
    use solana_signature::Signature;
    use solana_signer::Signer;
    use solana_transaction::{
        versioned::VersionedTransaction, InstructionError, TransactionError, VersionedMessage,
    };

    /// Built by `make` at the repository root (`make all` or `make test`).
    const PROGRAM_SO: &[u8] = include_bytes!("../deploy/fail.so");

    #[test]
    fn instruction_to_fail_program_always_errors() {
        let program_id = Pubkey::new_unique();
        let payer = Keypair::new();

        let mut svm = LiteSVM::new()
            .with_sigverify(false)
            .with_blockhash_check(false);

        svm.airdrop(&payer.pubkey(), LAMPORTS_PER_SOL).unwrap();
        svm.add_program(program_id, PROGRAM_SO).unwrap();

        let ix = Instruction {
            program_id,
            accounts: vec![],
            data: vec![],
        };
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = VersionedTransaction {
            message: VersionedMessage::Legacy(msg),
            signatures: vec![Signature::new_unique()],
        };

        let err = svm
            .send_transaction(tx)
            .expect_err("transaction should fail: program always exits with non-success");

        let tx_err = err.err;
        match tx_err {
            TransactionError::InstructionError(_, e) => {
                assert_eq!(e, InstructionError::Custom(1));
            }
            other => panic!("expected InstructionError::Custom(1), got {:?}", other),
        }
    }
}

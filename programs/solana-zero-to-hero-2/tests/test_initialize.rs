use {
    anchor_lang::{
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_initialize_then_increment() {
    let program_id = solana_zero_to_hero_2::id();
    let payer = Keypair::new();
    let counter = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/solana_zero_to_hero_2.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let initialize_ix = Instruction::new_with_bytes(
        program_id,
        &solana_zero_to_hero_2::instruction::Initialize {}.data(),
        solana_zero_to_hero_2::accounts::Initialize {
            counter: counter.pubkey(),
            authority: payer.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let initialize_blockhash = svm.latest_blockhash();
    let initialize_msg = Message::new_with_blockhash(
        &[initialize_ix],
        Some(&payer.pubkey()),
        &initialize_blockhash,
    );
    let initialize_tx = VersionedTransaction::try_new(
        VersionedMessage::Legacy(initialize_msg),
        &[&payer, &counter],
    )
    .unwrap();
    svm.send_transaction(initialize_tx).unwrap();

    let created_account = svm.get_account(&counter.pubkey()).unwrap();
    let mut created_data = created_account.data.as_slice();
    let created_counter =
        solana_zero_to_hero_2::Counter::try_deserialize(&mut created_data).unwrap();

    assert_eq!(created_counter.authority, payer.pubkey());
    assert_eq!(created_counter.count, 0);

    let increment_ix = Instruction::new_with_bytes(
        program_id,
        &solana_zero_to_hero_2::instruction::Increment {}.data(),
        solana_zero_to_hero_2::accounts::Increment {
            counter: counter.pubkey(),
            authority: payer.pubkey(),
        }
        .to_account_metas(None),
    );

    let increment_blockhash = svm.latest_blockhash();
    let increment_msg =
        Message::new_with_blockhash(&[increment_ix], Some(&payer.pubkey()), &increment_blockhash);
    let increment_tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(increment_msg), &[&payer]).unwrap();
    svm.send_transaction(increment_tx).unwrap();

    let updated_account = svm.get_account(&counter.pubkey()).unwrap();
    let mut updated_data = updated_account.data.as_slice();
    let updated_counter =
        solana_zero_to_hero_2::Counter::try_deserialize(&mut updated_data).unwrap();

    assert_eq!(updated_counter.authority, payer.pubkey());
    assert_eq!(updated_counter.count, 1);
}

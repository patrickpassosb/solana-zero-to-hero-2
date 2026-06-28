# Solana Zero to Hero #2

Anchor counter program for the Superteam Brasil challenge.

## Requirements covered

- `initialize` instruction creates a counter account and sets its authority.
- `increment` instruction checks the authority and increments the counter.
- Rust integration test validates `initialize -> increment` locally with LiteSVM.
- Devnet interaction script initializes a counter and increments it once.

## Local commands

```bash
anchor build
cargo test
npm install
anchor deploy
anchor run interact
```

## Submission checklist

- Program ID: `AWhSJEmrnS7wSQWh4CbxC9RivSLGjpYt9dr2CRUQ4sn9`
- Deploy (program) Explorer link: https://explorer.solana.com/address/AWhSJEmrnS7wSQWh4CbxC9RivSLGjpYt9dr2CRUQ4sn9?cluster=devnet
- Initialize tx Explorer link: https://explorer.solana.com/tx/2h2Hud6ZgUMDAg95gN6Phd2kGaijMXmvtz86mJ11fdtu938jJCZg9SXop41UgGHvmirE5HDtTHBvEXmRgn2kDjrL?cluster=devnet
- Increment tx Explorer link: https://explorer.solana.com/tx/UY4akpfqENWewiR43vePst7VDr1qJCJvLQn2sRffVrLuuDZHbhBVpPxaehQjVuLGvcYtFeuCiM8szaAJBUzpzPy?cluster=devnet
- Counter account: `4GaGxaVEJb3ibJfrtNTav7jyNEHk1TA72uvoNrnjhwM5` (final value: 1)
- Public GitHub repository: https://github.com/patrickpassosb/solana-zero-to-hero-2

# Web3_Bootcamp
API Marketplace blockchain project
# Decentralized API Marketplace (Soroban)

## Project Description  
The API Marketplace is a decentralized smart contract built on the Stellar network using Soroban. It bridges the gap between API providers and consumers by creating an immutable, on-chain registry where developers can safely list their APIs, set transparent pricing, and allow users to seamlessly discover them. 

## What it does  
This contract serves as the backbone for a Web3 API economy. It provides two core functions:
1. **Providers (`list_api`)**: Developers can register their API by providing their Stellar address, the name of the API, and the cost to use it. The contract ensures only the true owner can list an API on their behalf using authorization checks.
2. **Consumers (`get_api`)**: Users and frontend clients can fetch the details of an API by its unique ID to see who owns it and how much it costs to subscribe or call.

## Features  
* **Cryptographic Authorization:** Uses Soroban's native `require_auth()` to ensure only the actual provider's wallet can create or manage a listing under their name.
* **On-Chain Registry:** Efficiently stores custom structs mapping unique API IDs to the provider's details.
* **Transparent Pricing:** Prices are stored immutably on-chain in stroops (Stellar's native base unit).
* **Lightweight & Fast:** Built with `no_std` Rust, keeping the compiled WebAssembly (Wasm) footprint tiny and optimized for low transaction fees.

## Deployed Smart Contract Link
**Network:** Stellar Testnet  
**Contract ID:** `CAP2CSG2PT6CCZPIWPO3MJHEXFTPII2G5IGVYWEFJMOET7O47HK34HVG`
<img width="1914" height="871" alt="Screenshot 2026-03-27 134109" src="https://github.com/user-attachments/assets/62edaf7c-7f9c-4426-bc2e-463122f2d68b" />

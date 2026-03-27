# Decentralized API Marketplace

## Project Description  
The API Marketplace is a decentralized smart contract built on the Stellar network using Soroban. It bridges the gap between API providers and consumers by creating an immutable, on-chain registry where developers can list their APIs, set transparent pricing, and allow users to discover them. 

## What it does  
This contract serves as the backbone for a Web3 API economy:
1. **Providers** can register their API, providing their Stellar address, the name of the API, and the cost to use it. 
2. **Consumers** can fetch the details of an API by its unique ID to see who owns it and how much it costs.

## Features  
* **Cryptographic Authorization:** Uses Soroban's native `require_auth()` to ensure only the actual provider wallet can create a listing.
* **On-Chain Registry:** Stores custom structs mapping unique API IDs to the provider's details.
* **Transparent Pricing:** Prices are stored immutably on-chain.

## Deployed Smart Contract Link
**Network:** Stellar Testnet  
**Contract ID:** XXX 
*(I will update this with the real ID after deployment!)*

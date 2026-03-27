#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

// 1. Define the structure of an API Listing
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApiListing {
    pub provider: Address,
    pub name: String,
    pub price: i128, // Price per call or subscription in stroops (Stellar's smallest unit)
}

// 2. Define our storage keys
#[contracttype]
pub enum DataKey {
    ApiCounter,      // Keeps track of the total number of APIs listed
    Api(u32),        // Stores the actual API data mapped to an ID
}

#[contract]
pub struct ApiMarketplaceContract;

#[contractimpl]
impl ApiMarketplaceContract {
    
    /// Lists a new API in the marketplace.
    /// Requires the signature of the provider.
    pub fn list_api(env: Env, provider: Address, name: String, price: i128) -> u32 {
        // Ensure the person listing the API actually authorized this action
        provider.require_auth();

        // Get the current API count, default to 0 if none exist
        let mut counter: u32 = env.storage().instance().get(&DataKey::ApiCounter).unwrap_or(0);
        counter += 1;
        
        // Create the listing object
        let listing = ApiListing {
            provider,
            name,
            price,
        };

        // Save the listing to storage using the new counter ID
        env.storage().instance().set(&DataKey::Api(counter), &listing);
        
        // Update the counter in storage
        env.storage().instance().set(&DataKey::ApiCounter, &counter);
        
        // Return the new API ID
        counter
    }

    /// Retrieves the details of a specific API by its ID.
    pub fn get_api(env: Env, api_id: u32) -> ApiListing {
        env.storage()
            .instance()
            .get(&DataKey::Api(api_id))
            .expect("API ID does not exist")
    }
}
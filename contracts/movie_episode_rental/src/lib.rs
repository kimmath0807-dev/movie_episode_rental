#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token, Address, Env,
    String,
};

#[contract]
pub struct MovieEpisodeRentalContract;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Episode {
    pub id: u32,
    pub title: String,
    pub price: i128,
    pub duration_ledgers: u32,
    pub active: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rental {
    pub user: Address,
    pub episode_id: u32,
    pub rented_at: u32,
    pub expires_at: u32,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    PaymentToken,
    NextEpisodeId,
    TotalRentals,
    Episode(u32),
    Rental(Address, u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    EpisodeNotFound = 3,
    EpisodeInactive = 4,
    InvalidPrice = 5,
    InvalidDuration = 6,
    ExpiryOverflow = 7,
    RentalNotFound = 8,
    CounterOverflow = 9,
}

#[contractimpl]
impl MovieEpisodeRentalContract {
    pub fn initialize(env: Env, admin: Address, payment_token: Address) {
        if env.storage().persistent().has(&DataKey::Admin) {
            panic_with_error!(&env, Error::AlreadyInitialized);
        }

        admin.require_auth();

        env.storage().persistent().set(&DataKey::Admin, &admin);
        env.storage()
            .persistent()
            .set(&DataKey::PaymentToken, &payment_token);
        env.storage()
            .persistent()
            .set(&DataKey::NextEpisodeId, &1u32);
        env.storage()
            .persistent()
            .set(&DataKey::TotalRentals, &0u32);
    }

    pub fn get_admin(env: Env) -> Address {
        Self::read_admin(&env)
    }

    pub fn get_payment_token(env: Env) -> Address {
        Self::read_payment_token(&env)
    }

    pub fn update_admin(env: Env, new_admin: Address) {
        let admin = Self::read_admin(&env);
        admin.require_auth();

        env.storage().persistent().set(&DataKey::Admin, &new_admin);
    }

    pub fn add_episode(
        env: Env,
        title: String,
        price: i128,
        duration_ledgers: u32,
    ) -> u32 {
        let admin = Self::read_admin(&env);
        admin.require_auth();

        if price <= 0 {
            panic_with_error!(&env, Error::InvalidPrice);
        }

        if duration_ledgers == 0 {
            panic_with_error!(&env, Error::InvalidDuration);
        }

        let episode_id = Self::read_next_episode_id(&env);

        if episode_id == u32::MAX {
            panic_with_error!(&env, Error::CounterOverflow);
        }

        let episode = Episode {
            id: episode_id,
            title,
            price,
            duration_ledgers,
            active: true,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Episode(episode_id), &episode);

        env.storage()
            .persistent()
            .set(&DataKey::NextEpisodeId, &(episode_id + 1));

        episode_id
    }

    pub fn update_episode(
        env: Env,
        episode_id: u32,
        title: String,
        price: i128,
        duration_ledgers: u32,
        active: bool,
    ) {
        let admin = Self::read_admin(&env);
        admin.require_auth();

        if price <= 0 {
            panic_with_error!(&env, Error::InvalidPrice);
        }

        if duration_ledgers == 0 {
            panic_with_error!(&env, Error::InvalidDuration);
        }

        Self::read_episode(&env, episode_id);

        let episode = Episode {
            id: episode_id,
            title,
            price,
            duration_ledgers,
            active,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Episode(episode_id), &episode);
    }

    pub fn set_episode_active(env: Env, episode_id: u32, active: bool) {
        let admin = Self::read_admin(&env);
        admin.require_auth();

        let mut episode = Self::read_episode(&env, episode_id);
        episode.active = active;

        env.storage()
            .persistent()
            .set(&DataKey::Episode(episode_id), &episode);
    }

    pub fn get_episode(env: Env, episode_id: u32) -> Episode {
        Self::read_episode(&env, episode_id)
    }

    pub fn rent_episode(env: Env, user: Address, episode_id: u32) -> Rental {
        user.require_auth();

        let admin = Self::read_admin(&env);
        let payment_token = Self::read_payment_token(&env);
        let episode = Self::read_episode(&env, episode_id);

        if !episode.active {
            panic_with_error!(&env, Error::EpisodeInactive);
        }

        let now = env.ledger().sequence();

        let rental_key = DataKey::Rental(user.clone(), episode_id);

        let current_rental: Option<Rental> = env.storage().persistent().get(&rental_key);

        let start_ledger = match current_rental {
            Some(rental) => {
                if rental.expires_at > now {
                    rental.expires_at
                } else {
                    now
                }
            }
            None => now,
        };

        if start_ledger > u32::MAX - episode.duration_ledgers {
            panic_with_error!(&env, Error::ExpiryOverflow);
        }

        let expires_at = start_ledger + episode.duration_ledgers;

        let token_client = token::Client::new(&env, &payment_token);
        token_client.transfer(&user, &admin, &episode.price);

        let rental = Rental {
            user: user.clone(),
            episode_id,
            rented_at: now,
            expires_at,
        };

        env.storage().persistent().set(&rental_key, &rental);

        let total = Self::read_total_rentals(&env);

        if total == u32::MAX {
            panic_with_error!(&env, Error::CounterOverflow);
        }

        env.storage()
            .persistent()
            .set(&DataKey::TotalRentals, &(total + 1));

        rental
    }

    pub fn has_access(env: Env, user: Address, episode_id: u32) -> bool {
        let rental_key = DataKey::Rental(user, episode_id);
        let rental: Option<Rental> = env.storage().persistent().get(&rental_key);

        match rental {
            Some(r) => r.expires_at > env.ledger().sequence(),
            None => false,
        }
    }

    pub fn get_rental(env: Env, user: Address, episode_id: u32) -> Rental {
        let rental_key = DataKey::Rental(user, episode_id);
        let rental: Option<Rental> = env.storage().persistent().get(&rental_key);

        match rental {
            Some(r) => r,
            None => panic_with_error!(&env, Error::RentalNotFound),
        }
    }

    pub fn get_total_rentals(env: Env) -> u32 {
        Self::read_total_rentals(&env)
    }
}

impl MovieEpisodeRentalContract {
    fn read_admin(env: &Env) -> Address {
        match env.storage().persistent().get(&DataKey::Admin) {
            Some(admin) => admin,
            None => panic_with_error!(env, Error::NotInitialized),
        }
    }

    fn read_payment_token(env: &Env) -> Address {
        match env.storage().persistent().get(&DataKey::PaymentToken) {
            Some(token) => token,
            None => panic_with_error!(env, Error::NotInitialized),
        }
    }

    fn read_next_episode_id(env: &Env) -> u32 {
        match env.storage().persistent().get(&DataKey::NextEpisodeId) {
            Some(id) => id,
            None => panic_with_error!(env, Error::NotInitialized),
        }
    }

    fn read_total_rentals(env: &Env) -> u32 {
        match env.storage().persistent().get(&DataKey::TotalRentals) {
            Some(total) => total,
            None => 0u32,
        }
    }

    fn read_episode(env: &Env, episode_id: u32) -> Episode {
        match env.storage().persistent().get(&DataKey::Episode(episode_id)) {
            Some(episode) => episode,
            None => panic_with_error!(env, Error::EpisodeNotFound),
        }
    }
}
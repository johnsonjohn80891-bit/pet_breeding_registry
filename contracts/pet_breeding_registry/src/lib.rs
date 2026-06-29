#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

#[contracttype]
#[derive(Clone)]
pub struct Pet {
    pub owner: Address,
    pub species: Symbol,
    pub traits: u32,
    pub parent_a: u32,
    pub parent_b: u32,
    pub generation: u32,
}

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum BreedingStatus {
    Pending,
    Confirmed,
    Cancelled,
}

#[contracttype]
#[derive(Clone)]
pub struct BreedingRequest {
    pub requester: Address,
    pub co_owner: Address,
    pub parent_a: u32,
    pub parent_b: u32,
    pub expected_traits: u32,
    pub status: BreedingStatus,
}

#[contracttype]
pub enum DataKey {
    NextPetId,
    NextRequestId,
    Pet(u32),
    Request(u32),
    OwnerCount(Address),
}

#[contract]
pub struct PetBreedingRegistry;

#[contractimpl]
impl PetBreedingRegistry {
    /// Register a new pet in the lineage registry. Founder pets (no
    /// parents) are minted with `parent_a = parent_b = 0` and
    /// `generation = 0`. When both parent ids are non-zero the contract
    /// requires the parents to already be registered and computes the
    /// offspring generation as `max(parent_a.gen, parent_b.gen) + 1`.
    ///
    /// Returns the freshly assigned pet id.
    pub fn register_pet(
        env: Env,
        owner: Address,
        species: Symbol,
        traits: u32,
        parent_a: u32,
        parent_b: u32,
    ) -> u32 {
        owner.require_auth();

        let mut generation: u32 = 0;
        if parent_a != 0 || parent_b != 0 {
            if parent_a == 0 || parent_b == 0 {
                panic!("both parent ids must be set or both zero");
            }
            if parent_a == parent_b {
                panic!("parent ids must differ");
            }
            let key_a = DataKey::Pet(parent_a);
            let key_b = DataKey::Pet(parent_b);
            if !env.storage().instance().has(&key_a) {
                panic!("parent_a not registered");
            }
            if !env.storage().instance().has(&key_b) {
                panic!("parent_b not registered");
            }
            let pa: Pet = env.storage().instance().get(&key_a).unwrap();
            let pb: Pet = env.storage().instance().get(&key_b).unwrap();
            generation = pa.generation.max(pb.generation) + 1;
        }

        let next_id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::NextPetId)
            .unwrap_or(0u32);
        let pet_id = next_id + 1;
        env.storage().instance().set(&DataKey::NextPetId, &pet_id);

        let pet = Pet {
            owner: owner.clone(),
            species,
            traits,
            parent_a,
            parent_b,
            generation,
        };
        env.storage().instance().set(&DataKey::Pet(pet_id), &pet);

        let count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::OwnerCount(owner.clone()))
            .unwrap_or(0u32)
            + 1;
        env.storage()
            .instance()
            .set(&DataKey::OwnerCount(owner), &count);

        pet_id
    }

    /// Open a breeding request that pairs two existing pets. The caller
    /// must own `parent_a`; the new pet will be minted to the owner of
    /// `parent_b` once they confirm. The co-owner must be a different
    /// address from the requester so confirmation is a meaningful second
    /// signature.
    ///
    /// Returns the assigned breeding request id.
    pub fn request_breeding(
        env: Env,
        owner: Address,
        parent_a: u32,
        parent_b: u32,
        expected_traits: u32,
    ) -> u32 {
        owner.require_auth();

        if parent_a == 0 || parent_b == 0 || parent_a == parent_b {
            panic!("invalid parent ids");
        }
        let key_a = DataKey::Pet(parent_a);
        let key_b = DataKey::Pet(parent_b);
        if !env.storage().instance().has(&key_a) {
            panic!("parent_a not registered");
        }
        if !env.storage().instance().has(&key_b) {
            panic!("parent_b not registered");
        }

        let pa: Pet = env.storage().instance().get(&key_a).unwrap();
        let pb: Pet = env.storage().instance().get(&key_b).unwrap();
        if pa.owner != owner {
            panic!("requester must own parent_a");
        }
        if pb.owner == owner {
            panic!("co-owner must differ from requester");
        }

        let next_id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::NextRequestId)
            .unwrap_or(0u32);
        let request_id = next_id + 1;
        env.storage()
            .instance()
            .set(&DataKey::NextRequestId, &request_id);

        let request = BreedingRequest {
            requester: owner,
            co_owner: pb.owner,
            parent_a,
            parent_b,
            expected_traits,
            status: BreedingStatus::Pending,
        };
        env.storage()
            .instance()
            .set(&DataKey::Request(request_id), &request);

        request_id
    }

    /// Co-owner of `parent_b` confirms a pending breeding request and
    /// mints a new pet. The offspring inherits `parent_a`'s species and
    /// its `traits` value is a deterministic blend of both parents'
    /// traits plus a small variance derived from `(parent_a, parent_b,
    /// request_id)`. Returns the new pet id.
    pub fn confirm_breeding(env: Env, co_owner: Address, request_id: u32) -> u32 {
        co_owner.require_auth();

        let mut request: BreedingRequest = env
            .storage()
            .instance()
            .get(&DataKey::Request(request_id))
            .expect("breeding request not found");

        if request.co_owner != co_owner {
            panic!("only co-owner can confirm");
        }
        if request.status != BreedingStatus::Pending {
            panic!("request already resolved");
        }

        let pa: Pet = env
            .storage()
            .instance()
            .get(&DataKey::Pet(request.parent_a))
            .unwrap();
        let pb: Pet = env
            .storage()
            .instance()
            .get(&DataKey::Pet(request.parent_b))
            .unwrap();

        let blended: u32 = (pa.traits / 2) + (pb.traits / 2);
        let variance: u32 = request
            .parent_a
            .wrapping_add(request.parent_b)
            .wrapping_add(request_id)
            % 11;
        let mut new_traits = blended.wrapping_add(variance);
        if new_traits > 255 {
            new_traits = 255;
        }

        let new_gen: u32 = pa.generation.max(pb.generation) + 1;
        let next_pet: u32 = env
            .storage()
            .instance()
            .get(&DataKey::NextPetId)
            .unwrap_or(0u32);
        let new_id = next_pet + 1;
        env.storage()
            .instance()
            .set(&DataKey::NextPetId, &new_id);

        let new_pet = Pet {
            owner: co_owner.clone(),
            species: pa.species.clone(),
            traits: new_traits,
            parent_a: request.parent_a,
            parent_b: request.parent_b,
            generation: new_gen,
        };
        env.storage()
            .instance()
            .set(&DataKey::Pet(new_id), &new_pet);

        let count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::OwnerCount(co_owner.clone()))
            .unwrap_or(0u32)
            + 1;
        env.storage()
            .instance()
            .set(&DataKey::OwnerCount(co_owner), &count);

        request.status = BreedingStatus::Confirmed;
        env.storage()
            .instance()
            .set(&DataKey::Request(request_id), &request);

        new_id
    }

    /// Return the address of the account that currently owns the given
    /// pet id.
    pub fn owner_of(env: Env, pet_id: u32) -> Address {
        let pet: Pet = env
            .storage()
            .instance()
            .get(&DataKey::Pet(pet_id))
            .expect("pet not found");
        pet.owner
    }

    /// Return the generation number of the given pet. Founders have
    /// generation 0; each offspring has
    /// `max(parent_a.generation, parent_b.generation) + 1`.
    pub fn ancestors(env: Env, pet_id: u32) -> u32 {
        let pet: Pet = env
            .storage()
            .instance()
            .get(&DataKey::Pet(pet_id))
            .expect("pet not found");
        pet.generation
    }

    /// Return the full pet record (owner, species, traits, parents,
    /// generation) for a given pet id.
    pub fn get_pet(env: Env, pet_id: u32) -> Pet {
        env.storage()
            .instance()
            .get(&DataKey::Pet(pet_id))
            .expect("pet not found")
    }

    /// Return the full breeding request record for a given request id.
    pub fn get_request(env: Env, request_id: u32) -> BreedingRequest {
        env.storage()
            .instance()
            .get(&DataKey::Request(request_id))
            .expect("breeding request not found")
    }
}

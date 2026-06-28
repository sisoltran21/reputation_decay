#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, Symbol};

const ADMIN: &str = "admin";
const DECAY_BPS: &str = "decay_bps";
const PERIOD: &str = "period_secs";
const INITIALIZED: &str = "initialized";
const REP: &str = "rep";
const LAST: &str = "last";
const REASON: &str = "reason";

#[contract]
pub struct ReputationDecay;

#[contractimpl]
impl ReputationDecay {
    /// Initialize the contract with an admin and a decay configuration.
    /// `bps_per_period` is the decay rate in basis points per `period_secs`
    /// (1 bps = 0.01%, so 100 bps = 1% per period). Must be called once.
    pub fn initialize(env: Env, admin: Address, bps_per_period: u32, period_secs: u64) {
        if env.storage().instance().get::<_, bool>(&INITIALIZED).is_some() {
            panic!("Already initialized");
        }
        admin.require_auth();
        if bps_per_period > 10_000 {
            panic!("Decay rate cannot exceed 100% (10000 bps)");
        }
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&DECAY_BPS, &bps_per_period);
        env.storage().instance().set(&PERIOD, &period_secs);
        env.storage().instance().set(&INITIALIZED, &true);
    }

    /// Admin adds `amount` reputation points to `user`, records the reason
    /// and refreshes the last-active timestamp so decay starts counting from now.
    pub fn add_reputation(
        env: Env,
        admin: Address,
        user: Address,
        amount: u32,
        reason: Symbol,
    ) {
        admin.require_auth();
        Self::require_admin(&env, &admin);
        if amount == 0 {
            panic!("Amount must be positive");
        }
        let mut reps: Map<Address, u32> =
            env.storage().instance().get(&REP).unwrap_or(Map::new(&env));
        let mut lasts: Map<Address, u64> =
            env.storage().instance().get(&LAST).unwrap_or(Map::new(&env));
        let mut reasons: Map<Address, Symbol> =
            env.storage().instance().get(&REASON).unwrap_or(Map::new(&env));
        let current = reps.get(user.clone()).unwrap_or(0);
        reps.set(user.clone(), current.saturating_add(amount));
        lasts.set(user.clone(), env.ledger().timestamp());
        reasons.set(user, reason);
        env.storage().instance().set(&REP, &reps);
        env.storage().instance().set(&LAST, &lasts);
        env.storage().instance().set(&REASON, &reasons);
    }

    /// Admin updates the decay rate (basis points per period). Must be <= 10000.
    /// Setting it to 0 effectively disables decay.
    pub fn set_decay_rate(env: Env, admin: Address, bps_per_period: u32) {
        admin.require_auth();
        Self::require_admin(&env, &admin);
        if bps_per_period > 10_000 {
            panic!("Decay rate cannot exceed 100% (10000 bps)");
        }
        env.storage().instance().set(&DECAY_BPS, &bps_per_period);
    }

    /// Anyone can call `poke` to apply pending decay for `user` and write
    /// the new (post-decay) reputation and timestamp back to storage.
    /// Returns the user's reputation after decay is applied.
    pub fn poke(env: Env, user: Address) -> u32 {
        Self::apply_decay(&env, &user);
        let reps: Map<Address, u32> =
            env.storage().instance().get(&REP).unwrap_or(Map::new(&env));
        reps.get(user).unwrap_or(0)
    }

    /// Returns the current effective reputation of `user`. Decay is computed
    /// lazily based on the time elapsed since the user's last activity, so
    /// this always returns the up-to-date score even if `poke` was never called.
    pub fn get_reputation(env: Env, user: Address) -> u32 {
        let bps: u32 = env.storage().instance().get(&DECAY_BPS).unwrap_or(0);
        let period: u64 = env.storage().instance().get(&PERIOD).unwrap_or(86_400);
        let reps: Map<Address, u32> =
            env.storage().instance().get(&REP).unwrap_or(Map::new(&env));
        let lasts: Map<Address, u64> =
            env.storage().instance().get(&LAST).unwrap_or(Map::new(&env));
        let current = reps.get(user.clone()).unwrap_or(0);
        let last = lasts.get(user.clone()).unwrap_or(0);
        if bps == 0 || period == 0 {
            return current;
        }
        let now = env.ledger().timestamp();
        let elapsed = now.saturating_sub(last);
        let periods = elapsed / period;
        if periods == 0 {
            return current;
        }
        let decay_per = (current as u64) * (bps as u64) / 10_000;
        let total = decay_per.saturating_mul(periods);
        (current as u64).saturating_sub(total) as u32
    }

    /// Returns the last activity timestamp (ledger unix seconds) for a user,
    /// or 0 if the user has never been active.
    pub fn get_last_active(env: Env, user: Address) -> u64 {
        let lasts: Map<Address, u64> =
            env.storage().instance().get(&LAST).unwrap_or(Map::new(&env));
        lasts.get(user).unwrap_or(0)
    }

    /// Admin resets a user's reputation to zero, clears their activity
    /// timestamp, and records the reason for the reset (e.g. ban / abuse).
    pub fn reset_reputation(
        env: Env,
        admin: Address,
        user: Address,
        reason: Symbol,
    ) {
        admin.require_auth();
        Self::require_admin(&env, &admin);
        let mut reps: Map<Address, u32> =
            env.storage().instance().get(&REP).unwrap_or(Map::new(&env));
        let mut lasts: Map<Address, u64> =
            env.storage().instance().get(&LAST).unwrap_or(Map::new(&env));
        let mut reasons: Map<Address, Symbol> =
            env.storage().instance().get(&REASON).unwrap_or(Map::new(&env));
        reps.set(user.clone(), 0);
        lasts.set(user.clone(), 0);
        reasons.set(user, reason);
        env.storage().instance().set(&REP, &reps);
        env.storage().instance().set(&LAST, &lasts);
        env.storage().instance().set(&REASON, &reasons);
    }
}

impl ReputationDecay {
    /// Internal helper: require that the caller is the configured admin.
    fn require_admin(env: &Env, caller: &Address) {
        let stored: Address = env
            .storage()
            .instance()
            .get(&ADMIN)
            .expect("Contract not initialized");
        if caller != &stored {
            panic!("Not authorized");
        }
    }

    /// Internal helper: compute and persist decayed reputation for a user.
    /// Decay model is linear per period:
    ///   decay_per_period = current * bps / 10_000
    ///   total_decay      = decay_per_period * periods_elapsed
    ///   new_rep          = current - total_decay   (saturating, never underflows)
    fn apply_decay(env: &Env, user: &Address) {
        let bps: u32 = env.storage().instance().get(&DECAY_BPS).unwrap_or(0);
        let period: u64 = env.storage().instance().get(&PERIOD).unwrap_or(86_400);
        if bps == 0 || period == 0 {
            return;
        }
        let mut reps: Map<Address, u32> =
            env.storage().instance().get(&REP).unwrap_or(Map::new(env));
        let mut lasts: Map<Address, u64> =
            env.storage().instance().get(&LAST).unwrap_or(Map::new(env));
        let current = reps.get(user.clone()).unwrap_or(0);
        let last = lasts.get(user.clone()).unwrap_or(0);
        let now = env.ledger().timestamp();
        let elapsed = now.saturating_sub(last);
        let periods = elapsed / period;
        if periods == 0 {
            return;
        }
        let decay_per = (current as u64) * (bps as u64) / 10_000;
        let total = decay_per.saturating_mul(periods);
        let new_rep = (current as u64).saturating_sub(total) as u32;
        reps.set(user.clone(), new_rep);
        lasts.set(user.clone(), now);
        env.storage().instance().set(&REP, &reps);
        env.storage().instance().set(&LAST, &lasts);
    }
}

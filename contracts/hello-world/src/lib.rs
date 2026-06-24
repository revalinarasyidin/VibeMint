#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug)]
pub struct AudioTrack {
    pub id: u64,
    pub artist: Address,
    pub title: String,
    pub price_per_second: i128,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct ArtistEarnings {
    pub artist: Address,
    pub balance: i128,
}

const TRACKS_KEY: Symbol = symbol_short!("TRACKS");
const EARNINGS_KEY: Symbol = symbol_short!("EARNINGS");

#[contract]
pub struct VibeMintContract;

#[contractimpl]
impl VibeMintContract {
    pub fn get_tracks(env: Env) -> Vec<AudioTrack> {
        env.storage().instance().get(&TRACKS_KEY).unwrap_or(Vec::new(&env))
    }

    pub fn get_earnings(env: Env, artist: Address) -> i128 {
        let earnings: Vec<ArtistEarnings> = env.storage().instance().get(&EARNINGS_KEY).unwrap_or(Vec::new(&env));
        for i in 0..earnings.len() {
            let ern = earnings.get(i).unwrap();
            if ern.artist == artist {
                return ern.balance;
            }
        }
        0
    }

    pub fn register_track(env: Env, artist: Address, title: String, price_per_second: i128) -> u64 {
        artist.require_auth();

        let mut tracks: Vec<AudioTrack> = env.storage().instance().get(&TRACKS_KEY).unwrap_or(Vec::new(&env));
        let id = env.prng().gen::<u64>();
        let new_track = AudioTrack {
            id,
            artist,
            title,
            price_per_second,
        };

        tracks.push_back(new_track);
        env.storage().instance().set(&TRACKS_KEY, &tracks);

        id
    }

    pub fn stream_micro_pay(env: Env, fan: Address, track_id: u64, duration_seconds: i128) -> String {
        fan.require_auth();

        let tracks: Vec<AudioTrack> = env.storage().instance().get(&TRACKS_KEY).unwrap_or(Vec::new(&env));
        let mut artist_opt: Option<Address> = None;
        let mut total_cost: i128 = 0;

        for i in 0..tracks.len() {
            let trk = tracks.get(i).unwrap();
            if trk.id == track_id {
                artist_opt = Some(trk.artist);
                total_cost = trk.price_per_second * duration_seconds;
                break;
            }
        }

        if let Some(artist) = artist_opt {
            let mut earnings: Vec<ArtistEarnings> = env.storage().instance().get(&EARNINGS_KEY).unwrap_or(Vec::new(&env));
            let mut found = false;

            for i in 0..earnings.len() {
                let mut ern = earnings.get(i).unwrap();
                if ern.artist == artist {
                    ern.balance += total_cost;
                    earnings.set(i, ern);
                    found = true;
                    break;
                }
            }

            if !found {
                earnings.push_back(ArtistEarnings {
                    artist,
                    balance: total_cost,
                });
            }

            env.storage().instance().set(&EARNINGS_KEY, &earnings);
            String::from_str(&env, "Streaming payment completed successfully")
        } else {
            String::from_str(&env, "Track not found")
        }
    }
}

mod test;

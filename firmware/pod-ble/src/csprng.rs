//! Random numbers for BLE pairing: a ChaCha12 CSPRNG registered as the `embassy-crypto` RNG
//! driver, seeded once at boot from the nRF54L15's hardware RNG (CRACEN).
//!
//! Taken from TrouBLE's nRF52 security examples (examples/nrf52/src/csprng.rs @ b68acf0).
//! Replace it with a CRACEN-backed driver once embassy-nrf provides one.

use core::cell::RefCell;

use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::blocking_mutex::Mutex;
use rand_chacha::rand_core::{RngCore as _, SeedableRng as _};
use rand_chacha::ChaCha12Rng;

static RNG: Mutex<CriticalSectionRawMutex, RefCell<Option<ChaCha12Rng>>> = Mutex::new(RefCell::new(None));

/// Seed the CSPRNG. Must be called before the BLE stack is created.
pub fn seed(seed: [u8; 32]) {
    RNG.lock(|rng| rng.replace(Some(ChaCha12Rng::from_seed(seed))));
}

struct Driver;

impl embassy_crypto::driver::Rng for Driver {
    fn fill_bytes(buf: &mut [u8]) {
        RNG.lock(|rng| {
            let mut rng = rng.borrow_mut();
            let rng = rng.as_mut().expect("CSPRNG used before it was seeded");
            rng.fill_bytes(buf);
        })
    }
}

embassy_crypto::rng_impl!(Driver);

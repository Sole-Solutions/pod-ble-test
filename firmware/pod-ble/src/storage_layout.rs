//! Where persistent data lives in the nRF54L15's non-volatile memory (RRAM).

/// Total RRAM on the nRF54L15. Matches `FLASH` in memory.x and embassy-nrf's `FLASH_SIZE`.
pub const NVM_SIZE: u32 = 1524 * 1024;

/// Erase unit of embassy-nrf's RRAMC driver (`NorFlash::ERASE_SIZE`). Every region must start
/// and end on a page boundary, and sequential-storage needs at least two pages per region.
pub const PAGE_SIZE: u32 = 4096;

/// Bonds (pairing keys for the phone, clinic device and a spare): the top 16 KB.
pub const BOND_SIZE: u32 = 4 * PAGE_SIZE;
pub const BOND_START: u32 = NVM_SIZE - BOND_SIZE; // 0x0017_9000
pub const BOND_END: u32 = NVM_SIZE;

/// Lowest address used for storage. The firmware image must end at or below this address.
pub const STORAGE_START: u32 = BOND_START;

const _: () = assert!(BOND_START % PAGE_SIZE == 0, "bond region must start on a page boundary");
const _: () = assert!(BOND_SIZE % PAGE_SIZE == 0, "bond region must be whole pages");
const _: () = assert!(BOND_SIZE >= 2 * PAGE_SIZE, "sequential-storage needs at least 2 pages");
const _: () = assert!(STORAGE_START % PAGE_SIZE == 0, "storage must start on a page boundary");
